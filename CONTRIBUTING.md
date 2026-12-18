# Contributing to ORBIT

Help us explain where disk space goes while keeping scans local, read-only and easy to verify. Useful first contributions include reproducible test cases, accessibility feedback and measurements on different storage devices.

## Before opening a change

Run the following checks on Windows with stable Rust, rustfmt and Clippy.

```powershell
cargo fmt --all -- --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
cargo test --locked --offline --test scan shared_file_has_one_owner -- --ignored
cargo build --release --locked --offline
.\scripts\build-windows.ps1
.\scripts\test-package.ps1
```

The shared file test needs permission to create hard links inside the temporary test directory. It runs separately so restricted development environments can run the standard suite. The desktop smoke test requires the WebView2 runtime.

## Changes to the scanner

Keep Windows calls inside the platform module. Explain the safety of each unsafe block. Test parsing failures with synthetic records and verify real behavior with small temporary files. Treat links, protected locations and cloud placeholders as explicit coverage decisions.

For performance changes, compare release builds on the same input. Include the number of files, directories, skipped entries, errors, allocated and logical bytes, peak working set and median times. Flag differences in coverage before interpreting speed. Do not commit logs containing personal filenames or copies of real user data.

For bugs, include the Windows version, filesystem type, command with a sanitized path, expected result and observed result. A tiny synthetic example helps other contributors reproduce the issue.
