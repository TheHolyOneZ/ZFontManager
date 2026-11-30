use std::path::{Path, PathBuf};

use crate::protocol::Message;

pub const STUDIO_SCHEME: &str = "zfontstudio";
pub const MANAGER_SCHEME: &str = "zfontmanager";
pub const FONT_FILES: &[&str] = &["ttf", "otf", "ttc", "otc", "woff", "woff2", "designspace", "glyphs", "ufoz"];
pub const FONT_FOLDERS: &[&str] = &["ufo", "glyphspackage"];

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PathProblem {
    #[error("the path is not absolute")]
    NotAbsolute,
    #[error("nothing exists at the path")]
    Missing,
    #[error("the path is not a font or font source")]
    NotAFont,
}

fn percent_decode(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                let hex = s.get(i + 1..i + 3)?;
                out.push(u8::from_str_radix(hex, 16).ok()?);
                i += 3;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(out).ok()
}

fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~' | b'/') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn split_link<'a>(url: &'a str, scheme: &str) -> Option<(&'a str, Vec<(String, String)>)> {
    let rest = url.strip_prefix(scheme)?.strip_prefix("://")?;
    let (action, query) = rest.split_once('?').unwrap_or((rest, ""));
    let mut pairs = Vec::new();
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let (key, value) = pair.split_once('=')?;
        pairs.push((key.to_string(), percent_decode(value)?));
    }
    Some((action.trim_end_matches('/'), pairs))
}

fn first<'a>(pairs: &'a [(String, String)], key: &str) -> Option<&'a str> {
    pairs.iter().find(|(k, v)| k == key && !v.is_empty()).map(|(_, v)| v.as_str())
}

pub fn parse_deep_link(url: &str) -> Option<Message> {
    let (action, pairs) = split_link(url, STUDIO_SCHEME)?;
    if action != "open" {
        return None;
    }
    let paths: Vec<String> = pairs
        .into_iter()
        .filter(|(k, v)| k == "path" && !v.is_empty())
        .map(|(_, v)| v)
        .collect();
    (!paths.is_empty()).then_some(Message::OpenFont { paths })
}

pub fn parse_manager_link(url: &str) -> Option<Message> {
    let (action, pairs) = split_link(url, MANAGER_SCHEME)?;
    match action {
        "test" => Some(Message::TestInstall {
            path: first(&pairs, "path")?.to_string(),
            family: first(&pairs, "family")?.to_string(),
        }),
        "reveal" => Some(Message::RevealInLibrary {
            family: first(&pairs, "family")?.to_string(),
        }),
        _ => None,
    }
}

pub fn studio_link(paths: &[&str]) -> String {
    let query: Vec<String> = paths.iter().map(|p| format!("path={}", percent_encode(p))).collect();
    format!("{STUDIO_SCHEME}://open?{}", query.join("&"))
}

pub fn manager_test_link(path: &str, family: &str) -> String {
    format!(
        "{MANAGER_SCHEME}://test?path={}&family={}",
        percent_encode(path),
        percent_encode(family)
    )
}

pub fn manager_reveal_link(family: &str) -> String {
    format!("{MANAGER_SCHEME}://reveal?family={}", percent_encode(family))
}

fn extension(path: &Path) -> Option<String> {
    path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase)
}

pub fn check_path(path: &str) -> Result<PathBuf, PathProblem> {
    let raw = Path::new(path);
    if !raw.is_absolute() {
        return Err(PathProblem::NotAbsolute);
    }
    let real = raw.canonicalize().map_err(|_| PathProblem::Missing)?;
    let ext = extension(&real).ok_or(PathProblem::NotAFont)?;
    let fits = if real.is_dir() {
        FONT_FOLDERS.contains(&ext.as_str())
    } else {
        real.is_file() && FONT_FILES.contains(&ext.as_str())
    };
    if fits {
        Ok(real)
    } else {
        Err(PathProblem::NotAFont)
    }
}
