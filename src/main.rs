#[cfg(not(windows))]
compile_error!("ORBIT currently requires Windows and NTFS.");

use orbit::{Engine, Ranked, Report, Stats, peak_memory, scan};
use std::{
    env,
    io::{self, IsTerminal, Write},
    path::PathBuf,
    process::ExitCode,
    sync::atomic::{AtomicBool, Ordering},
};

static CANCEL: AtomicBool = AtomicBool::new(false);
#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetConsoleCtrlHandler(handler: extern "system" fn(u32) -> i32, add: i32) -> i32;
}
extern "system" fn ctrl(event: u32) -> i32 {
    if event == 0 {
        CANCEL.store(true, Ordering::Relaxed);
        1
    } else {
        0
    }
}
const HELP: &str = "ORBIT | Read-only Windows storage scanner
Usage: orbit [--engine batch|walk] [--top 1..1000] [--summary] <folder-or-drive>

  --engine batch   Read directory metadata in batches (default)
  --engine walk    Compare with per-file metadata queries
  --top N          Rank the largest N files and folders (default 20)
  --summary        Omit paths and rankings from the report
  --help           Show this help

Example: orbit --top 10 C:\\
Press Ctrl+C once to finish with partial results.";

struct Options {
    path: PathBuf,
    engine: Engine,
    top: usize,
    summary: bool,
}
fn options() -> Result<Option<Options>, String> {
    let mut args = env::args_os().skip(1);
    let mut path = None;
    let mut engine = Engine::Batch;
    let mut summary = false;
    let mut top = 20;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("-h" | "--help") => return Ok(None),
            Some("--summary") => summary = true,
            Some("--top") => {
                top = args
                    .next()
                    .and_then(|v| v.to_str()?.parse::<usize>().ok())
                    .filter(|v| (1..=1000).contains(v))
                    .ok_or("--top needs an integer from 1 to 1000")?
            }
            Some("--engine") => {
                engine = match args.next().as_deref().and_then(|s| s.to_str()) {
                    Some("batch") => Engine::Batch,
                    Some("walk") => Engine::Walk,
                    _ => return Err("Use --engine batch or --engine walk".into()),
                }
            }
            Some(s) if s.starts_with('-') => return Err(format!("Unknown option: {s}")),
            _ if path.is_none() => path = Some(PathBuf::from(arg)),
            _ => return Err("Choose one folder or drive".into()),
        }
    }
    Ok(Some(Options {
        path: path.ok_or("Choose a folder or drive. Use --help for examples.")?,
        engine,
        top,
        summary,
    }))
}

fn human(bytes: u64) -> String {
    let mut n = bytes as f64;
    for unit in ["B", "KiB", "MiB", "GiB", "TiB", "PiB"] {
        if n < 1024.0 {
            return format!("{n:.2} {unit}");
        }
        n /= 1024.;
    }
    format!("{n:.2} EiB")
}

fn ranking(title: &str, items: &[Ranked]) {
    if items.is_empty() {
        return;
    }
    println!("\n{title}\n{:>13}  {:>13}  Path", "On disk", "Logical");
    for item in items {
        println!(
            "{:>13}  {:>13}  {}",
            human(item.size.allocated),
            human(item.size.logical),
            item.path.display()
        )
    }
}

fn display(r: &Report, opts: &Options) {
    let s = r.stats;
    let incomplete = r.cancelled || s.denied + s.vanished + s.errors > 0;
    let state = if r.cancelled {
        "CANCELLED"
    } else if incomplete {
        "PARTIAL"
    } else {
        "FINISHED"
    };
    println!(
        "ORBIT  {state}  {:?}  {:.3} ms",
        opts.engine,
        r.elapsed.as_secs_f64() * 1000.
    );
    if !opts.summary {
        println!("{}", r.root.display())
    }
    if let Some(v) = r.volume {
        println!(
            "Capacity {} | Free {} | Available to you {}",
            human(v.capacity),
            human(v.free),
            human(v.available)
        );
        if !r.cancelled && v.free == v.available && v.capacity >= v.free {
            let used = v.capacity - v.free;
            println!(
                "Drive used {} | Difference from scanned allocation {:+} bytes",
                human(used),
                i128::from(used) - i128::from(s.total.allocated)
            );
        } else {
            println!("Drive reconciliation unavailable for interrupted or quota-limited scans.")
        }
    }
    println!(
        "Allocated {} ({} bytes) | Logical {} ({} bytes)",
        human(s.total.allocated),
        s.total.allocated,
        human(s.total.logical),
        s.total.logical
    );
    println!(
        "Unique files {} | Directories {} | Extra hard links {}",
        s.files, s.folders, s.hard_links
    );
    println!(
        "Skipped links/offline {} | Denied {} | Vanished {} | Other errors {}",
        s.skipped, s.denied, s.vanished, s.errors
    );
    if let Some(t) = r.first_file {
        println!("First file {:.3} ms", t.as_secs_f64() * 1000.)
    }
    if let Some(bytes) = peak_memory() {
        println!("Peak working set {}", human(bytes as u64))
    }
    if !opts.summary {
        ranking("Largest folders (nested totals overlap)", &r.folders);
        ranking("Largest files (one path per file ID)", &r.files);
        for (path, err) in &r.warnings {
            eprintln!("Warning: {} | {err}", path.display())
        }
    }
}
fn run() -> Result<u8, String> {
    if env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--desktop")) {
        return orbit::desktop::serve()
            .map(|()| 0)
            .map_err(|e| e.to_string());
    }
    let Some(opts) = options()? else {
        println!("{HELP}");
        return Ok(0);
    };
    // SAFETY: the handler is static and only writes to an atomic flag.
    if unsafe { SetConsoleCtrlHandler(ctrl, 1) } == 0 && io::stderr().is_terminal() {
        eprintln!("No console handler available. Ctrl+C may stop the process immediately.");
    }
    let interactive = io::stderr().is_terminal() && !opts.summary;
    let report = scan(
        &opts.path,
        opts.engine,
        if opts.summary { 0 } else { opts.top },
        &CANCEL,
        |s: &Stats| {
            if interactive {
                eprint!(
                    "\rScanning  {} files  {} directories  {} on disk    ",
                    s.files,
                    s.folders,
                    human(s.total.allocated)
                );
                let _ = io::stderr().flush();
            }
        },
    )
    .map_err(|e| e.to_string())?;
    if interactive && report.elapsed.as_millis() >= 250 {
        eprintln!()
    }
    display(&report, &opts);
    Ok(if report.cancelled { 130 } else { 0 })
}
fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("orbit: {e}");
            ExitCode::FAILURE
        }
    }
}
