use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FileCheck {
    pub path: String,
    pub file_key: Option<String>,
    pub size: Option<u64>,
    pub sha256: Option<String>,
    pub is_link: bool,
    pub in_place: bool,
}

pub struct Source {
    pub path: String,
    pub read_from: PathBuf,
    pub in_place: bool,
}

pub fn sha256(path: &Path) -> Option<String> {
    let mut file = fs::File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Some(format!("{:x}", hasher.finalize()))
}

#[cfg(unix)]
fn native_key(path: &Path) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    let meta = fs::metadata(path).ok()?;
    Some(format!("{:x}:{:x}", meta.dev(), meta.ino()))
}

#[cfg(windows)]
fn native_key(path: &Path) -> Option<String> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{FileIdInfo, GetFileInformationByHandleEx, FILE_ID_INFO};

    let file = fs::File::open(path).ok()?;
    let mut info: FILE_ID_INFO = unsafe { std::mem::zeroed() };
    let ok = unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FileIdInfo,
            std::ptr::from_mut(&mut info).cast(),
            std::mem::size_of::<FILE_ID_INFO>() as u32,
        )
    };
    let id = u128::from_le_bytes(info.FileId.Identifier);
    (ok != 0 && id != 0).then(|| format!("{:x}:{id:x}", info.VolumeSerialNumber))
}

pub fn file_key(path: &Path) -> Option<String> {
    native_key(path).or_else(|| fs::canonicalize(path).ok().map(|real| real.to_string_lossy().into_owned()))
}

fn is_link(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink())
}

pub fn check(sources: &[Source]) -> Vec<FileCheck> {
    let mut checks: Vec<FileCheck> = sources
        .iter()
        .map(|s| FileCheck {
            path: s.path.clone(),
            file_key: file_key(&s.read_from),
            size: fs::metadata(&s.read_from).ok().map(|m| m.len()),
            sha256: None,
            is_link: is_link(&s.read_from),
            in_place: s.in_place,
        })
        .collect();

    let mut by_size: HashMap<u64, HashMap<String, Vec<usize>>> = HashMap::new();
    for (i, c) in checks.iter().enumerate() {
        if let (Some(size), Some(key)) = (c.size, &c.file_key) {
            by_size.entry(size).or_default().entry(key.clone()).or_default().push(i);
        }
    }
    for files in by_size.values().filter(|files| files.len() > 1) {
        for names in files.values() {
            let hash = sha256(&sources[names[0]].read_from);
            for &i in names {
                checks[i].sha256.clone_from(&hash);
            }
        }
    }
    checks
}

pub fn verify(remove: &Path, keep: &[PathBuf], expected: &str) -> Result<(), String> {
    let changed = |path: &Path| format!("the file changed or is gone, nothing was deleted: {}", path.display());
    if keep.is_empty() {
        return Err("no other copy would be left, nothing was deleted".into());
    }
    if is_link(remove) {
        return Err(format!("this is only a link to another file, nothing was deleted: {}", remove.display()));
    }
    let key = file_key(remove).ok_or_else(|| changed(remove))?;
    for path in keep {
        if file_key(path).ok_or_else(|| changed(path))? == key {
            return Err(format!("both paths lead to the same file, nothing was deleted: {}", path.display()));
        }
    }
    for path in keep.iter().map(PathBuf::as_path).chain([remove]) {
        if sha256(path).as_deref() != Some(expected) {
            return Err(changed(path));
        }
    }
    Ok(())
}
