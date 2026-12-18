# ORBIT

A read-only Windows storage explorer. Find the largest folders and files, see how much space Windows reports for each and check how much of a drive ORBIT could account for.

This first prototype includes a Rust library, a command-line app and a repeatable comparison of two ways to scan NTFS. The desktop interface and scan history are planned. There are no cleanup commands, cloud services or background tasks.

## Run locally

Use Windows 11 x64, a local NTFS volume, stable Rust with the MSVC toolchain and the Visual Studio C++ build tools with a Windows SDK. The scanner has no third-party dependencies.

```powershell
cargo build --release --locked --offline
.\target\release\orbit.exe --top 10 "$HOME\Downloads"
.\target\release\orbit.exe C:\
```

A normal user account is enough. Press Ctrl+C to stop the scan and keep the available results. Use `--summary` to avoid printing folder names or file paths. Run `orbit.exe --help` for all options.

## Reading the results

- **Allocated** is the sum of Windows-reported file allocation sizes. **Logical** measures the lengths of those files. Sparse, compressed and resident files may differ. These figures are estimates of local storage, not a prediction of how many bytes deletion would release.
- Folders include their descendants. Adding parent and child sizes together double-counts space. The selected root appears in the summary and is excluded from folder rankings.
- A file with several hard links counts once. The first path encountered gets the allocation. ORBIT processes files in each directory before visiting its subdirectories in sorted order.
- ORBIT skips reparse points, including junctions, symbolic links and many cloud entries. It also skips files flagged for offline access or recall. The scan reads metadata only.
- **PARTIAL** means some paths could not be measured. See the counts for permissions, disappearing entries and other errors. A scan runs against a live filesystem, so changes during enumeration can affect results.
- Whole-drive reports compare Windows usage at the start with the scanned allocation. Differences can include filesystem overhead, unscanned paths, alternate streams, snapshots and writes during the scan. A negative difference is possible. Folder-only scans omit this comparison.
- A completed or partial report exits with 0. Bad arguments and root failures exit with 1. User cancellation exits with 130. Check coverage before relying on any total.

## Benchmark

```powershell
.\scripts\benchmark.ps1 -Path "$env:WINDIR\Fonts" -Repeats 5
```

Choose an existing, stable local folder. The script runs both engines once to warm up, alternates their order, and reports the median of the following runs. It checks counts and sizes and stops if they differ or if a scan reports errors. The timings cover the scan itself, excluding terminal output. Summary mode disables rankings for both engines.

| Engine | How metadata is collected |
| --- | --- |
| `batch` (default) | Read multiple NTFS entries, sizes and file IDs per Windows API call. |
| `walk` | Use Rust directory iteration and open each regular file for metadata queries. |

For a useful comparison include Windows version, hardware, sample size, scan coverage and both timings. Remove personal paths before sharing reports.

## Code map

- `src/lib.rs` contains traversal, deduplication, bounded rankings, progress and cancellation.
- `src/windows.rs` isolates the Windows calls and validates variable-length directory records.
- `src/main.rs` implements terminal output, arguments and Ctrl+C handling.
- `tests/scan.rs` checks the scanner on temporary NTFS fixtures.

See [the product plan](ORBIT-Plan.md) and [contributing guide](CONTRIBUTING.md).
