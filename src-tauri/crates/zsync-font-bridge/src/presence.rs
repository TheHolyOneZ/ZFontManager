use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use interprocess::local_socket::{prelude::*, Name, Stream};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Endpoint {
    Socket { path: PathBuf },
    Pipe { name: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Presence {
    pub app: String,
    pub version: String,
    pub protocol: u32,
    pub pid: u32,
    pub endpoint: Endpoint,
    pub token: String,
}

pub fn bridge_dir() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join("ZSync").join("bridge"))
}

pub fn presence_path(dir: &Path, app: &str) -> PathBuf {
    dir.join(format!("{app}.json"))
}

pub(crate) fn endpoint_name(endpoint: &Endpoint) -> io::Result<Name<'_>> {
    match endpoint {
        Endpoint::Socket { path } => path.as_path().to_fs_name::<interprocess::local_socket::GenericFilePath>(),
        Endpoint::Pipe { name } => name.as_str().to_ns_name::<interprocess::local_socket::GenericNamespaced>(),
    }
}

#[cfg(unix)]
const SOCKET_PATH_MAX: usize = 100;

#[cfg(unix)]
pub(crate) fn new_endpoint(dir: &Path, app: &str, token: &str) -> Endpoint {
    let path = dir.join(format!("{app}.sock"));
    if path.as_os_str().len() < SOCKET_PATH_MAX {
        return Endpoint::Socket { path };
    }
    Endpoint::Socket {
        path: std::env::temp_dir().join(format!("zsync-{app}-{}.sock", &token[..12])),
    }
}

#[cfg(windows)]
pub(crate) fn new_endpoint(_dir: &Path, app: &str, token: &str) -> Endpoint {
    Endpoint::Pipe {
        name: format!("zsync-bridge-{app}-{}", &token[..16]),
    }
}

#[cfg(unix)]
pub(crate) fn private_dir(dir: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::create_dir_all(dir)?;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))
}

#[cfg(windows)]
pub(crate) fn private_dir(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)
}

#[cfg(unix)]
fn private_file(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))
}

#[cfg(windows)]
fn private_file(_path: &Path) -> io::Result<()> {
    Ok(())
}

pub fn write_presence(dir: &Path, presence: &Presence) -> io::Result<PathBuf> {
    private_dir(dir)?;
    let path = presence_path(dir, &presence.app);
    let tmp = dir.join(format!(".{}.{}.tmp", presence.app, presence.pid));
    fs::write(&tmp, serde_json::to_vec_pretty(presence).map_err(io::Error::other)?)?;
    private_file(&tmp)?;
    fs::rename(&tmp, &path)?;
    Ok(path)
}

pub fn read_presence(path: &Path) -> Option<Presence> {
    let bytes = fs::read(path).ok()?;
    if bytes.len() > 64 * 1024 {
        return None;
    }
    serde_json::from_slice(&bytes).ok()
}

pub fn is_alive(presence: &Presence) -> bool {
    endpoint_name(&presence.endpoint).and_then(Stream::connect).is_ok()
}

pub(crate) fn remove_endpoint(dir: &Path, endpoint: &Endpoint) {
    if let Endpoint::Socket { path } = endpoint {
        let is_sock = path.extension().and_then(|e| e.to_str()) == Some("sock");
        let ours = path.parent() == Some(dir)
            || (path.parent() == Some(std::env::temp_dir().as_path())
                && path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("zsync-")));
        if is_sock && ours {
            let _ = fs::remove_file(path);
        }
    }
}

pub fn peers(dir: &Path) -> Vec<Presence> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Some(presence) = read_presence(&path) else {
            continue;
        };
        if path.file_stem().and_then(|s| s.to_str()) != Some(presence.app.as_str()) {
            continue;
        }
        if is_alive(&presence) {
            out.push(presence);
        } else {
            let _ = fs::remove_file(&path);
            remove_endpoint(dir, &presence.endpoint);
        }
    }
    out.sort_by(|a, b| a.app.cmp(&b.app));
    out
}
