use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use zsync_font_bridge::{
    bridge_dir, check_path, peers, send, studio_link, Message, Presence, Refusal, Server,
    MANAGER_APP, MANAGER_CAPABILITIES, STUDIO_APP,
};

pub struct StudioBridge(pub Mutex<Option<Server>>);

const TEST_PREFIX: &str = "ZFS-Test-";
const TEST_TYPES: &[&str] = &["ttf", "otf", "ttc", "otc"];
const WATCH_SECS: u64 = 3;

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Tests {
    families: BTreeMap<String, Vec<String>>,
}

static TESTS: Mutex<()> = Mutex::new(());
static WATCHING: AtomicBool = AtomicBool::new(false);

fn manifest_path() -> PathBuf {
    crate::store::app_data_dir().join("studio-tests.json")
}

fn load(path: &Path) -> Tests {
    fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn save(path: &Path, tests: &Tests) {
    if tests.families.is_empty() {
        let _ = fs::remove_file(path);
        return;
    }
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let tmp = path.with_extension("json.tmp");
    if let Ok(bytes) = serde_json::to_vec_pretty(tests) {
        if fs::write(&tmp, bytes).is_ok() {
            let _ = fs::rename(&tmp, path);
        }
    }
}

fn sanitize(text: &str) -> String {
    let clean: String = text
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(40)
        .collect();
    if clean.is_empty() {
        "Font".into()
    } else {
        clean
    }
}

fn is_test_type(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| TEST_TYPES.contains(&e.to_ascii_lowercase().as_str()))
}

fn copy_target(dir: &Path, family: &str, source: &Path) -> PathBuf {
    let name = source
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "font.ttf".into());
    let base = format!("{TEST_PREFIX}{}-{name}", sanitize(family));
    let mut dest = dir.join(&base);
    let mut n = 2;
    while dest.exists() {
        dest = dir.join(format!("{n}-{base}"));
        n += 1;
    }
    dest
}

#[cfg(target_os = "linux")]
fn refresh_cache() {
    if cfg!(test) {
        return;
    }
    if let Ok(mut child) = std::process::Command::new("fc-cache").spawn() {
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
}

#[cfg(target_os = "linux")]
fn register(_path: &Path) -> Result<(), String> {
    refresh_cache();
    Ok(())
}

#[cfg(target_os = "linux")]
fn unregister(_path: &Path) {}

#[cfg(target_os = "macos")]
fn register(_path: &Path) -> Result<(), String> {
    Ok(())
}

#[cfg(target_os = "macos")]
fn unregister(_path: &Path) {}

#[cfg(target_os = "windows")]
fn register(path: &Path) -> Result<(), String> {
    use crate::registry;
    if cfg!(test) {
        return Ok(());
    }
    let p = path.to_string_lossy();
    if registry::add_font_resource(&p) == 0 {
        return Err(format!("Windows couldn't load this font file: {p}"));
    }
    let name = registry::unique_user_name(&registry::value_name_for(&p), &p);
    if let Err(e) = registry::set_user_entry(&name, &p) {
        registry::remove_font_resource(&p);
        return Err(e);
    }
    registry::broadcast_font_change();
    Ok(())
}

#[cfg(target_os = "windows")]
fn unregister(path: &Path) {
    use crate::registry;
    if cfg!(test) {
        return;
    }
    let p = path.to_string_lossy();
    for name in registry::user_entries_for(&p) {
        let _ = registry::delete_user_entry(&name);
    }
    registry::remove_font_resource(&p);
    registry::broadcast_font_change();
}

fn install_into(
    dir: &Path,
    manifest: &Path,
    family: &str,
    source: &Path,
) -> Result<PathBuf, String> {
    let _guard = TESTS.lock().map_err(|e| e.to_string())?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let dest = copy_target(dir, family, source);
    fs::copy(source, &dest).map_err(|e| e.to_string())?;
    if let Err(e) = register(&dest) {
        let _ = fs::remove_file(&dest);
        return Err(e);
    }
    let mut tests = load(manifest);
    tests
        .families
        .entry(family.to_string())
        .or_default()
        .push(dest.to_string_lossy().into_owned());
    save(manifest, &tests);
    Ok(dest)
}

fn remove_files(paths: &[String]) -> Vec<String> {
    let mut kept = Vec::new();
    for path in paths {
        let file = Path::new(path);
        if !file
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.contains(TEST_PREFIX))
        {
            continue;
        }
        unregister(file);
        if file.exists() && fs::remove_file(file).is_err() {
            kept.push(path.clone());
        }
    }
    #[cfg(target_os = "linux")]
    refresh_cache();
    kept
}

fn end_in(manifest: &Path, family: Option<&str>) -> usize {
    let Ok(_guard) = TESTS.lock() else { return 0 };
    let mut tests = load(manifest);
    let names: Vec<String> = match family {
        Some(f) => tests
            .families
            .keys()
            .filter(|k| k.as_str() == f)
            .cloned()
            .collect(),
        None => tests.families.keys().cloned().collect(),
    };
    let mut removed = 0;
    for name in names {
        let paths = tests.families.remove(&name).unwrap_or_default();
        let kept = remove_files(&paths);
        removed += paths.len() - kept.len();
        if !kept.is_empty() {
            tests.families.insert(name, kept);
        }
    }
    save(manifest, &tests);
    removed
}

fn has_tests(manifest: &Path) -> bool {
    TESTS
        .lock()
        .map(|_g| !load(manifest).families.is_empty())
        .unwrap_or(false)
}

pub fn cleanup_leftovers() {
    end_in(&manifest_path(), None);
}

fn find(app: &str) -> Option<Presence> {
    peers(&bridge_dir()?).into_iter().find(|p| p.app == app)
}

fn watch_studio(app: AppHandle) {
    if WATCHING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(WATCH_SECS));
            let manifest = manifest_path();
            if !has_tests(&manifest) {
                break;
            }
            if find(STUDIO_APP).is_none() {
                end_in(&manifest, None);
                let _ = app.emit("fonts:changed", ());
                break;
            }
        }
        WATCHING.store(false, Ordering::SeqCst);
    });
}

fn focus(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn answer(app: &AppHandle, message: Message) -> Message {
    match message {
        Message::Hello { .. } => Message::Capabilities {
            app: MANAGER_APP.into(),
            version: app.package_info().version.to_string(),
            capabilities: MANAGER_CAPABILITIES.iter().map(|c| c.to_string()).collect(),
        },
        Message::TestInstall { path, family } => {
            let Ok(real) = check_path(&path) else {
                return Message::Refused {
                    reason: Refusal::BadPath,
                };
            };
            if !is_test_type(&real) || family.trim().is_empty() {
                return Message::Refused {
                    reason: Refusal::BadPath,
                };
            }
            match install_into(
                &crate::scanner::managed_font_dir(),
                &manifest_path(),
                family.trim(),
                &real,
            ) {
                Ok(dest) => {
                    crate::diag::log(&format!("studio test: installed {}", dest.display()));
                    let _ = app.emit("fonts:changed", ());
                    watch_studio(app.clone());
                    Message::Ack
                }
                Err(e) => {
                    crate::diag::log(&format!("studio test: install failed: {e}"));
                    Message::Refused {
                        reason: Refusal::Busy,
                    }
                }
            }
        }
        Message::EndTest { family } => {
            end_in(&manifest_path(), Some(family.trim()));
            let _ = app.emit("fonts:changed", ());
            Message::Ack
        }
        Message::RevealInLibrary { family } => {
            focus(app);
            let _ = app.emit("studio:reveal", family);
            Message::Ack
        }
        Message::FontChanged { path } => match check_path(&path) {
            Ok(_) => {
                let _ = app.emit("fonts:changed", ());
                Message::Ack
            }
            Err(_) => Message::Refused {
                reason: Refusal::BadPath,
            },
        },
        _ => Message::Refused {
            reason: Refusal::Unsupported,
        },
    }
}

pub fn start(app: &AppHandle) {
    let handle = app.clone();
    match Server::start(
        MANAGER_APP,
        &app.package_info().version.to_string(),
        move |m: Message| answer(&handle, m),
    ) {
        Ok(server) => {
            if let Ok(mut slot) = app.state::<StudioBridge>().0.lock() {
                *slot = Some(server);
            }
        }
        Err(e) => crate::diag::log(&format!("studio bridge: {e}")),
    }
}

pub fn shutdown(app: &AppHandle) {
    end_in(&manifest_path(), None);
    if let Ok(mut slot) = app.state::<StudioBridge>().0.lock() {
        *slot = None;
    }
}

#[cfg(target_os = "linux")]
fn studio_installed() -> bool {
    std::process::Command::new("xdg-mime")
        .args(["query", "default", "x-scheme-handler/zfontstudio"])
        .output()
        .map(|o| o.status.success() && !String::from_utf8_lossy(&o.stdout).trim().is_empty())
        .unwrap_or(false)
}

#[cfg(target_os = "macos")]
fn studio_installed() -> bool {
    let found = std::process::Command::new("mdfind")
        .arg("kMDItemCFBundleIdentifier == 'com.theholyonez.zfontstudio'")
        .output()
        .map(|o| o.status.success() && !String::from_utf8_lossy(&o.stdout).trim().is_empty())
        .unwrap_or(false);
    found || Path::new("/Applications/ZFontStudio.app").exists()
}

#[cfg(target_os = "windows")]
fn studio_installed() -> bool {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ,
    };
    let name: Vec<u16> = "Software\\Classes\\zfontstudio"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE]
        .into_iter()
        .any(|root| {
            let mut key: HKEY = std::ptr::null_mut();
            let ok = unsafe { RegOpenKeyExW(root, name.as_ptr(), 0, KEY_READ, &mut key) }
                == ERROR_SUCCESS;
            if ok {
                unsafe { RegCloseKey(key) };
            }
            ok
        })
}

pub async fn available() -> bool {
    tauri::async_runtime::spawn_blocking(|| find(STUDIO_APP).is_some() || studio_installed())
        .await
        .unwrap_or(false)
}

fn open_link(url: &str) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    let spawned = std::process::Command::new("xdg-open").arg(url).spawn();
    #[cfg(target_os = "macos")]
    let spawned = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let spawned = {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
    };
    spawned.map(|_| ()).map_err(|e| e.to_string())
}

pub async fn open(paths: Vec<String>) -> Result<(), String> {
    let good: Vec<String> = paths
        .iter()
        .filter_map(|p| check_path(p).ok())
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    if good.is_empty() {
        return Err("ZFontStudio can't open this file".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(peer) = find(STUDIO_APP) {
            if let Ok(Message::Ack) = send(
                &peer,
                Message::OpenFont {
                    paths: good.clone(),
                },
            ) {
                return Ok(());
            }
        }
        let refs: Vec<&str> = good.iter().map(String::as_str).collect();
        open_link(&studio_link(&refs))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("zfm-studio-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_test_font_is_copied_recorded_and_removed_again() {
        let root = scratch("cycle");
        let fonts = root.join("fonts");
        let manifest = root.join("studio-tests.json");
        let source = root.join("My Sans-Regular.ttf");
        fs::write(&source, b"font").unwrap();
        let first = install_into(&fonts, &manifest, "My Sans", &source).unwrap();
        let second = install_into(&fonts, &manifest, "My Sans", &source).unwrap();
        assert_ne!(first, second);
        assert!(first
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("ZFS-Test-My_Sans-"));
        assert_eq!(load(&manifest).families["My Sans"].len(), 2);
        assert_eq!(end_in(&manifest, Some("Other")), 0);
        assert_eq!(end_in(&manifest, Some("My Sans")), 2);
        assert!(!first.exists() && !second.exists());
        assert!(!manifest.exists());
        assert!(source.exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn cleanup_never_touches_files_it_did_not_create() {
        let root = scratch("foreign");
        let manifest = root.join("studio-tests.json");
        let foreign = root.join("Keep.ttf");
        fs::write(&foreign, b"font").unwrap();
        let mut tests = Tests::default();
        tests
            .families
            .insert("X".into(), vec![foreign.to_string_lossy().into_owned()]);
        save(&manifest, &tests);
        end_in(&manifest, None);
        assert!(foreign.exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn only_installable_font_files_are_tested() {
        assert!(is_test_type(Path::new("/a/B.TTF")));
        assert!(is_test_type(Path::new("/a/B.otf")));
        assert!(!is_test_type(Path::new("/a/B.woff2")));
        assert!(!is_test_type(Path::new("/a/B.ufo")));
        assert_eq!(sanitize("Grotesk & Co/Bold"), "Grotesk___Co_Bold");
        assert_eq!(sanitize(""), "Font");
    }
}
