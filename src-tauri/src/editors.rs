#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const FONTFORGE_ID: &str = "fontforge";
const FONTFORGE_NAME: &str = "FontForge";
const FONTFORGE_FLATPAK: &str = "org.fontforge.FontForge";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Editor {
    pub id: String,
    pub name: String,
    pub program: String,
    #[serde(default)]
    pub args: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Launch {
    pub program: String,
    pub args: Vec<String>,
}

fn fontforge(program: String, args: &str) -> Editor {
    Editor {
        id: FONTFORGE_ID.into(),
        name: FONTFORGE_NAME.into(),
        program,
        args: args.into(),
    }
}

pub fn split_args(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut started = false;
    for c in input.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => current.push(c),
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                started = true;
            }
            None if c.is_whitespace() => {
                if started {
                    out.push(std::mem::take(&mut current));
                    started = false;
                }
            }
            None => {
                current.push(c);
                started = true;
            }
        }
    }
    if started {
        out.push(current);
    }
    out
}

pub fn expand(args: &str, file: &str) -> Vec<String> {
    let mut tokens = split_args(args);
    if tokens.iter().any(|t| t.contains("{file}")) {
        return tokens
            .into_iter()
            .map(|t| t.replace("{file}", file))
            .collect();
    }
    tokens.push(file.to_string());
    tokens
}

fn is_flatpak(program: &str) -> bool {
    Path::new(program).file_name().and_then(|n| n.to_str()) == Some("flatpak")
        || program.contains("/flatpak/exports/bin/")
}

pub fn sandbox_path(path: &str) -> String {
    for (host, inside) in [
        ("/usr/local/share/fonts/", "/run/host/local-fonts/"),
        ("/usr/share/fonts/", "/run/host/fonts/"),
    ] {
        if let Some(rest) = path.strip_prefix(host) {
            return format!("{inside}{rest}");
        }
    }
    path.to_string()
}

pub fn is_bundle(program: &str) -> bool {
    program
        .trim_end_matches('/')
        .to_ascii_lowercase()
        .ends_with(".app")
}

pub fn launch_for(editor: &Editor, file: &str, mac_bundle: bool) -> Launch {
    let file = if is_flatpak(&editor.program) {
        sandbox_path(file)
    } else {
        file.to_string()
    };
    if !mac_bundle {
        return Launch {
            program: editor.program.clone(),
            args: expand(&editor.args, &file),
        };
    }
    let tokens = split_args(&editor.args);
    let mut args = vec!["-a".to_string(), editor.program.clone()];
    if tokens.iter().any(|t| t.contains("{file}")) {
        args.push("--args".into());
        args.extend(tokens.into_iter().map(|t| t.replace("{file}", &file)));
    } else {
        args.push(file);
        if !tokens.is_empty() {
            args.push("--args".into());
            args.extend(tokens);
        }
    }
    Launch {
        program: "open".into(),
        args,
    }
}

pub fn appimage_env(
    vars: impl IntoIterator<Item = (String, String)>,
    appdir: &str,
) -> Vec<(String, Option<String>)> {
    let appdir = appdir.trim_end_matches('/');
    if appdir.is_empty() {
        return Vec::new();
    }
    vars.into_iter()
        .filter(|(_, value)| value.contains(appdir))
        .map(|(key, value)| {
            let kept: Vec<&str> = value
                .split(':')
                .filter(|part| !part.is_empty() && !part.contains(appdir))
                .collect();
            let next = (!kept.is_empty()).then(|| kept.join(":"));
            (key, next)
        })
        .collect()
}

pub fn display_name(program: &Path) -> String {
    let stem = program
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    if stem.to_ascii_lowercase().contains("fontforge") {
        return FONTFORGE_NAME.into();
    }
    let mut chars = stem.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => program.to_string_lossy().into_owned(),
    }
}

pub fn next_id(editors: &[Editor]) -> String {
    (1..)
        .map(|n| format!("editor-{n}"))
        .find(|id| !editors.iter().any(|e| &e.id == id))
        .unwrap_or_default()
}

pub fn knows(editors: &[Editor], candidate: &Editor) -> bool {
    editors
        .iter()
        .any(|e| e.id == candidate.id || e.program == candidate.program)
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

pub fn check_program(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    if is_bundle(&path.to_string_lossy()) && path.is_dir() {
        return Ok(());
    }
    #[cfg(unix)]
    let ok = is_executable(path);
    #[cfg(windows)]
    let ok = path.is_file()
        && path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| ["exe", "bat", "cmd", "com"].contains(&e.to_ascii_lowercase().as_str()))
            .unwrap_or(false);
    if ok {
        Ok(())
    } else {
        Err(format!("{} is not a program", path.display()))
    }
}

#[cfg(unix)]
fn find_in_path(path: &std::ffi::OsStr, name: &str) -> Option<PathBuf> {
    std::env::split_paths(path)
        .map(|dir| dir.join(name))
        .find(|candidate| is_executable(candidate))
}

#[cfg(unix)]
fn detect_unix(path: &std::ffi::OsStr, flatpak_roots: &[PathBuf]) -> Option<Editor> {
    if let Some(bin) = find_in_path(path, "fontforge") {
        return Some(fontforge(bin.to_string_lossy().into_owned(), ""));
    }
    let installed = flatpak_roots.iter().any(|root| {
        root.join("app")
            .join(FONTFORGE_FLATPAK)
            .join("current")
            .exists()
    });
    if !installed {
        return None;
    }
    let flatpak = find_in_path(path, "flatpak")?;
    Some(fontforge(
        flatpak.to_string_lossy().into_owned(),
        &format!("run {FONTFORGE_FLATPAK}"),
    ))
}

#[cfg(target_os = "linux")]
pub fn detect_fontforge() -> Option<Editor> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut roots = Vec::new();
    if let Some(data) = dirs::data_dir() {
        roots.push(data.join("flatpak"));
    }
    roots.push(PathBuf::from("/var/lib/flatpak"));
    detect_unix(&path, &roots)
}

#[cfg(target_os = "macos")]
pub fn detect_fontforge() -> Option<Editor> {
    let mut candidates = vec![PathBuf::from("/Applications/FontForge.app")];
    if let Some(home) = dirs::home_dir() {
        candidates.push(home.join("Applications").join("FontForge.app"));
    }
    if let Some(app) = candidates.into_iter().find(|p| p.is_dir()) {
        return Some(fontforge(app.to_string_lossy().into_owned(), ""));
    }
    let out = Command::new("mdfind")
        .arg("kMDItemCFBundleIdentifier == 'net.sourceforge.fontforge'")
        .output()
        .ok()?;
    let found = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::trim)
        .find(|line| is_bundle(line))?
        .to_string();
    Some(fontforge(found, ""))
}

#[cfg(target_os = "windows")]
fn install_location() -> Vec<PathBuf> {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegGetValueW, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RRF_SUBKEY_WOW6432KEY,
        RRF_SUBKEY_WOW6464KEY,
    };
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
    let key = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{56748B9C-19AE-4689-B8C5-5A45AE0A993A}_is1");
    let value = wide("InstallLocation");
    let views = [
        (HKEY_LOCAL_MACHINE, RRF_SUBKEY_WOW6464KEY),
        (HKEY_LOCAL_MACHINE, RRF_SUBKEY_WOW6432KEY),
        (HKEY_CURRENT_USER, 0),
    ];
    let mut out = Vec::new();
    for (root, view) in views {
        let mut buf = vec![0u16; 1024];
        let mut size = (buf.len() * 2) as u32;
        let status = unsafe {
            RegGetValueW(
                root,
                key.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_SZ | view,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut size,
            )
        };
        if status != ERROR_SUCCESS {
            continue;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let dir = String::from_utf16_lossy(&buf[..len]);
        if !dir.trim().is_empty() {
            out.push(PathBuf::from(dir.trim()));
        }
    }
    out
}

#[cfg(target_os = "windows")]
pub fn detect_fontforge() -> Option<Editor> {
    let mut dirs = install_location();
    for var in ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"] {
        if let Some(base) = std::env::var_os(var) {
            dirs.push(PathBuf::from(base).join("FontForgeBuilds"));
        }
    }
    dirs.into_iter()
        .map(|dir| dir.join("run_fontforge.exe"))
        .find(|exe| exe.is_file())
        .map(|exe| fontforge(exe.to_string_lossy().into_owned(), ""))
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
pub fn detect_fontforge() -> Option<Editor> {
    None
}

pub fn open(editor: &Editor, file: &str) -> Result<(), String> {
    let mac_bundle = cfg!(target_os = "macos") && is_bundle(&editor.program);
    let program = Path::new(&editor.program);
    if program.is_absolute() && !program.exists() {
        return Err(format!("{} was not found", editor.program));
    }
    let launch = launch_for(editor, file, mac_bundle);
    let mut cmd = Command::new(&launch.program);
    cmd.args(&launch.args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(target_os = "linux")]
    if let Ok(appdir) = std::env::var("APPDIR") {
        for (key, value) in appimage_env(std::env::vars(), &appdir) {
            match value {
                Some(value) => cmd.env(key, value),
                None => cmd.env_remove(key),
            };
        }
    }
    let mut child = cmd.spawn().map_err(|e| e.to_string())?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editor(program: &str, args: &str) -> Editor {
        Editor {
            id: "x".into(),
            name: "X".into(),
            program: program.into(),
            args: args.into(),
        }
    }

    #[test]
    fn arguments_split_on_spaces_and_keep_quoted_parts_together() {
        assert_eq!(split_args(""), Vec::<String>::new());
        assert_eq!(split_args("  -a   -b "), vec!["-a", "-b"]);
        assert_eq!(
            split_args(r#"--title "My Font" '{file}'"#),
            vec!["--title", "My Font", "{file}"]
        );
        assert_eq!(split_args(r#"-x """#), vec!["-x", ""]);
        assert_eq!(split_args(r"C:\Tools\x.cfg"), vec![r"C:\Tools\x.cfg"]);
    }

    #[test]
    fn the_file_goes_at_the_end_unless_a_placeholder_says_where() {
        assert_eq!(expand("", "/f/a b.ttf"), vec!["/f/a b.ttf"]);
        assert_eq!(
            expand("-nosplash", "/f/a.ttf"),
            vec!["-nosplash", "/f/a.ttf"]
        );
        assert_eq!(
            expand("--open={file} -quiet", "/f/a.ttf"),
            vec!["--open=/f/a.ttf", "-quiet"]
        );
        assert_eq!(
            expand(r#""{file}" --x"#, "/f/a b.ttf"),
            vec!["/f/a b.ttf", "--x"]
        );
    }

    #[test]
    fn flatpak_editors_get_system_fonts_at_their_sandbox_path() {
        let ff = editor("/usr/bin/flatpak", "run org.fontforge.FontForge");
        assert_eq!(
            launch_for(&ff, "/usr/share/fonts/noto/NotoSans-Regular.ttf", false),
            Launch {
                program: "/usr/bin/flatpak".into(),
                args: vec![
                    "run".into(),
                    "org.fontforge.FontForge".into(),
                    "/run/host/fonts/noto/NotoSans-Regular.ttf".into()
                ],
            }
        );
        let wrapper = editor("/var/lib/flatpak/exports/bin/org.fontforge.FontForge", "");
        assert_eq!(
            launch_for(&wrapper, "/usr/local/share/fonts/a.otf", false).args,
            vec!["/run/host/local-fonts/a.otf"]
        );
        assert_eq!(
            launch_for(&ff, "/home/me/Fonts/a.otf", false)
                .args
                .last()
                .unwrap(),
            "/home/me/Fonts/a.otf"
        );
        let native = editor("/usr/bin/fontforge", "");
        assert_eq!(
            launch_for(&native, "/usr/share/fonts/a.ttf", false).args,
            vec!["/usr/share/fonts/a.ttf"]
        );
    }

    #[test]
    fn mac_app_bundles_open_through_launch_services() {
        let ff = editor("/Applications/FontForge.app", "");
        assert_eq!(
            launch_for(&ff, "/Users/me/a.ttf", true),
            Launch {
                program: "open".into(),
                args: vec![
                    "-a".into(),
                    "/Applications/FontForge.app".into(),
                    "/Users/me/a.ttf".into()
                ],
            }
        );
        let extra = editor("/Applications/X.app", "-v");
        assert_eq!(
            launch_for(&extra, "/a.ttf", true).args,
            vec!["-a", "/Applications/X.app", "/a.ttf", "--args", "-v"]
        );
        let placed = editor("/Applications/X.app", "--font {file}");
        assert_eq!(
            launch_for(&placed, "/a.ttf", true).args,
            vec!["-a", "/Applications/X.app", "--args", "--font", "/a.ttf"]
        );
        assert!(is_bundle("/Applications/FontForge.app/"));
        assert!(!is_bundle("/usr/bin/fontforge"));
    }

    #[test]
    fn appimage_paths_are_kept_away_from_the_editor() {
        let appdir = "/tmp/.mount_ZFontMabc";
        let vars = vec![
            ("GTK_PATH".to_string(), format!("{appdir}//usr/lib/gtk-3.0")),
            (
                "XDG_DATA_DIRS".to_string(),
                format!("{appdir}/usr/share:/usr/share:/usr/local/share"),
            ),
            (
                "PATH".to_string(),
                format!("{appdir}/usr/bin:/usr/bin:/bin"),
            ),
            ("APPDIR".to_string(), appdir.to_string()),
            ("HOME".to_string(), "/home/me".to_string()),
        ];
        let mut changes = appimage_env(vars, appdir);
        changes.sort();
        assert_eq!(
            changes,
            vec![
                ("APPDIR".to_string(), None),
                ("GTK_PATH".to_string(), None),
                ("PATH".to_string(), Some("/usr/bin:/bin".to_string())),
                (
                    "XDG_DATA_DIRS".to_string(),
                    Some("/usr/share:/usr/local/share".to_string())
                ),
            ]
        );
        assert!(appimage_env(vec![("A".into(), "b".into())], "").is_empty());
    }

    #[test]
    fn picked_programs_get_a_readable_name_and_a_free_id() {
        assert_eq!(display_name(Path::new("/usr/bin/fontforge")), "FontForge");
        assert_eq!(
            display_name(Path::new("C:/FontForgeBuilds/run_fontforge.exe")),
            "FontForge"
        );
        assert_eq!(
            display_name(Path::new("/Applications/Glyphs 3.app")),
            "Glyphs 3"
        );
        assert_eq!(display_name(Path::new("/usr/bin/birdfont")), "Birdfont");
        let list = vec![
            editor("/a", ""),
            Editor {
                id: "editor-1".into(),
                ..editor("/b", "")
            },
        ];
        assert_eq!(next_id(&list), "editor-2");
        assert!(knows(&list, &editor("/b", "")));
        assert!(!knows(
            &list,
            &Editor {
                id: "y".into(),
                ..editor("/c", "")
            }
        ));
    }

    #[cfg(unix)]
    #[test]
    fn fontforge_is_found_on_path_or_as_a_flatpak() {
        use std::os::unix::fs::PermissionsExt;
        let root = std::env::temp_dir().join(format!("zfm-editors-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let bin = root.join("bin");
        let flatpak_root = root.join("flatpak");
        std::fs::create_dir_all(&bin).unwrap();
        let make_exe = |name: &str| {
            let p = bin.join(name);
            std::fs::write(&p, "#!/bin/sh\n").unwrap();
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
            p
        };
        let path = std::ffi::OsString::from(bin.as_os_str());
        let roots = vec![flatpak_root.clone()];

        assert_eq!(detect_unix(&path, &roots), None);

        let flatpak = make_exe("flatpak");
        assert_eq!(detect_unix(&path, &roots), None);
        std::fs::create_dir_all(flatpak_root.join("app/org.fontforge.FontForge/current")).unwrap();
        let found = detect_unix(&path, &roots).unwrap();
        assert_eq!(found.program, flatpak.to_string_lossy());
        assert_eq!(found.args, "run org.fontforge.FontForge");

        let plain = bin.join("fontforge");
        std::fs::write(&plain, "").unwrap();
        assert_eq!(
            detect_unix(&path, &roots).unwrap().program,
            flatpak.to_string_lossy()
        );

        let native = make_exe("fontforge");
        let found = detect_unix(&path, &roots).unwrap();
        assert_eq!(found.program, native.to_string_lossy());
        assert_eq!(found.args, "");
        assert_eq!(found.id, FONTFORGE_ID);
        assert!(check_program(&native).is_ok());
        assert!(check_program(&root).is_err());

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn old_state_files_without_args_still_load() {
        let e: Editor = serde_json::from_str(r#"{"id":"a","name":"A","program":"/a"}"#).unwrap();
        assert_eq!(e.args, "");
    }
}
