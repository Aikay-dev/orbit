# ORBIT · Windows storage explorer

A Windows storage explorer with read-only scans and a separate Quick cleanup page. Find the largest folders and files, see how much space Windows reports for each and check how much of a drive ORBIT could account for.

ORBIT 0.3.0 is a Windows x64 desktop preview. It combines a Rust NTFS scanner with a WPF window and an embedded WebView2 interface. Scanning runs locally without a server, sign-in or administrator access. The optional Windows component cleanup asks for elevation.

## Using ORBIT

Run the per-user setup program or extract all seven files from the portable ZIP into one folder and launch `Orbit.exe`. The app uses Windows 11, .NET Framework 4.8 and the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). Local builds are unsigned. To upgrade, exit ORBIT including any copy in the notification area and run the new setup.

1. Select an NTFS drive and click **Scan drive**, or choose **Scan a folder**. Stop at any time to see the available results.
2. Select a category or open Explorer. Browse folders, inspect large files, group by extension or explore a proportional map. Ctrl+K searches the current scan. Use the title bar arrows or Alt+Left and Alt+Right to revisit locations. A new scan clears navigation history. The map shows the current page of up to 100 items.
3. Use **Review** to inspect common caches, installers, project outputs and virtual disks. The details panel can copy the path or show the item in Windows File Explorer. Scanning and Review never remove files.
4. To compare scans, turn on **Settings → History** and scan the same location twice. F5 rescans. Use the arrow beside Scan to minimize to the tray.
5. Open **Cleanup** from the sidebar or Overview. The page works without a scan and always targets this Windows account and PC, even when another drive is selected.

## Quick cleanup

- **Temporary files** previews up to 500 nonempty .tmp files directly in `%LOCALAPPDATA%\Temp`. Both creation and last write must be at least 14 days old. Open **View files** to check names, sizes and dates. Old files may still matter. **Clean files** requires confirmation and permanently removes the eligible batch, bypassing the Recycle Bin. The displayed total is file length, and actual space recovered can differ.
- ORBIT skips subfolders, links, hidden, read-only, offline, system and locked files. It checks the final path, file identity, attributes, size and timestamps on an exclusive handle again before removal. Changed or unavailable files are skipped. Rescan to update an earlier storage report.
- **Windows Update cleanup** requests the built-in [StartComponentCleanup task](https://learn.microsoft.com/windows-hardware/manufacture/desktop/clean-up-the-winsxs-folder?view=windows-11) through an administrator prompt. Windows decides which superseded components qualify. Starting the task does not confirm completion or a space saving. ORBIT never removes files from WinSxS directly.
- **Disk Cleanup** and **Cleanup recommendations** open Windows tools. Review the selections there before removing any files.

**Privacy.** The current index stays in memory. Scanning another location replaces it. Optional history keeps paths, sizes and timestamps of up to 200 top-level folders per snapshot. Only comparable, fully measured folders in both scans contribute to changes. Cancelled scans are excluded. Data is saved under `%LOCALAPPDATA%\Orbit\Data` with preferences and a separate WebView2 profile. History is off by default. Clear saved summaries in Settings. Uninstalling the app leaves local settings and history intact.

**Coverage.** Categories are estimates based on file and folder names. Unaccounted space is the difference between reported volume usage and measured files. It can include filesystem metadata and protected storage. Review the scan details before drawing conclusions. A scan is a live measurement, not a filesystem snapshot.

## Build the Windows app

Install stable Rust for x64 MSVC, Visual Studio 2022 with C++ tools and a Windows SDK, and PowerShell. Use the WebView2 SDK installed with Visual Studio or extract [Microsoft.Web.WebView2 1.0.2592.51](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.2592.51) and pass its root directory as `-Sdk`.

```powershell
.\scripts\build-windows.ps1
.\scripts\test-package.ps1
.\target\windows\ORBIT\Orbit.exe
```

The build produces `ORBIT-Setup-0.3.0-x64.exe` and `ORBIT-0.3.0-Windows-x64.zip` in `target\windows`. The package test checks installer extraction, window commands, navigation history, layout and cleanup using disposable files. It launches the portable app in a hidden test window without accessing your cleanup candidates or starting system maintenance. It does not install software or create shortcuts. Its test log and local screenshots can contain machine paths. Keep the target directory private.

## Run the Rust CLI

The scanner has no third-party Rust dependencies. Its standalone CLI uses a serial traversal with bounded rankings. The desktop app uses a parallel worker and keeps a larger, searchable in-memory index.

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

- `src/desktop.rs` implements parallel indexing, per-folder aggregation and paged metadata queries.
- `desktop/` contains the WPF and WebView2 host, embedded HTML, CSS and JavaScript, and setup program. QuickCleanup.cs handles temporary file verification and removal.

See the [contributing guide](CONTRIBUTING.md). ORBIT source is licensed under [MIT](LICENSE). Microsoft components are covered by [their own terms](desktop/THIRD-PARTY-NOTICES.txt).
