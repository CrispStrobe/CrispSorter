//! Read a local source once: fingerprint it, keep its bytes for extraction
//! when it is small enough, and record a cheap file-system identity that the
//! index writer compares under its lease instead of reading the file again.
//!
//! # What the identity check guarantees
//!
//! The SHA-256 fingerprint always describes the bytes that were read. For a
//! file read into memory, extraction uses exactly those bytes, so the indexed
//! text and the fingerprint cannot disagree. Larger files (and formats whose
//! extractor only reads from a path) are hashed by streaming and extracted
//! from the path afterwards.
//!
//! Before the writer commits, it must prove the source has not changed since
//! it was read. [`SourceVerifyMode::Full`] re-hashes every source under the
//! lease (the strict, byte-level proof). [`SourceVerifyMode::Identity`], the
//! default, re-reads only file-system metadata and accepts the source when it
//! still reports the same identity it had while it was read:
//!
//! * Windows: volume serial number, file index, size, last-write time and
//!   change time (100 ns units), read from an open handle.
//! * Unix: device, inode, size, modification time and status-change time
//!   (nanoseconds).
//!
//! The identity is captured from the reading handle before the first byte
//! and again after the last one; if the two differ, or the byte count does
//! not match the size, no identity is recorded and the writer re-hashes.
//! The writer also re-hashes whenever the current identity differs or cannot
//! be read. A difference therefore never passes silently; the residual risk is
//! an in-place rewrite that keeps the size and restores both timestamps (a
//! tool that resets times deliberately, or a file system that does not
//! update them, such as some network or FUSE mounts). On Unix the
//! status-change time cannot be set by user programs, so such a rewrite is
//! detected there. Use `Full` where byte-level proof is required.
//! Platforms without an identity implementation always re-hash.

use sha2::{Digest, Sha256};
use std::io::{self, Read};
use std::path::Path;

/// Files up to this size are read into memory once and shared between
/// fingerprinting and extraction.
pub const SHARED_READ_BYTES: u64 = 64 * 1024 * 1024;

/// How the index writer proves, under its lease, that a source is unchanged.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceVerifyMode {
    /// Compare the file-system identity recorded while reading; re-hash only
    /// when it differs or is unavailable.
    #[default]
    Identity,
    /// Re-hash every source under the writer lease.
    Full,
}

impl SourceVerifyMode {
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "identity" => Some(Self::Identity),
            "full" => Some(Self::Full),
            _ => None,
        }
    }
}

/// File-system identity of an opened source. Units are platform specific;
/// values are only ever compared with values from the same platform call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceIdentity {
    len: u64,
    device: u64,
    file: u64,
    modified: i128,
    changed: i128,
}

/// The result of reading a source once.
pub struct SourceRead {
    /// Lower-case hex SHA-256 of every byte read.
    pub sha256: String,
    /// The bytes, when the caller asked to keep them and the file fit.
    pub bytes: Option<Vec<u8>>,
    /// `None` when the identity could not be read or changed while reading.
    pub identity: Option<SourceIdentity>,
    /// Size and modification time observed on the reading handle.
    pub len: u64,
    pub modified: Option<std::time::SystemTime>,
}

/// Read `path` once. Files of at most `keep_bytes_up_to` bytes are returned in
/// memory; larger ones are hashed by streaming. Pass `0` to always stream.
pub fn read_source(path: &Path, keep_bytes_up_to: u64) -> io::Result<SourceRead> {
    let mut file = std::fs::File::open(path)?;
    let before = file_identity(&file).ok();
    let metadata = file.metadata()?;
    let mut digest = Sha256::new();
    let mut total = 0u64;
    let mut bytes = None;
    if metadata.len() <= keep_bytes_up_to {
        let mut buffer = Vec::with_capacity(metadata.len() as usize);
        // Bounded: a file that grows past the limit while being read is
        // finished by streaming and extracted from its path instead.
        (&mut file).take(keep_bytes_up_to + 1).read_to_end(&mut buffer)?;
        digest.update(&buffer);
        total = buffer.len() as u64;
        if total <= keep_bytes_up_to { bytes = Some(buffer); }
    }
    if bytes.is_none() {
        let mut chunk = vec![0u8; 256 * 1024];
        loop {
            let read = file.read(&mut chunk)?;
            if read == 0 { break; }
            digest.update(&chunk[..read]);
            total += read as u64;
        }
    }
    let after = file_identity(&file).ok();
    let identity = match (before, after) {
        (Some(before), Some(after)) if before == after && before.len == total => Some(before),
        _ => None,
    };
    Ok(SourceRead {
        sha256: hex::encode(digest.finalize()),
        bytes,
        identity,
        len: total,
        modified: metadata.modified().ok(),
    })
}

/// The identity `path` reports now, without reading its contents.
pub fn current_identity(path: &Path) -> io::Result<SourceIdentity> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_BACKUP_SEMANTICS, FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
        };
        // Attribute access only: no data is read and no writer is blocked.
        let file = std::fs::OpenOptions::new()
            .access_mode(FILE_READ_ATTRIBUTES)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)?;
        file_identity(&file)
    }
    #[cfg(not(windows))]
    {
        let file = std::fs::File::open(path)?;
        file_identity(&file)
    }
}

#[cfg(windows)]
fn file_identity(file: &std::fs::File) -> io::Result<SourceIdentity> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        FileBasicInfo, GetFileInformationByHandle, GetFileInformationByHandleEx, BY_HANDLE_FILE_INFORMATION,
        FILE_BASIC_INFO,
    };
    let handle = file.as_raw_handle() as windows_sys::Win32::Foundation::HANDLE;
    // SAFETY: both structures are plain data written by the calls below, and
    // `handle` stays open for the duration of the borrow of `file`.
    let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
    if unsafe { GetFileInformationByHandle(handle, &mut info) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let mut basic: FILE_BASIC_INFO = unsafe { std::mem::zeroed() };
    if unsafe {
        GetFileInformationByHandleEx(handle, FileBasicInfo, (&mut basic as *mut FILE_BASIC_INFO).cast(),
            std::mem::size_of::<FILE_BASIC_INFO>() as u32)
    } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(SourceIdentity {
        len: (u64::from(info.nFileSizeHigh) << 32) | u64::from(info.nFileSizeLow),
        device: u64::from(info.dwVolumeSerialNumber),
        file: (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
        modified: i128::from(basic.LastWriteTime),
        changed: i128::from(basic.ChangeTime),
    })
}

#[cfg(unix)]
fn file_identity(file: &std::fs::File) -> io::Result<SourceIdentity> {
    use std::os::unix::fs::MetadataExt;
    let metadata = file.metadata()?;
    let nanos = |seconds: i64, nanos: i64| i128::from(seconds) * 1_000_000_000 + i128::from(nanos);
    Ok(SourceIdentity {
        len: metadata.len(),
        device: metadata.dev(),
        file: metadata.ino(),
        modified: nanos(metadata.mtime(), metadata.mtime_nsec()),
        changed: nanos(metadata.ctime(), metadata.ctime_nsec()),
    })
}

#[cfg(not(any(windows, unix)))]
fn file_identity(_file: &std::fs::File) -> io::Result<SourceIdentity> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "no source identity on this platform"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sha(bytes: &[u8]) -> String { hex::encode(Sha256::digest(bytes)) }

    #[test]
    fn small_files_are_kept_and_hashed_once() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        std::fs::write(&path, b"hello world").unwrap();
        let read = read_source(&path, SHARED_READ_BYTES).unwrap();
        assert_eq!(read.bytes.as_deref(), Some(&b"hello world"[..]));
        assert_eq!(read.sha256, sha(b"hello world"));
        assert_eq!(read.len, 11);
        #[cfg(any(windows, unix))]
        assert_eq!(read.identity.as_ref(), Some(&current_identity(&path).unwrap()));
    }

    #[test]
    fn files_over_the_limit_are_streamed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("big.bin");
        let data = vec![7u8; 300_000];
        std::fs::write(&path, &data).unwrap();
        let read = read_source(&path, 1000).unwrap();
        assert!(read.bytes.is_none());
        assert_eq!(read.sha256, sha(&data));
        assert_eq!(read.len, data.len() as u64);
        let streamed = read_source(&path, 0).unwrap();
        assert_eq!(streamed.sha256, read.sha256);
    }

    #[cfg(any(windows, unix))]
    #[test]
    fn rewriting_a_source_changes_its_identity() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        std::fs::write(&path, b"first version").unwrap();
        let read = read_source(&path, SHARED_READ_BYTES).unwrap();
        let recorded = read.identity.unwrap();
        // Same length, new bytes, explicitly later modification time.
        std::fs::write(&path, b"other version").unwrap();
        let file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
        file.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(5)).unwrap();
        drop(file);
        assert_ne!(current_identity(&path).unwrap(), recorded);
        // Replacing the file by rename yields another file object.
        let replacement = dir.path().join("b.txt");
        std::fs::write(&replacement, b"first version").unwrap();
        let before = current_identity(&path).unwrap();
        std::fs::rename(&replacement, &path).unwrap();
        assert_ne!(current_identity(&path).unwrap(), before);
    }

    #[test]
    fn verify_mode_names() {
        assert_eq!(SourceVerifyMode::from_name("full"), Some(SourceVerifyMode::Full));
        assert_eq!(SourceVerifyMode::from_name(" Identity "), Some(SourceVerifyMode::Identity));
        assert_eq!(SourceVerifyMode::from_name("none"), None);
        assert_eq!(SourceVerifyMode::default(), SourceVerifyMode::Identity);
    }
}
