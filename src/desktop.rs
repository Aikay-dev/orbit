//! The desktop worker owns the index. Only requested pages cross the pipe.
//! Each folder is assigned to one worker. Results are reduced in submission
//! order so that two scans assign hard-linked bytes to the same parent.
use super::{Engine, Entry, FileIds, Size, Stats, record_error, windows};
use std::{
    collections::{HashMap, VecDeque},
    ffi::OsString,
    fmt::Write,
    io::{self, BufRead},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

fn json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\0'..='\u{1f}' => write!(out, "\\u{:04x}", c as u32).unwrap(),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

const OTHER: u8 = 5;
fn classify(name: &str, inherited: u8, is_dir: bool, at_root: bool) -> u8 {
    let n = name.to_ascii_lowercase();
    if is_dir {
        return match n.as_str() {
            "windows" if at_root => 2,
            "program files" | "program files (x86)" | "windowsapps" => 0,
            "node_modules" | ".next" | ".venv" | ".cargo" | ".rustup" | ".git" | "npm-cache"
            | "target" | "docker" => 1,
            _ => inherited,
        };
    }
    if inherited != OTHER {
        return inherited;
    }
    match n.rsplit_once('.').map(|x| x.1).unwrap_or("") {
        "exe" | "msi" | "msix" | "dll" | "appx" => 0,
        "py" | "tsx" | "js" | "ts" | "cpp" | "rs" | "java" | "cs" | "jsx" | "go" | "rlib" => 1,
        "sys" | "dmp" => 2,
        "jpg" | "png" | "heic" | "jpeg" | "webp" | "mp4" | "mkv" | "mov" | "mp3" | "avi"
        | "gif" | "wav" | "flac" | "webm" => 3,
        "pdf" | "docx" | "doc" | "odt" | "txt" | "pptx" | "xlsx" | "csv" | "md" | "rtf" => 4,
        _ => OTHER,
    }
}
fn reason(name: &str, dir: bool) -> &'static str {
    let name = name.to_ascii_lowercase();
    if dir {
        return match name.as_str() {
            "downloads" => {
                "Downloaded items can include personal files. Review each one before moving it."
            }
            "node_modules" => {
                "Installed JavaScript dependencies. Check the project and its lockfile first."
            }
            "target" | ".next" => {
                "Possible build output. Verify the project and check for custom files before rebuilding."
            }
            ".venv" => "Possible Python environment. Check that the dependencies can be restored.",
            "npm-cache" | "cache" | "caches" => {
                "Possible cache. Use the owning application's storage controls."
            }
            "$recycle.bin" => "Items in the Windows Recycle Bin. Manage them in Windows.",
            _ => "",
        };
    }
    match name.rsplit_once('.').map(|x| x.1).unwrap_or("") {
        "iso" | "msi" | "msix" => {
            "Installation media. Check that you no longer need this installer."
        }
        "vhdx" | "vhd" => {
            "Virtual disk. It may contain personal data, databases or Linux files. Manage it in the owning app."
        }
        "zip" | "7z" | "rar" => "Archive. Verify its contents and backups before making changes.",
        _ => "",
    }
}

struct Node {
    name: OsString,
    parent: usize,
    size: Size,
    files: u64,
    dir: bool,
    cat: u8,
    partial: bool,
}
#[derive(Default)]
struct Index {
    nodes: Vec<Node>,
    categories: [u64; 6],
    stats: Stats,
    warnings: Vec<(PathBuf, io::Error)>,
    types: HashMap<String, (u64, u64)>,
    elapsed: u128,
    cancelled: bool,
    volume: Option<windows::Volume>,
}
impl Index {
    fn path(&self, mut id: usize) -> PathBuf {
        let mut parts = Vec::new();
        while id != 0 {
            parts.push(&self.nodes[id].name);
            id = self.nodes[id].parent
        }
        let mut path = PathBuf::from(&self.nodes[0].name);
        path.extend(parts.into_iter().rev());
        path
    }
    fn error(&mut self, parent: usize, path: PathBuf, err: io::Error) {
        self.nodes[parent].partial = true;
        record_error(&mut self.stats, &mut self.warnings, path, err)
    }
    fn aggregate(&mut self) {
        for i in (1..self.nodes.len()).rev() {
            let (left, right) = self.nodes.split_at_mut(i);
            let child = &right[0];
            let parent = &mut left[child.parent];
            parent.files += child.files;
            parent.size.allocated += child.size.allocated;
            parent.size.logical += child.size.logical;
            parent.partial |= child.partial;
        }
    }
    fn row(&self, i: usize) -> String {
        let n = &self.nodes[i];
        let name = n.name.to_string_lossy();
        format!(
            r#"{{"id":{},"parent":{},"name":{},"path":{},"dir":{},"size":{},"logical":{},"count":{},"cat":{},"partial":{},"note":{}}}"#,
            i,
            n.parent,
            json(&name),
            json(&self.path(i).to_string_lossy()),
            n.dir,
            n.size.allocated,
            n.size.logical,
            n.files,
            n.cat,
            n.partial,
            json(reason(&name, n.dir))
        )
    }
    fn summary(&self) -> String {
        let s = &self.stats;
        let mut roots = self
            .nodes
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(_, n)| n.parent == 0 && n.dir)
            .map(|x| x.0)
            .collect::<Vec<_>>();
        roots.sort_unstable_by_key(|i| std::cmp::Reverse(self.nodes[*i].size.allocated));
        let root_rows = roots
            .iter()
            .take(200)
            .map(|&i| self.row(i))
            .collect::<Vec<_>>()
            .join(",");
        let warnings = self
            .warnings
            .iter()
            .map(|(p, e)| json(&format!("{} · {e}", p.display())))
            .collect::<Vec<_>>()
            .join(",");
        let volume = match self.volume {
            Some(v) => format!(
                r#"{{"capacity":{},"free":{},"available":{}}}"#,
                v.capacity, v.free, v.available
            ),
            None => "null".into(),
        };
        format!(
            r#"{{"event":"done","scope":{},"volume":{},"size":{},"logical":{},"files":{},"dirs":{},"skipped":{},"links":{},"denied":{},"vanished":{},"errors":{},"warnings":[{}],"elapsed":{},"cancelled":{},"categories":{:?},"roots":[{}]}}"#,
            json(&self.path(0).to_string_lossy()),
            volume,
            s.total.allocated,
            s.total.logical,
            s.files,
            s.folders,
            s.skipped,
            s.hard_links,
            s.denied,
            s.vanished,
            s.errors,
            warnings,
            self.elapsed,
            self.cancelled,
            self.categories,
            root_rows
        )
    }
}

fn extension(name: &std::ffi::OsStr) -> String {
    Path::new(name)
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
}
type Batch = (Vec<(OsString, io::Result<Entry>)>, io::Result<()>);
type Job = (PathBuf, mpsc::Sender<Batch>);
fn index(
    path: &Path,
    engine: Engine,
    cancel: &AtomicBool,
    mut progress: impl FnMut(&Stats, u128),
) -> io::Result<Index> {
    let start = Instant::now();
    let (root, volume) = windows::prepare(path)?;
    let mut db = Index {
        volume,
        ..Default::default()
    };
    let mut base = OTHER;
    for (depth, part) in root
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(s) => Some(s),
            _ => None,
        })
        .enumerate()
    {
        base = classify(&part.to_string_lossy(), base, true, depth == 0)
    }
    db.nodes.push(Node {
        name: root.into_os_string(),
        parent: 0,
        size: Size::default(),
        files: 0,
        dir: true,
        cat: base,
        partial: false,
    });
    let mut ids = FileIds::default();
    let mut directories = VecDeque::from([0usize]);
    let mut pending = VecDeque::new();
    let workers = thread::available_parallelism()
        .map_or(4, usize::from)
        .clamp(2, 8);
    let mut last = Instant::now();
    thread::scope(|scope| -> io::Result<()> {
        let (tx, rx) = mpsc::channel::<Job>();
        let rx = Arc::new(Mutex::new(rx));
        // The channel lives for this scope. Workers stop when the last sender drops.
        for _ in 0..workers {
            let shared = rx.clone();
            scope.spawn(move || {
                let mut buf = vec![0; 64 * 1024];
                loop {
                    let job = shared.lock().unwrap().recv();
                    let Ok((path, reply)) = job else { break };
                    if cancel.load(Ordering::Relaxed) {
                        break;
                    }
                    let mut entries = Vec::new();
                    let mut visit = |name, entry| {
                        entries.push((name, entry));
                        !cancel.load(Ordering::Relaxed)
                    };
                    let result = match engine {
                        Engine::Batch => windows::batch(&path, &mut buf, &mut visit),
                        Engine::Walk => windows::walk(&path, &mut visit),
                    };
                    if reply.send((entries, result)).is_err() {
                        break;
                    }
                }
            });
        }
        while !directories.is_empty() || !pending.is_empty() {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            while pending.len() < workers * 2 {
                let Some(id) = directories.pop_front() else {
                    break;
                };
                let (send, recv) = mpsc::channel();
                if tx.send((db.path(id), send)).is_err() {
                    break;
                }
                pending.push_back((id, recv));
            }
            let Some((parent, reply)) = pending.pop_front() else {
                break;
            };
            let (entries, result) = match reply.recv() {
                Ok(r) => r,
                Err(_) if cancel.load(Ordering::Relaxed) => break,
                Err(_) => return Err(io::Error::other("Directory worker stopped")),
            };
            if let Err(e) = result {
                if parent == 0 {
                    return Err(e);
                }
                db.error(parent, db.path(parent), e);
            } else {
                db.stats.folders += 1
            }
            let inherited = db.nodes[parent].cat;
            let mut children = Vec::new();
            for (name, entry) in entries {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                let (size, dir) = match entry {
                    Err(e) => {
                        db.error(parent, db.path(parent).join(name), e);
                        continue;
                    }
                    Ok(Entry::Skipped) => {
                        db.stats.skipped += 1;
                        db.nodes[parent].partial = true;
                        continue;
                    }
                    Ok(Entry::Directory) => (Size::default(), true),
                    Ok(Entry::File(id, size)) => {
                        if id == [0; 16] {
                            db.error(
                                parent,
                                db.path(parent).join(name),
                                io::Error::other("Missing file ID"),
                            );
                            continue;
                        }
                        if !ids.account(&mut db.stats, id, size) {
                            continue;
                        }
                        (size, false)
                    }
                };
                let cat = classify(
                    &name.to_string_lossy(),
                    inherited,
                    dir,
                    parent == 0 && db.volume.is_some(),
                );
                if dir {
                    children.push(db.nodes.len())
                } else {
                    db.categories[cat as usize] += size.allocated;
                    let group = db.types.entry(extension(&name)).or_default();
                    group.0 += size.allocated;
                    group.1 += 1;
                }
                db.nodes.push(Node {
                    name,
                    parent,
                    size,
                    files: u64::from(!dir),
                    dir,
                    cat,
                    partial: false,
                });
            }
            children.sort_unstable_by(|a, b| db.nodes[*a].name.cmp(&db.nodes[*b].name));
            directories.extend(children);
            if last.elapsed() >= Duration::from_millis(180) {
                progress(&db.stats, start.elapsed().as_millis());
                last = Instant::now()
            }
        }
        Ok(())
    })?;
    db.cancelled = cancel.load(Ordering::Relaxed);
    db.aggregate();
    db.elapsed = start.elapsed().as_millis();
    Ok(db)
}

impl Index {
    // Commands are tab separated. Only numeric node IDs resolve to paths.
    fn query(&self, line: &str) -> String {
        let mut fields = line.split('\t');
        let mut field = || fields.next().unwrap_or_default();
        let kind = field();
        let request = field().parse::<usize>().unwrap_or_default();
        let id = field().parse::<usize>().unwrap_or_default();
        if id >= self.nodes.len() {
            return r#"{"event":"error","message":"Unknown scan entry"}"#.into();
        }
        if kind == "reveal" {
            return format!(
                r#"{{"event":"reveal","path":{}}}"#,
                json(&self.path(id).to_string_lossy())
            );
        }
        let min = field().parse::<u64>().unwrap_or_default();
        let sort = field();
        let from = field().parse::<usize>().unwrap_or_default();
        let arg = field().to_lowercase();
        let cat = arg.parse::<u8>().unwrap_or(255);
        let mut rows = Vec::new();
        let count;
        if kind == "types" {
            let mut types = self
                .types
                .iter()
                .filter(|(_, v)| v.0 >= min)
                .collect::<Vec<_>>();
            types.sort_unstable_by(|a, b| b.1.0.cmp(&a.1.0).then(a.0.cmp(b.0)));
            count = types.len();
            for (name, (bytes, files)) in types.into_iter().skip(from).take(100) {
                rows.push(format!(
                    r#"{{"ext":{},"size":{},"count":{}}}"#,
                    json(name),
                    bytes,
                    files
                ))
            }
        } else {
            let mut matches: Vec<usize> = self
                .nodes
                .iter()
                .enumerate()
                .skip(1)
                .filter(|(_, n)| {
                    n.size.allocated >= min
                        && match kind {
                            "children" => n.parent == id,
                            "files" => !n.dir,
                            "search" => n.name.to_string_lossy().to_lowercase().contains(&arg),
                            "ext" => !n.dir && extension(&n.name) == arg,
                            "category" => !n.dir && n.cat == cat,
                            "review" => {
                                n.size.allocated > 0
                                    && !n.partial
                                    && !reason(&n.name.to_string_lossy(), n.dir).is_empty()
                            }
                            _ => false,
                        }
                })
                .map(|x| x.0)
                .collect();
            count = matches.len();
            let cmp = |a: &usize, b: &usize| {
                let x = &self.nodes[*a];
                let y = &self.nodes[*b];
                let order = match sort.trim_start_matches('-') {
                    "name" => x.name.cmp(&y.name),
                    "count" => x.files.cmp(&y.files),
                    _ => x.size.allocated.cmp(&y.size.allocated),
                };
                (if sort.starts_with('-') {
                    order.reverse()
                } else {
                    order
                })
                .then(a.cmp(b))
            };
            let end = from.saturating_add(100).min(count);
            if end < count {
                matches.select_nth_unstable_by(end, cmp);
            }
            matches.truncate(end);
            if from < end {
                if from > 0 {
                    matches.select_nth_unstable_by(from, cmp);
                }
                matches[from..].sort_unstable_by(cmp);
                rows.extend(matches[from..].iter().map(|&i| self.row(i)));
            }
        }
        let mut ancestors = vec![self.row(id)];
        let mut cur = id;
        while cur > 0 {
            cur = self.nodes[cur].parent;
            ancestors.push(self.row(cur))
        }
        ancestors.reverse();
        format!(
            r#"{{"event":"rows","request":{},"count":{},"ancestors":[{}],"items":[{}]}}"#,
            request,
            count,
            ancestors.join(","),
            rows.join(",")
        )
    }
}

/// One process per live scan. Closing the parent pipe also cancels the worker.
pub fn serve() -> io::Result<()> {
    let mut args = std::env::args_os().skip(2);
    let path = args
        .next()
        .ok_or_else(|| io::Error::other("Missing scan path"))?;
    let engine = if args.next().is_some_and(|s| s == "walk") {
        Engine::Walk
    } else {
        Engine::Batch
    };
    let cancel = Arc::new(AtomicBool::new(false));
    let flag = cancel.clone();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for line in io::stdin().lock().lines().map_while(Result::ok) {
            if line == "stop" {
                flag.store(true, Ordering::Relaxed)
            } else if line == "quit" || tx.send(line).is_err() {
                break;
            }
        }
        flag.store(true, Ordering::Relaxed);
    });
    let result = index(Path::new(&path), engine, &cancel, |s, t| {
        println!(
            r#"{{"event":"progress","files":{},"dirs":{},"size":{},"elapsed":{}}}"#,
            s.files, s.folders, s.total.allocated, t
        )
    });
    match result {
        Ok(db) => {
            println!("{}", db.summary());
            for cmd in rx {
                println!("{}", db.query(&cmd))
            }
        }
        Err(e) => println!(r#"{{"event":"error","message":{}}}"#, json(&e.to_string())),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn index_matches_serial_scanner_and_pages() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let cancel = AtomicBool::new(false);
        let serial = crate::scan(&path, Engine::Batch, 20, &cancel, |_| {}).unwrap();
        let db = index(&path, Engine::Batch, &cancel, |_, _| {}).unwrap();
        assert_eq!(db.stats, serial.stats);
        assert_eq!(db.nodes[0].size, db.stats.total);
        assert_eq!(db.categories.iter().sum::<u64>(), db.stats.total.allocated);
        assert!(
            db.query("search\t1\t0\t0\t-size\t0\tDESKTOP.RS")
                .contains("desktop.rs")
        );
        assert!(
            db.query("children\t2\t0\t0\t-size\t100")
                .contains(r#""items":[]"#)
        );
        assert!(db.query("types\t3\t0").contains(r#""ext":"rs""#));
        assert!(db.query("reveal\t4\t999999").contains("error"));
    }
    #[test]
    fn escapes_metadata() {
        assert_eq!(json("a\"b\\c\n"), r#""a\"b\\c\u000a""#);
        assert_eq!(classify("movie.mp4", OTHER, false, false), 3);
        assert_eq!(classify("x.dll", 2, false, false), 2);
        assert_eq!(classify("windows", 1, true, false), 1);
        assert_eq!(classify("Windows", OTHER, true, true), 2);
    }
}
