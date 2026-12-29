use crate::font_types::{FontFace, FontSource};
use crate::parser;
use serde::Serialize;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::Emitter;
use walkdir::WalkDir;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub done: usize,
    pub total: usize,
}

pub fn managed_font_dir() -> PathBuf {
    #[cfg(target_os = "linux")]
    {
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("fonts")
            .join("ZFontManager")
    }
    #[cfg(target_os = "macos")]
    {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Library/Fonts")
    }
    #[cfg(target_os = "windows")]
    {
        dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Microsoft\\Windows\\Fonts")
    }
}

pub fn effective_managed_dir(library_dir: Option<&str>) -> PathBuf {
    match library_dir.map(str::trim).filter(|s| !s.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => managed_font_dir(),
    }
}

fn font_dirs() -> Vec<(PathBuf, FontSource)> {
    let mut dirs_list: Vec<(PathBuf, FontSource)> = Vec::new();
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));

    #[cfg(target_os = "linux")]
    {
        dirs_list.push((PathBuf::from("/usr/share/fonts"), FontSource::System));
        dirs_list.push((PathBuf::from("/usr/local/share/fonts"), FontSource::System));
        dirs_list.push((home.join(".local/share/fonts"), FontSource::User));
        dirs_list.push((home.join(".fonts"), FontSource::User));
    }
    #[cfg(target_os = "macos")]
    {
        dirs_list.push((PathBuf::from("/System/Library/Fonts"), FontSource::System));
        dirs_list.push((PathBuf::from("/Library/Fonts"), FontSource::System));
        dirs_list.push((home.join("Library/Fonts"), FontSource::User));
    }
    #[cfg(target_os = "windows")]
    {
        dirs_list.push((PathBuf::from("C:\\Windows\\Fonts"), FontSource::System));
        if let Some(local) = dirs::data_local_dir() {
            dirs_list.push((local.join("Microsoft\\Windows\\Fonts"), FontSource::User));
        }
        let _ = home;
    }

    dirs_list
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn seen_by_system(path: &Path) -> bool {
    font_dirs().iter().any(|(dir, _)| path.starts_with(dir))
}

pub fn is_system_font(path: &Path) -> bool {
    let real = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    font_dirs().iter().filter(|(_, source)| *source == FontSource::System).any(|(dir, _)| {
        path.starts_with(dir) || real.starts_with(std::fs::canonicalize(dir).unwrap_or_else(|_| dir.clone()))
    })
}

fn classify(path: &std::path::Path, base_source: FontSource, managed: &Path) -> FontSource {
    if base_source == FontSource::User && path.starts_with(managed) {
        FontSource::Managed
    } else {
        base_source
    }
}

pub fn all_dirs(extra: &[String]) -> Vec<(PathBuf, FontSource)> {
    let mut dirs_list = font_dirs();
    for d in extra {
        dirs_list.push((PathBuf::from(d), FontSource::User));
    }
    dirs_list
}

static TURN: AtomicU64 = AtomicU64::new(0);

pub fn next_turn() -> u64 {
    TURN.fetch_add(1, Ordering::SeqCst) + 1
}

fn is_current(turn: u64) -> bool {
    TURN.load(Ordering::SeqCst) == turn
}

fn is_trash_name(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    matches!(name.as_str(), ".trash" | ".trashes" | "$recycle.bin" | "#recycle" | "@recycle")
        || name.starts_with(".trash-")
}

fn private_dirs() -> Vec<PathBuf> {
    let app = crate::store::app_data_dir();
    let mut dirs: Vec<PathBuf> = ["Trash", "Deactivated", "staging", "online"]
        .iter()
        .map(|name| app.join(name))
        .collect();
    if cfg!(target_os = "linux") {
        dirs.extend(dirs::data_dir().map(|data| data.join("Trash")));
    }
    dirs
}

fn font_files(root: &Path, private: &[PathBuf], keep_going: impl Fn() -> bool) -> Vec<walkdir::DirEntry> {
    WalkDir::new(root)
        .follow_links(true)
        .into_iter()
        .filter_entry(|e| {
            e.depth() == 0
                || !e.file_type().is_dir()
                || !(is_trash_name(&e.file_name().to_string_lossy()) || private.iter().any(|p| p == e.path()))
        })
        .take_while(|_| keep_going())
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file() && parser::is_font_file(e.path()))
        .collect()
}

pub fn scan_all(app: &tauri::AppHandle, extra: &[String], managed: &Path, turn: u64) -> Option<Vec<FontFace>> {
    let alias_dir = managed_font_dir();
    let watched: Vec<PathBuf> = extra.iter().filter_map(|d| std::fs::canonicalize(d).ok()).collect();
    let private = private_dirs();
    let files: Vec<(PathBuf, FontSource)> = all_dirs(extra)
        .into_iter()
        .flat_map(|(dir, source)| {
            let alias_dir = &alias_dir;
            let watched = &watched;
            font_files(&dir, &private, || is_current(turn))
                .into_iter()
                .filter(move |e| !(e.path_is_symlink() && is_watched_alias(e.path(), alias_dir, watched)))
                .map(move |e| (e.into_path(), source))
        })
        .collect();

    let total = files.len();
    let mut faces = Vec::with_capacity(total);
    for (done, (path, base_source)) in files.into_iter().enumerate() {
        if !is_current(turn) {
            return None;
        }
        let source = classify(&path, base_source, managed);
        faces.extend(parser::parse_font_file(&path, source));
        if done % 25 == 0 || done + 1 == total {
            let _ = app.emit("scan:progress", ScanProgress { done: done + 1, total });
        }
    }

    faces.sort_by(|a, b| a.id.cmp(&b.id));
    faces.dedup_by(|a, b| a.id == b.id);
    is_current(turn).then_some(faces)
}

pub fn merge_linked(mut faces: Vec<FontFace>, linked: &HashSet<String>) -> Vec<FontFace> {
    let mut linked_faces = Vec::new();
    let mut targets = HashSet::new();
    for path in linked {
        let p = Path::new(path);
        if !p.is_file() {
            continue;
        }
        if let Ok(real) = std::fs::canonicalize(p) {
            targets.insert(real);
        }
        linked_faces.extend(parser::parse_font_file(p, FontSource::Managed));
    }
    if linked_faces.is_empty() {
        return faces;
    }
    let ids: HashSet<&str> = linked_faces.iter().map(|f| f.id.as_str()).collect();
    faces.retain(|f| !ids.contains(f.id.as_str()) && !is_alias_of(Path::new(&f.path), &targets));
    faces.extend(linked_faces);
    faces
}

fn is_watched_alias(path: &Path, alias_dir: &Path, watched: &[PathBuf]) -> bool {
    cfg!(unix)
        && path.parent() == Some(alias_dir)
        && std::fs::canonicalize(path).is_ok_and(|real| watched.iter().any(|w| real.starts_with(w)))
}

fn is_alias_of(path: &Path, targets: &HashSet<PathBuf>) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink())
        && std::fs::canonicalize(path).is_ok_and(|real| targets.contains(&real))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn managed_symlink_is_alias_of_linked_original() {
        let tmp = std::env::temp_dir().join(format!("zfm-alias-{}", std::process::id()));
        let library = tmp.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let original = tmp.join("Original.otf");
        let other = tmp.join("Other.otf");
        std::fs::write(&original, b"font").unwrap();
        std::fs::write(&other, b"font").unwrap();
        let alias = library.join("Original.otf");
        let copy = library.join("Copy.otf");
        std::os::unix::fs::symlink(&original, &alias).unwrap();
        std::fs::write(&copy, b"font").unwrap();
        let unrelated = library.join("Other.otf");
        std::os::unix::fs::symlink(&other, &unrelated).unwrap();

        let targets: HashSet<PathBuf> = [std::fs::canonicalize(&original).unwrap()].into();
        assert!(is_alias_of(&alias, &targets));
        assert!(!is_alias_of(&original, &targets));
        assert!(!is_alias_of(&copy, &targets));
        assert!(!is_alias_of(&unrelated, &targets));

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn trash_folders_are_left_out_of_a_scan() {
        let tmp = std::env::temp_dir().join(format!("zfm-scan-trash-{}", std::process::id()));
        let private = tmp.join("data/Trash");
        for dir in ["sub", ".Trash-1000/files", "$RECYCLE.BIN/S-1", "#recycle", "data/Trash"] {
            std::fs::create_dir_all(tmp.join(dir)).unwrap();
            std::fs::write(tmp.join(dir).join("A.ttf"), b"font").unwrap();
        }
        std::os::unix::fs::symlink(&tmp, tmp.join("sub/loop")).unwrap();
        let found = |root: &Path| -> Vec<PathBuf> {
            font_files(root, std::slice::from_ref(&private), || true).into_iter().map(|e| e.into_path()).collect()
        };
        assert_eq!(found(&tmp), [tmp.join("sub/A.ttf")]);
        assert_eq!(found(&tmp.join("#recycle")), [tmp.join("#recycle/A.ttf")]);
        assert!(font_files(&tmp, &[], || false).is_empty());
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn a_new_scan_replaces_the_running_one() {
        let first = next_turn();
        assert!(is_current(first));
        let second = next_turn();
        assert!(!is_current(first));
        assert!(is_current(second));
    }

    #[test]
    fn links_to_watched_fonts_are_not_listed_twice() {
        let tmp = std::env::temp_dir().join(format!("zfm-watched-alias-{}", std::process::id()));
        let fonts = tmp.join("fonts");
        let watched = tmp.join("watched");
        std::fs::create_dir_all(&fonts).unwrap();
        std::fs::create_dir_all(&watched).unwrap();
        let font = watched.join("A.ttf");
        let other = tmp.join("B.ttf");
        std::fs::write(&font, b"font").unwrap();
        std::fs::write(&other, b"font").unwrap();
        std::os::unix::fs::symlink(&font, fonts.join("A.ttf")).unwrap();
        std::os::unix::fs::symlink(&other, fonts.join("B.ttf")).unwrap();
        std::fs::create_dir_all(fonts.join("sub")).unwrap();
        std::os::unix::fs::symlink(&font, fonts.join("sub/A.ttf")).unwrap();
        let roots = [std::fs::canonicalize(&watched).unwrap()];

        assert!(is_watched_alias(&fonts.join("A.ttf"), &fonts, &roots));
        assert!(!is_watched_alias(&fonts.join("B.ttf"), &fonts, &roots));
        assert!(!is_watched_alias(&fonts.join("sub/A.ttf"), &fonts, &roots));
        assert!(!is_watched_alias(&font, &fonts, &roots));

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
