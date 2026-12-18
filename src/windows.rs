//! Narrow Win32 boundary. Decode variable-length records from bounded byte
//! slices instead of casting directory buffers into references to C structs.
use crate::{Entry, Size};
use std::{
    ffi::{OsString, c_void},
    fs::{self, File, OpenOptions},
    io,
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::{Component, Path, PathBuf, Prefix},
    ptr::null_mut,
};

const DIRECTORY: u32 = 0x10;
const REPARSE: u32 = 0x400;
const OFFLINE: u32 = 0x1000;
const RECALL_ON_OPEN: u32 = 0x40000;
const RECALL_ON_DATA_ACCESS: u32 = 0x400000;
const SKIP: u32 = REPARSE | OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS;
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x00200000;
const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x02000000;
const FILE_LIST_DIRECTORY: u32 = 1;
const FILE_READ_ATTRIBUTES: u32 = 0x80;
const FILE_STANDARD_INFO: u32 = 1;
const FILE_ATTRIBUTE_TAG_INFO: u32 = 9;
const FILE_ID_INFO: u32 = 18;
const FILE_ID_EXTD_DIRECTORY_INFO: u32 = 19;
const ERROR_NO_MORE_FILES: i32 = 18;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetFileInformationByHandleEx(
        file: *mut c_void,
        class: u32,
        buffer: *mut c_void,
        size: u32,
    ) -> i32;
    fn GetDriveTypeW(root: *const u16) -> u32;
    fn GetVolumeInformationW(
        root: *const u16,
        name: *mut u16,
        n: u32,
        serial: *mut u32,
        max: *mut u32,
        flags: *mut u32,
        fs: *mut u16,
        len: u32,
    ) -> i32;
    fn GetDiskFreeSpaceExW(
        root: *const u16,
        available: *mut u64,
        total: *mut u64,
        free: *mut u64,
    ) -> i32;
    fn GetCurrentProcess() -> *mut c_void;
    fn K32GetProcessMemoryInfo(process: *mut c_void, info: *mut Counters, size: u32) -> i32;
}
#[repr(C)]
#[derive(Default)]
struct Counters {
    cb: u32,
    page_faults: u32,
    peak_working_set: usize,
    other: [usize; 7],
}

pub fn peak_memory() -> Option<usize> {
    let size = size_of::<Counters>() as u32;
    let mut info = Counters {
        cb: size,
        ..Default::default()
    };
    // SAFETY: PROCESS_MEMORY_COUNTERS has two DWORDs and eight SIZE_T fields.
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut info, size) };
    (ok != 0).then_some(info.peak_working_set)
}

#[derive(Clone, Copy, Debug)]
pub struct Volume {
    pub capacity: u64,
    pub free: u64,
    pub available: u64,
}

pub fn prepare(path: &Path) -> io::Result<(PathBuf, Option<Volume>)> {
    let path = std::path::absolute(path)?;
    let Some(Component::Prefix(prefix)) = path.components().next() else {
        return Err(io::Error::other("Expected a drive path"));
    };
    if !matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)) {
        return Err(io::Error::other("Only local drive paths are supported"));
    }
    let mut parents = path.ancestors().collect::<Vec<_>>();
    let drive = parents.pop().unwrap();
    let wide: Vec<_> = drive.as_os_str().encode_wide().chain([0]).collect();
    let mut format = [0u16; 32];
    // SAFETY: root is NUL terminated. Optional outputs are null, and
    // the filesystem name buffer is sized in UTF-16 code units.
    unsafe {
        if !matches!(GetDriveTypeW(wide.as_ptr()), 2 | 3) {
            return Err(io::Error::other("Choose a local fixed or removable drive"));
        }
        if GetVolumeInformationW(
            wide.as_ptr(),
            null_mut(),
            0,
            null_mut(),
            null_mut(),
            null_mut(),
            format.as_mut_ptr(),
            format.len() as u32,
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
    }
    if !format.starts_with(&[78, 84, 70, 83, 0]) {
        return Err(io::Error::other("Choose a local NTFS drive or folder"));
    }
    for parent in parents.iter().rev() {
        let meta = fs::symlink_metadata(parent)?;
        if meta.file_attributes() & SKIP != 0 || !meta.is_dir() {
            return Err(io::Error::other(
                "Choose a local directory without reparse points or cloud placeholders",
            ));
        }
    }
    let volume = if parents.is_empty() {
        let (mut capacity, mut free, mut available) = (0, 0, 0);
        // SAFETY: all output pointers refer to writable 64-bit values.
        if unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut available, &mut capacity, &mut free) }
            == 0
        {
            return Err(io::Error::last_os_error());
        }
        Some(Volume {
            capacity,
            free,
            available,
        })
    } else {
        None
    };
    Ok((path, volume))
}

fn query(file: &File, class: u32, buffer: &mut [u8]) -> io::Result<()> {
    // SAFETY: handle lives through the call, the slice gives its exact capacity.
    // All callers use buffers smaller than u32::MAX. No pointers are retained.
    if unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            class,
            buffer.as_mut_ptr().cast(),
            buffer.len() as u32,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn open(path: &Path, directory: bool) -> io::Result<File> {
    let access = FILE_READ_ATTRIBUTES | if directory { FILE_LIST_DIRECTORY } else { 0 };
    let file = OpenOptions::new()
        .access_mode(access)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    let mut tags = [0; 8];
    query(&file, FILE_ATTRIBUTE_TAG_INFO, &mut tags)?;
    let attrs = word(&tags, 0);
    if attrs & SKIP != 0 || (attrs & DIRECTORY != 0) != directory {
        return Err(io::Error::other("Entry changed or is no longer local"));
    }
    Ok(file)
}

fn word(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}
fn large(bytes: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap())
}

fn file_info(path: &Path) -> io::Result<Entry> {
    let file = open(path, false)?;
    let mut standard = [0; 24];
    let mut id = [0; 24];
    query(&file, FILE_STANDARD_INFO, &mut standard)?;
    query(&file, FILE_ID_INFO, &mut id)?;
    Ok(Entry::File(
        id[8..24].try_into().unwrap(),
        Size {
            allocated: large(&standard, 0),
            logical: large(&standard, 8),
        },
    ))
}

pub fn walk(
    path: &Path,
    mut visit: impl FnMut(OsString, io::Result<Entry>) -> bool,
) -> io::Result<()> {
    for item in fs::read_dir(path)? {
        let item = match item {
            Ok(item) => item,
            Err(err) => {
                if !visit(OsString::new(), Err(err)) {
                    break;
                }
                continue;
            }
        };
        let entry = item.metadata().and_then(|meta| {
            let attrs = meta.file_attributes();
            if attrs & SKIP != 0 {
                Ok(Entry::Skipped)
            } else if meta.is_dir() {
                Ok(Entry::Directory)
            } else {
                file_info(&item.path())
            }
        });
        if !visit(item.file_name(), entry) {
            break;
        }
    }
    Ok(())
}

// FILE_ID_EXTD_DIR_INFO has a fixed 88-byte header followed by a counted
// UTF-16 filename. NextEntryOffset == 0 ends this batch, not the directory.
fn parse_batch(
    mut buf: &[u8],
    visit: &mut impl FnMut(OsString, io::Result<Entry>) -> bool,
) -> io::Result<bool> {
    const HEADER: usize = 88;
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Invalid directory record");
    loop {
        if buf.len() < HEADER {
            return Err(invalid());
        }
        let next = word(buf, 0) as usize;
        let len = word(buf, 60) as usize;
        if len == 0
            || len % 2 != 0
            || len > 510
            || HEADER + len > buf.len()
            || (next != 0 && (next < HEADER + len || next > buf.len()))
        {
            return Err(invalid());
        }
        let data = &buf[HEADER..HEADER + len];
        if data != [46, 0] && data != [46, 0, 46, 0] {
            let mut name = [0u16; 255];
            for (dst, src) in name.iter_mut().zip(data.chunks_exact(2)) {
                *dst = u16::from_le_bytes([src[0], src[1]]);
                if matches!(*dst, 0 | 47 | 58 | 92) {
                    return Err(invalid());
                }
            }
            let attrs = word(buf, 56);
            let entry = if attrs & SKIP != 0 {
                Entry::Skipped
            } else if attrs & DIRECTORY != 0 {
                Entry::Directory
            } else {
                Entry::File(
                    buf[72..88].try_into().unwrap(),
                    Size {
                        allocated: large(buf, 48),
                        logical: large(buf, 40),
                    },
                )
            };
            if !visit(OsString::from_wide(&name[..len / 2]), Ok(entry)) {
                return Ok(false);
            }
        }
        if next == 0 {
            return Ok(true);
        }
        buf = &buf[next..];
    }
}

pub fn batch(
    path: &Path,
    buf: &mut [u8],
    mut visit: impl FnMut(OsString, io::Result<Entry>) -> bool,
) -> io::Result<()> {
    let file = open(path, true)?;
    loop {
        match query(&file, FILE_ID_EXTD_DIRECTORY_INFO, buf) {
            Ok(()) => {
                if !parse_batch(buf, &mut visit)? {
                    return Ok(());
                }
            }
            Err(e) if e.raw_os_error() == Some(ERROR_NO_MORE_FILES) => return Ok(()),
            Err(e) => return Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skips_reparse_and_cloud_entries_before_descending() {
        for flag in [OFFLINE, RECALL_ON_OPEN, RECALL_ON_DATA_ACCESS, REPARSE] {
            let mut record = [0; 96];
            record[56..60].copy_from_slice(&(flag | DIRECTORY).to_le_bytes());
            record[60] = 2;
            record[88] = b'x';
            let mut visits = 0;
            parse_batch(&record, &mut |_, entry| {
                assert!(matches!(entry, Ok(Entry::Skipped)));
                visits += 1;
                true
            })
            .unwrap();
            assert_eq!(visits, 1);
        }
    }
    #[test]
    fn rejects_truncated_and_overlapping_records() {
        let mut b = [0; 96];
        for (next, len) in [(0u32, 0u32), (0, 3), (0, 10), (80, 2), (99, 2)] {
            b[..4].copy_from_slice(&next.to_le_bytes());
            b[60..64].copy_from_slice(&len.to_le_bytes());
            b[88] = b'x';
            assert!(parse_batch(&b, &mut |_, _| panic!()).is_err());
        }
    }
}
