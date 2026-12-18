//! ORBIT's read-only NTFS scanner. All measurements are in bytes.
#![cfg(windows)]
pub mod desktop;
mod windows;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet},
    ffi::OsString,
    io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
pub use windows::{Volume, peak_memory};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    Batch,
    Walk,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Size {
    pub allocated: u64,
    pub logical: u64,
}

enum Entry {
    File([u8; 16], Size),
    Directory,
    Skipped,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ranked {
    pub size: Size,
    pub path: PathBuf,
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub struct Stats {
    pub total: Size,
    pub files: u64,
    pub folders: u64,
    pub hard_links: u64,
    pub skipped: u64,
    pub denied: u64,
    pub vanished: u64,
    pub errors: u64,
}

#[derive(Default)]
struct FileIds(HashSet<[u8; 16]>);

impl FileIds {
    // The scan stays on one volume. Within that volume an NTFS file ID
    // identifies an allocation even when several paths point to it.
    fn account(&mut self, stats: &mut Stats, id: [u8; 16], size: Size) -> bool {
        if !self.0.insert(id) {
            stats.hard_links += 1;
            return false;
        }
        stats.files += 1;
        stats.total.allocated += size.allocated;
        stats.total.logical += size.logical;
        true
    }
}

#[test]
fn repeated_ids_never_inflate_totals() {
    let mut ids = FileIds::default();
    let mut stats = Stats::default();
    let size = Size {
        logical: 8000,
        allocated: 8192,
    };
    assert!(ids.account(&mut stats, [1; 16], size));
    assert!(!ids.account(&mut stats, [1; 16], size));
    assert_eq!(stats.total, size);
    assert_eq!(stats.hard_links, 1);
    assert!(ids.account(&mut stats, [2; 16], size));
    assert_eq!(stats.total.allocated, 16384);
    assert_eq!(stats.files, 2);
}

#[derive(Debug)]
pub struct Report {
    pub root: PathBuf,
    pub volume: Option<Volume>,
    pub stats: Stats,
    pub folders: Vec<Ranked>,
    pub files: Vec<Ranked>,
    pub warnings: Vec<(PathBuf, io::Error)>,
    pub cancelled: bool,
    pub elapsed: Duration,
    pub first_file: Option<Duration>,
}

struct Ranking {
    limit: usize,
    heap: BinaryHeap<Reverse<Ranked>>,
}
impl Ranking {
    fn new(limit: usize) -> Self {
        Self {
            limit,
            heap: BinaryHeap::new(),
        }
    }
    fn offer(&mut self, size: Size, path: impl FnOnce() -> PathBuf) {
        if self.limit == 0 {
            return;
        }
        if self.heap.len() == self.limit && self.heap.peek().unwrap().0.size > size {
            return;
        }
        let entry = Reverse(Ranked { size, path: path() });
        if self.heap.len() < self.limit {
            self.heap.push(entry)
        } else if let Some(mut smallest) = self.heap.peek_mut() {
            if entry < *smallest {
                *smallest = entry
            }
        }
    }
    fn finish(self) -> Vec<Ranked> {
        self.heap
            .into_sorted_vec()
            .into_iter()
            .map(|r| r.0)
            .collect()
    }
}

enum Task {
    Start(PathBuf),
    Finish(PathBuf, Size),
}

fn record_error(
    stats: &mut Stats,
    warnings: &mut Vec<(PathBuf, io::Error)>,
    path: PathBuf,
    err: io::Error,
) {
    match err.kind() {
        io::ErrorKind::PermissionDenied => stats.denied += 1,
        io::ErrorKind::NotFound => stats.vanished += 1,
        _ => stats.errors += 1,
    }
    if warnings.len() < 5 {
        warnings.push((path, err))
    }
}

/// Scan one local NTFS tree. Children are visited in a fixed order so that
/// shared allocations have a consistent owner. An inaccessible root is fatal.
/// Descendant failures are counted and the first five are retained.
pub fn scan(
    path: &Path,
    engine: Engine,
    top: usize,
    cancel: &AtomicBool,
    mut progress: impl FnMut(&Stats),
) -> io::Result<Report> {
    let start = Instant::now();
    let (root, volume) = windows::prepare(path)?;
    let mut tasks = vec![Task::Start(root.clone())];
    let mut seen = FileIds::default();
    let mut files = Ranking::new(top);
    let mut folders = Ranking::new(top);
    let mut stats = Stats::default();
    let mut warnings = Vec::new();
    let mut buffer = vec![0; 64 * 1024];
    let mut first_file = None;
    let mut next_update = Duration::from_millis(250);
    let mut cancelled = false;
    while let Some(task) = tasks.pop() {
        if cancel.load(Ordering::Relaxed) {
            cancelled = true;
            break;
        }
        let dir = match task {
            Task::Start(dir) => dir,
            Task::Finish(dir, before) => {
                // Depth-first traversal makes this interval exactly one subtree.
                let size = Size {
                    allocated: stats.total.allocated - before.allocated,
                    logical: stats.total.logical - before.logical,
                };
                folders.offer(size, || dir);
                continue;
            }
        };
        let before = stats.total;
        let mut children = Vec::new();
        let mut visit = |name: OsString, entry: io::Result<Entry>| {
            if cancel.load(Ordering::Relaxed) {
                cancelled = true;
                return false;
            }
            match entry {
                Ok(Entry::Directory) => children.push(name),
                Ok(Entry::Skipped) => stats.skipped += 1,
                Ok(Entry::File(id, size)) => {
                    if id == [0; 16] {
                        record_error(
                            &mut stats,
                            &mut warnings,
                            dir.join(name),
                            io::Error::other("Missing file ID"),
                        );
                    } else if seen.account(&mut stats, id, size) {
                        files.offer(size, || dir.join(name));
                        first_file.get_or_insert_with(|| start.elapsed());
                    }
                }
                Err(err) => record_error(&mut stats, &mut warnings, dir.join(name), err),
            }
            if start.elapsed() >= next_update {
                progress(&stats);
                next_update = start.elapsed() + Duration::from_millis(250);
            }
            true
        };
        let result = match engine {
            Engine::Batch => windows::batch(&dir, &mut buffer, &mut visit),
            Engine::Walk => windows::walk(&dir, &mut visit),
        };
        if cancelled {
            break;
        }
        if let Err(err) = result {
            if dir == root {
                return Err(err);
            }
            record_error(&mut stats, &mut warnings, dir.clone(), err);
            if before == stats.total && children.is_empty() {
                continue;
            }
        } else {
            stats.folders += 1
        }
        children.sort_unstable();
        if dir != root {
            tasks.push(Task::Finish(dir.clone(), before))
        }
        tasks.extend(
            children
                .into_iter()
                .rev()
                .map(|name| Task::Start(dir.join(name))),
        );
    }
    Ok(Report {
        root,
        volume,
        stats,
        files: files.finish(),
        folders: folders.finish(),
        warnings,
        cancelled,
        first_file,
        elapsed: start.elapsed(),
    })
}
