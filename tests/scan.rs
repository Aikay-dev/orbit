#![cfg(windows)]
use orbit::{Engine, Report, scan};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "orbit-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}

fn run(root: &Path, engine: Engine, top: usize) -> Report {
    scan(root, engine, top, &AtomicBool::new(false), |_| {}).unwrap()
}

#[test]
fn nested_unicode_names_and_bounded_rankings() {
    let root = Fixture::new();
    let a = root.0.join("a").join("Łódź-🪐");
    let b = root.0.join("b");
    fs::create_dir_all(&a).unwrap();
    fs::create_dir(&b).unwrap();
    fs::write(a.join("big.bin"), [1; 17000]).unwrap();
    fs::write(b.join("small.bin"), [2; 4096]).unwrap();
    fs::write(root.0.join("empty"), []).unwrap();
    let batch = run(&root.0, Engine::Batch, 2);
    let walk = run(&root.0, Engine::Walk, 2);
    assert_eq!(batch.stats, walk.stats);
    assert_eq!(batch.files, walk.files);
    assert_eq!(batch.folders, walk.folders);
    assert_eq!(batch.stats.files, 3);
    assert_eq!(batch.stats.folders, 4);
    assert_eq!(batch.stats.hard_links, 0);
    assert_eq!(batch.stats.total.logical, 21096);
    assert!(batch.stats.total.allocated > 0);
    assert_eq!(batch.files.len(), 2);
    assert_eq!(batch.files[0].path, a.join("big.bin"));
    assert_eq!(batch.files[1].size.logical, 4096);
    assert_eq!(batch.folders.len(), 2);
    assert!(batch.folders.iter().all(|d| d.size.logical == 17000));
    assert!(batch.volume.is_none());
    assert!(batch.warnings.is_empty());
}

#[test]
#[ignore = "requires permission to create NTFS hard links, run explicitly on Windows CI"]
fn shared_file_has_one_owner() {
    let root = Fixture::new();
    let a = root.0.join("a");
    let b = root.0.join("b");
    fs::create_dir(&a).unwrap();
    fs::create_dir(&b).unwrap();
    fs::write(b.join("original"), [1; 17000]).unwrap();
    fs::hard_link(b.join("original"), a.join("link")).unwrap();
    for engine in [Engine::Batch, Engine::Walk] {
        let report = run(&root.0, engine, 20);
        assert_eq!(report.stats.hard_links, 1);
        assert_eq!(report.stats.files, 1);
        assert_eq!(report.stats.total.logical, 17000);
        assert_eq!(report.files[0].path, a.join("link"));
        assert_eq!(report.folders[0].size, report.stats.total);
        assert_eq!(report.folders[1].size.logical, 0);
    }
}

#[test]
fn multiple_batches_count_every_entry_once() {
    let root = Fixture::new();
    for i in 0..400 {
        fs::write(root.0.join(format!("{i:04}-{}", "f".repeat(75))), [42; 3]).unwrap();
    }
    let report = run(&root.0, Engine::Batch, 0);
    assert_eq!(report.stats.files, 400);
    assert_eq!(report.stats.total.logical, 1200);
    assert_eq!(report.stats, run(&root.0, Engine::Walk, 0).stats);
    assert!(report.files.is_empty());
    assert!(report.warnings.is_empty());
}

#[test]
fn empty_and_precancelled_scans_are_distinct() {
    let root = Fixture::new();
    for engine in [Engine::Batch, Engine::Walk] {
        let empty = run(&root.0, engine, 20);
        assert_eq!(empty.stats.files, 0);
        assert_eq!(empty.stats.folders, 1);
        assert!(!empty.cancelled);
        assert!(empty.first_file.is_none());
        let cancelled = scan(&root.0, engine, 20, &AtomicBool::new(true), |_| {}).unwrap();
        assert!(cancelled.cancelled);
        assert_eq!(cancelled.stats.folders, 0);
    }
}

#[test]
fn long_paths_work_and_regular_files_are_rejected_as_roots() {
    let root = Fixture::new();
    let deep = root.0.join("subdir".repeat(25)).join("层".repeat(130));
    fs::create_dir_all(&deep).unwrap();
    let file = deep.join("résumé.txt");
    fs::write(&file, b"hello").unwrap();
    for engine in [Engine::Batch, Engine::Walk] {
        let report = run(&root.0, engine, 1);
        assert_eq!(report.files[0].path, file);
        assert_eq!(report.stats.total.logical, 5);
        assert!(scan(&file, engine, 20, &AtomicBool::new(false), |_| {}).is_err());
    }
}

#[test]
fn cli_rejects_bad_options_and_does_not_expose_paths_in_summary() {
    let root = Fixture::new();
    fs::write(root.0.join("private.txt"), b"test").unwrap();
    let command = || Command::new(env!("CARGO_BIN_EXE_orbit"));
    for args in [
        vec![],
        vec!["--top", "0", "."],
        vec!["--engine", "other", "."],
        vec!["--oops"],
    ] {
        assert!(!command().args(args).output().unwrap().status.success());
    }
    let output = command().arg("--summary").arg(&root.0).output().unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("Unique files 1"));
    assert!(!text.contains("private.txt"));
    assert!(!text.contains("orbit-test-"));
}
