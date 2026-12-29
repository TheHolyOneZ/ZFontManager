mod activation;
mod adobe;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod aliases;
mod affinity;
mod covers;
mod diag;
mod duplicates;
mod editors;
mod export;
mod font_types;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod fontconf;
mod installer;
mod net;
mod online;
mod parser;
mod registry;
mod repair;
mod scanner;
mod sound;
mod store;
#[cfg(feature = "studio-bridge")]
mod studio_bridge;
mod variable_cover;
mod watcher;

use font_types::{FontFace, FontSource, TrashEntry};
use std::collections::HashMap;
use store::Store;
use tauri::{Manager, State};

#[tauri::command]
async fn scan_fonts(app: tauri::AppHandle) -> Result<Vec<FontFace>, String> {
    let (extra, library_dir, linked) = {
        let store: State<Store> = app.state();
        let state = store.0.lock().map_err(|e| e.to_string())?;
        (
            state.scan_dirs(),
            state.active_library_dir().map(|s| s.to_owned()),
            state.linked.clone(),
        )
    };
    let managed = scanner::effective_managed_dir(library_dir.as_deref());
    let turn = scanner::next_turn();
    let faces = tauri::async_runtime::spawn_blocking({
        let app = app.clone();
        move || {
            scanner::scan_all(&app, &extra, &managed, turn)
                .map(|faces| scanner::merge_linked(faces, &linked))
        }
    })
    .await
    .map_err(|e| e.to_string())?
    .ok_or("a newer scan took over")?;

    diag::index_library(&faces);
    let probe = activation::probe();
    let store: State<Store> = app.state();
    let mut state = store.0.lock().map_err(|e| e.to_string())?;
    let before = state.linked.len();
    state.linked.retain(|p| std::path::Path::new(p).is_file());
    if state.linked.len() != before {
        let _ = store::save(&state);
    }
    let mut faces: Vec<FontFace> = faces
        .into_iter()
        .map(|mut f| {
            f.active = activation::is_active(&probe, &state, &f);
            f
        })
        .collect();

    for (orig, parked) in &state.parked {
        for mut f in parser::parse_font_file(std::path::Path::new(parked), FontSource::User) {
            f.id = format!("{}#{}", orig, f.face_index);
            f.path = orig.clone();
            f.preview_path = Some(parked.clone());
            f.installable = true;
            f.deactivatable = true;
            f.active = false;
            faces.push(f);
        }
    }
    Ok(faces)
}

#[tauri::command]
fn set_font_active(store: State<Store>, path: String, active: bool) -> Result<(), String> {
    let mut state = store.0.lock().map_err(|e| e.to_string())?;
    activation::sync(&mut state, &path, active)?;
    store::save(&state)
}

#[tauri::command]
fn set_fonts_active(store: State<Store>, paths: Vec<String>, active: bool) -> Result<(), String> {
    let mut state = store.0.lock().map_err(|e| e.to_string())?;

    let batch = activation::sync_many(&mut state, &paths, active);
    store::save(&state)?;
    diag::batch(active, paths.len(), batch.failed.len());
    activation::batch_error(&batch.failed, paths.len())
}

#[tauri::command]
async fn install_fonts(
    app: tauri::AppHandle,
    store: State<'_, Store>,
    paths: Vec<String>,
    existing: Vec<String>,
    mode: String,
) -> Result<installer::InstallResult, String> {
    let mode = installer::InstallMode::parse(&mode)?;
    let (library_dir, keep_static) = {
        let state = store.0.lock().map_err(|e| e.to_string())?;
        (state.active_library_dir().map(|s| s.to_owned()), state.keep_static_styles)
    };
    let library = scanner::effective_managed_dir(library_dir.as_deref());
    let known: std::collections::HashSet<String> = existing.into_iter().collect();
    let scope_app = app.clone();
    let mut result = tauri::async_runtime::spawn_blocking(move || {
        installer::install(&app, paths, &known, mode, &library, keep_static)
    })
    .await
    .map_err(|e| e.to_string())?;
    let mut auto = false;
    if let Ok(mut state) = store.0.lock() {
        for path in &result.linked {
            state.linked.insert(path.clone());
        }
        auto = state.auto_activate_imports && result.installed.len() < 64;
        for face in &result.installed {
            let _ = activation::sync(&mut state, &face.path, auto);
        }
        let _ = store::save(&state);
    }
    for face in &result.installed {
        let p = std::path::Path::new(&face.path);
        if let Some(parent) = p.parent() {
            allow_dir(&scope_app, parent);
        }
    }
    for face in &mut result.installed {
        face.active = auto;
    }
    Ok(result)
}

fn source_of(state: &store::AppState, path: &str) -> duplicates::Source {
    duplicates::Source {
        path: path.to_string(),
        read_from: state.parked.get(path).map_or_else(|| path.into(), std::path::PathBuf::from),
        in_place: state.linked.contains(path),
    }
}

#[tauri::command]
async fn check_duplicates(store: State<'_, Store>, paths: Vec<String>) -> Result<Vec<duplicates::FileCheck>, String> {
    let sources: Vec<duplicates::Source> = {
        let state = store.0.lock().map_err(|e| e.to_string())?;
        paths.iter().map(|p| source_of(&state, p)).collect()
    };
    tauri::async_runtime::spawn_blocking(move || duplicates::check(&sources))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn uninstall_duplicate(
    store: State<'_, Store>,
    path: String,
    family: String,
    keep: Vec<String>,
    sha256: String,
) -> Result<TrashEntry, String> {
    let (remove, keep) = {
        let state = store.0.lock().map_err(|e| e.to_string())?;
        let keep: Vec<std::path::PathBuf> = keep.iter().map(|p| source_of(&state, p).read_from).collect();
        (source_of(&state, &path).read_from, keep)
    };
    let original = std::path::PathBuf::from(&path);
    tauri::async_runtime::spawn_blocking(move || {
        if scanner::is_system_font(&original) {
            return Err("system fonts are protected, nothing was deleted".to_string());
        }
        duplicates::verify(&remove, &keep, &sha256)
    })
    .await
    .map_err(|e| e.to_string())??;
    uninstall_font(store, path, family)
}

#[tauri::command]
fn uninstall_font(store: State<Store>, path: String, family: String) -> Result<TrashEntry, String> {
    {
        let mut state = store.0.lock().map_err(|e| e.to_string())?;
        if state.deactivated.contains(&path) {
            activation::sync(&mut state, &path, true)?;
            store::save(&state)?;
        }
        if state.linked.contains(&path) {
            activation::drop_linked_alias(&state, &path);
            let entry = installer::unlink(&path, &family)?;
            state.linked.remove(&path);
            store::save(&state)?;
            return Ok(entry);
        }
        activation::release(&state, &path);
    }
    installer::uninstall(&path, &family)
}

#[tauri::command]
fn list_trash() -> Vec<TrashEntry> {
    installer::list_trash()
}

#[tauri::command]
async fn affinity_connection() -> Result<affinity::AffinityConnection, String> {
    Ok(affinity::connection().await)
}

#[tauri::command]
fn affinity_link() -> Option<affinity::AffinityConnection> {
    affinity::last_link()
}

#[tauri::command]
fn affinity_session_activate(
    store: State<Store>,
    paths: Vec<String>,
) -> Result<Vec<String>, String> {
    let mut state = store.0.lock().map_err(|e| e.to_string())?;
    let total = paths.len();
    let mut failed = Vec::new();
    let mut activated = Vec::with_capacity(total);
    for path in paths {
        match activation::sync(&mut state, &path, true) {
            Ok(()) => activated.push(path),
            Err(e) => failed.push(e),
        }
    }
    store::save(&state)?;
    diag::batch(true, total, failed.len());
    affinity::note_activated(activated.clone());
    activation::batch_error(&failed, total).map(|()| activated)
}

#[tauri::command]
async fn online_catalogue(store: State<'_, Store>, force: bool) -> Result<online::CatalogueResponse, String> {
    let client = {
        let state = store.0.lock().map_err(|e| e.to_string())?;
        net::client(&state)?
    };
    online::fontsource::catalogue(&client, force).await
}

#[tauri::command]
async fn online_family(store: State<'_, Store>, id: String) -> Result<online::FamilyDetail, String> {
    let client = {
        let state = store.0.lock().map_err(|e| e.to_string())?;
        net::client(&state)?
    };
    online::github::detail(&client, &id).await
}

#[tauri::command]
async fn online_download(
    app: tauri::AppHandle,
    store: State<'_, Store>,
    id: String,
) -> Result<online::DownloadResult, String> {
    let client = {
        let state = store.0.lock().map_err(|e| e.to_string())?;
        net::client(&state)?
    };
    online::github::download(&app, &client, &id).await
}

#[tauri::command]
async fn online_preview(app: tauri::AppHandle, store: State<'_, Store>, id: String) -> Result<String, String> {
    let client = {
        let state = store.0.lock().map_err(|e| e.to_string())?;
        net::client(&state)?
    };
    let path = online::github::preview(&client, &id).await?;
    if let Some(parent) = std::path::Path::new(&path).parent() {
        allow_dir(&app, parent);
    }
    Ok(path)
}

#[tauri::command]
async fn online_card_preview(store: State<'_, Store>, id: String) -> Result<tauri::ipc::Response, String> {
    let client = {
        let state = store.0.lock().map_err(|e| e.to_string())?;
        net::client(&state)?
    };
    online::fontsource::card_preview(&client, &id).await.map(tauri::ipc::Response::new)
}

#[tauri::command]
fn online_clear_staging(id: String) {
    online::github::clear_staging(&id);
}

#[tauri::command]
async fn nerd_catalogue(store: State<'_, Store>, force: bool) -> Result<online::nerd::NerdCatalogueResponse, String> {
    let client = {
        let state = store.0.lock().map_err(|e| e.to_string())?;
        net::client(&state)?
    };
    online::nerd::catalogue(&client, force).await
}

#[tauri::command]
async fn nerd_preview(app: tauri::AppHandle, store: State<'_, Store>, id: String) -> Result<String, String> {
    let client = {
        let state = store.0.lock().map_err(|e| e.to_string())?;
        net::client(&state)?
    };
    let path = online::nerd::preview(&client, &id).await?;
    if let Some(parent) = std::path::Path::new(&path).parent() {
        allow_dir(&app, parent);
    }
    Ok(path)
}

#[tauri::command]
async fn nerd_download(
    app: tauri::AppHandle,
    store: State<'_, Store>,
    id: String,
    variants: Vec<String>,
) -> Result<online::DownloadResult, String> {
    let client = {
        let state = store.0.lock().map_err(|e| e.to_string())?;
        net::client(&state)?
    };
    let report = move |p: online::DownloadProgress| {
        let _ = tauri::Emitter::emit(&app, "online:progress", p);
    };
    online::nerd::download(&report, &client, &id, &variants).await
}

#[tauri::command]
fn nerd_clear_staging(id: String) {
    online::nerd::clear_staging(&id);
}

#[tauri::command]
fn online_hosts() -> Vec<String> {
    net::ALLOWED_HOSTS.iter().map(|h| h.to_string()).collect()
}

#[tauri::command]
fn restore_from_trash(store: State<Store>, entry_id: String) -> Result<(), String> {
    match installer::restore(&entry_id)? {
        installer::RestoreOutcome::Moved => Ok(()),
        installer::RestoreOutcome::Relinked(path) => {
            let mut state = store.0.lock().map_err(|e| e.to_string())?;
            state.linked.insert(path);
            store::save(&state)
        }
    }
}

#[tauri::command]
fn delete_trash_entry(entry_id: String) -> Result<(), String> {
    installer::delete_trash_entry(&entry_id)
}

#[tauri::command]
fn empty_trash() -> Result<(), String> {
    installer::empty_trash()
}

#[tauri::command]
fn get_tags(store: State<Store>) -> Result<HashMap<String, Vec<String>>, String> {
    let state = store.0.lock().map_err(|e| e.to_string())?;
    Ok(state.tags.clone())
}

#[tauri::command]
fn set_tags(store: State<Store>, family: String, tags: Vec<String>) -> Result<(), String> {
    let mut state = store.0.lock().map_err(|e| e.to_string())?;
    if tags.is_empty() {
        state.tags.remove(&family);
    } else {
        state.tags.insert(family, tags);
    }
    store::save(&state)
}

#[tauri::command]
fn get_collections(store: State<Store>) -> Result<HashMap<String, Vec<String>>, String> {
    let state = store.0.lock().map_err(|e| e.to_string())?;
    Ok(state.collections.clone())
}

#[tauri::command]
fn set_collection(store: State<Store>, name: String, families: Vec<String>) -> Result<(), String> {
    let mut state = store.0.lock().map_err(|e| e.to_string())?;
    state.collections.insert(name, families);
    store::save(&state)
}

#[tauri::command]
fn delete_collection(store: State<Store>, name: String) -> Result<(), String> {
    let mut state = store.0.lock().map_err(|e| e.to_string())?;
    state.collections.remove(&name);
    store::save(&state)
}

#[tauri::command]
fn rename_collection(store: State<Store>, from: String, to: String) -> Result<(), String> {
    let mut state = store.0.lock().map_err(|e| e.to_string())?;
    if state.collections.contains_key(&to) {
        return Err(format!("a collection named \"{to}\" already exists"));
    }
    let families = state
        .collections
        .remove(&from)
        .ok_or_else(|| format!("collection \"{from}\" not found"))?;
    state.collections.insert(to, families);
    store::save(&state)
}

#[tauri::command]
fn play_sound(kind: String, level: String) {
    sound::play(&kind, &level);
}

#[tauri::command]
fn get_notes(store: State<Store>) -> Result<HashMap<String, String>, String> {
    let state = store.0.lock().map_err(|e| e.to_string())?;
    Ok(state.notes.clone())
}

#[tauri::command]
fn set_note(store: State<Store>, family: String, note: String) -> Result<(), String> {
    let mut state = store.0.lock().map_err(|e| e.to_string())?;
    if note.trim().is_empty() {
        state.notes.remove(&family);
    } else {
        state.notes.insert(family, note);
    }
    store::save(&state)
}

#[tauri::command]
fn get_covers(store: State<Store>) -> Result<HashMap<String, String>, String> {
    let state = store.0.lock().map_err(|e| e.to_string())?;
    Ok(covers::all(&state))
}

#[tauri::command]
fn set_cover(app: tauri::AppHandle, store: State<Store>, family: String, source: String) -> Result<String, String> {
    let mut state = store.0.lock().map_err(|e| e.to_string())?;
    let path = covers::set(&mut state, &family, std::path::Path::new(&source))?;
    store::save(&state)?;
    allow_dir(&app, &store::covers_dir());
    Ok(path)
}

#[tauri::command]
fn remove_cover(store: State<Store>, family: String) -> Result<(), String> {
    let mut state = store.0.lock().map_err(|e| e.to_string())?;
    covers::remove(&mut state, &family);
    store::save(&state)
}

#[tauri::command]
fn get_favorites(store: State<Store>) -> Result<Vec<String>, String> {
    let state = store.0.lock().map_err(|e| e.to_string())?;
    Ok(state.favorites.iter().cloned().collect())
}

#[tauri::command]
fn set_favorite(store: State<Store>, family: String, favorite: bool) -> Result<(), String> {
    let mut state = store.0.lock().map_err(|e| e.to_string())?;
    if favorite {
        state.favorites.insert(family);
    } else {
        state.favorites.remove(&family);
    }
    store::save(&state)
}

const DESIGN_W: f64 = 1280.0;
const DESIGN_H: f64 = 820.0;
const SCALE_STEPS: [f64; 4] = [0.8, 0.85, 0.9, 1.0];

fn auto_ui_scale(avail_w: f64, avail_h: f64) -> f64 {
    let raw = (avail_w / DESIGN_W).min(avail_h / DESIGN_H);
    let mut chosen = SCALE_STEPS[0];
    for step in SCALE_STEPS {
        if step <= raw + 0.0001 {
            chosen = step;
        }
    }
    chosen
}

fn fit_window(window: &tauri::WebviewWindow, scale_pref: Option<f64>) {
    let Ok(Some(monitor)) = window.current_monitor() else {
        if let Some(scale) = scale_pref {
            let _ = window.set_zoom(scale);
        }
        return;
    };
    let dpi = monitor.scale_factor();
    if !(dpi > 0.0) {
        return;
    }
    let work = monitor.work_area();
    let avail_w = work.size.width as f64 / dpi;
    let avail_h = work.size.height as f64 / dpi;
    if !(avail_w > 0.0) || !(avail_h > 0.0) {
        return;
    }

    if let Ok(size) = window.inner_size() {
        let cur_w = size.width as f64 / dpi;
        let cur_h = size.height as f64 / dpi;
        let w = cur_w.min(avail_w);
        let h = cur_h.min(avail_h);
        if w < cur_w - 0.5 || h < cur_h - 0.5 {
            let _ = window.set_size(tauri::LogicalSize::new(w, h));
        }
        let x = work.position.x as f64 / dpi + (avail_w - w).max(0.0) / 2.0;
        let y = work.position.y as f64 / dpi + (avail_h - h).max(0.0) / 2.0;
        let _ = window.set_position(tauri::LogicalPosition::new(x, y));
    }

    let scale = scale_pref.unwrap_or_else(|| auto_ui_scale(avail_w, avail_h));
    let _ = window.set_zoom(scale);
}

#[tauri::command]
fn set_ui_scale(window: tauri::WebviewWindow, scale: Option<f64>) -> Result<f64, String> {
    let clamped = scale.map(|s| s.clamp(0.5, 2.0));
    fit_window_scale_only(&window, clamped)
}

fn fit_window_scale_only(window: &tauri::WebviewWindow, scale_pref: Option<f64>) -> Result<f64, String> {
    let resolved = match scale_pref {
        Some(s) => s,
        None => {
            let monitor = window
                .current_monitor()
                .map_err(|e| e.to_string())?
                .ok_or("no monitor")?;
            let dpi = monitor.scale_factor();
            let work = monitor.work_area();
            auto_ui_scale(
                work.size.width as f64 / dpi,
                work.size.height as f64 / dpi,
            )
        }
    };
    window.set_zoom(resolved).map_err(|e| e.to_string())?;
    Ok(resolved)
}

#[tauri::command]
async fn fonts_with_char(paths: Vec<String>, codepoint: u32) -> Result<Vec<String>, String> {
    let Some(ch) = char::from_u32(codepoint) else {
        return Err("not a Unicode character".into());
    };
    tauri::async_runtime::spawn_blocking(move || sweep_charset(&paths, ch))
        .await
        .map_err(|e| e.to_string())
}

fn sweep_charset(paths: &[String], ch: char) -> Vec<String> {
    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .min(8)
        .max(1);
    let chunk = paths.len().div_ceil(workers).max(1);
    std::thread::scope(|scope| {
        let handles: Vec<_> = paths
            .chunks(chunk)
            .map(|group| {
                scope.spawn(move || {
                    let mut found = Vec::new();
                    for path in group {
                        let Ok(data) = parser::read_sfnt(std::path::Path::new(path)) else {
                            continue;
                        };
                        let count = ttf_parser::fonts_in_collection(&data).unwrap_or(1);
                        let covered = (0..count).any(|i| {
                            ttf_parser::Face::parse(&data, i)
                                .map(|f| f.glyph_index(ch).is_some())
                                .unwrap_or(false)
                        });
                        if covered {
                            found.push(path.clone());
                        }
                    }
                    found
                })
            })
            .collect();
        handles
            .into_iter()
            .filter_map(|h| h.join().ok())
            .flatten()
            .collect::<Vec<String>>()
    })
}

#[tauri::command]
async fn get_preview_font(path: String, face_index: u32) -> Result<tauri::ipc::Response, String> {
    let data = parser::read_sfnt(std::path::Path::new(&path))?;
    match repair::rebuild(&data, face_index) {
        Some(fixed) => {
            diag::log(&format!("preview: webview refused {path}, rebuilt a clean copy"));
            Ok(tauri::ipc::Response::new(fixed))
        }
        None => {
            diag::log(&format!("preview: webview refused {path}, no clean copy possible"));
            Err(format!("couldn't rebuild a preview for {path}"))
        }
    }
}

#[tauri::command]
fn get_charset(path: String, face_index: u32) -> Result<Vec<u32>, String> {
    let data = parser::read_sfnt(std::path::Path::new(&path))?;
    let face = ttf_parser::Face::parse(&data, face_index).map_err(|e| e.to_string())?;
    let mut cps: Vec<u32> = Vec::new();
    if let Some(cmap) = face.tables().cmap {
        for sub in cmap.subtables {
            if !sub.is_unicode() {
                continue;
            }
            sub.codepoints(|cp| {
                if cp > 0x20 && cp != 0x7f {
                    cps.push(cp);
                }
            });
        }
    }
    cps.sort_unstable();
    cps.dedup();
    cps.truncate(4096);
    Ok(cps)
}

#[tauri::command]
fn export_font(src: String, dest: String) -> Result<(), String> {
    export::export_file(std::path::Path::new(&src), std::path::Path::new(&dest))
}

#[tauri::command]
fn write_text_file(path: String, content: String) -> Result<(), String> {
    std::fs::write(&path, content).map_err(|e| e.to_string())
}

#[tauri::command]
fn read_text_file(path: String) -> Result<String, String> {
    let meta = std::fs::metadata(&path).map_err(|e| e.to_string())?;
    if meta.len() > 8 * 1024 * 1024 {
        return Err("file is too large to be a library export".into());
    }
    std::fs::read_to_string(&path).map_err(|e| e.to_string())
}

static SESSION_ACTIVATED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

#[tauri::command]
fn set_fonts_active_session(store: State<Store>, paths: Vec<String>) -> Result<(), String> {
    let mut state = store.0.lock().map_err(|e| e.to_string())?;
    let total = paths.len();
    let batch = activation::sync_many(&mut state, &paths, true);
    store::save(&state)?;
    diag::batch(true, total, batch.failed.len());
    if let Ok(mut session) = SESSION_ACTIVATED.lock() {
        session.extend(batch.done);
    }
    activation::batch_error(&batch.failed, total)
}

fn revert_session_activations(app: &tauri::AppHandle) {
    use tauri::Manager;
    let paths: Vec<String> = match SESSION_ACTIVATED.lock() {
        Ok(mut s) => std::mem::take(&mut *s),
        Err(_) => return,
    };
    if paths.is_empty() {
        return;
    }
    let store = app.state::<Store>();
    let mut guard = match store.0.lock() {
        Ok(g) => g,
        Err(_) => return,
    };
    activation::sync_many(&mut guard, &paths, false);
    affinity::revert_session(&mut guard);
    let _ = store::save(&guard);
}

#[tauri::command]
fn write_binary_file(path: String, data: Vec<u8>) -> Result<(), String> {
    std::fs::write(&path, data).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_features(path: String, face_index: u32) -> Result<Vec<String>, String> {
    let data = parser::read_sfnt(std::path::Path::new(&path))?;
    let face = ttf_parser::Face::parse(&data, face_index).map_err(|e| e.to_string())?;
    let mut tags: Vec<String> = Vec::new();
    let mut collect = |table: Option<ttf_parser::opentype_layout::LayoutTable>| {
        if let Some(t) = table {
            for f in t.features {
                tags.push(String::from_utf8_lossy(&f.tag.to_bytes()).into_owned());
            }
        }
    };
    collect(face.tables().gsub);
    collect(face.tables().gpos);
    tags.sort_unstable();
    tags.dedup();
    Ok(tags)
}

#[tauri::command]
async fn export_fonts(files: Vec<export::GroupFile>, dest_dir: String) -> Result<export::Report, String> {
    tauri::async_runtime::spawn_blocking(move || {
        export::export_flat(std::path::Path::new(&dest_dir), &files)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn is_scanned_folder(store: State<Store>, dir: String) -> Result<bool, String> {
    let state = store.0.lock().map_err(|e| e.to_string())?;
    let roots: Vec<std::path::PathBuf> = scanner::all_dirs(&state.scan_dirs())
        .into_iter()
        .map(|(root, _)| root)
        .collect();
    Ok(export::is_inside(std::path::Path::new(&dir), &roots))
}

#[tauri::command]
async fn export_collection(
    dest_dir: String,
    name: String,
    families: Vec<export::Group>,
) -> Result<export::Report, String> {
    tauri::async_runtime::spawn_blocking(move || {
        export::export(std::path::Path::new(&dest_dir), &name, &families)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Settings {
    extra_dirs: Vec<String>,
    watch_enabled: bool,
    auto_activate_imports: bool,
    library_dir: Option<String>,
    library_dir_enabled: bool,
    affinity_enabled: bool,
    affinity_deactivate_on_quit: bool,
    online_fonts_enabled: bool,
    #[serde(default)]
    keep_static_styles: bool,
}

#[tauri::command]
fn get_settings(store: State<Store>) -> Result<Settings, String> {
    let state = store.0.lock().map_err(|e| e.to_string())?;
    Ok(Settings {
        extra_dirs: state.extra_dirs.clone(),
        watch_enabled: state.watch_enabled,
        auto_activate_imports: state.auto_activate_imports,
        library_dir: state.library_dir.clone(),
        library_dir_enabled: state.library_dir_enabled,
        affinity_enabled: state.affinity_enabled,
        affinity_deactivate_on_quit: state.affinity_deactivate_on_quit,
        online_fonts_enabled: state.online_fonts_enabled,
        keep_static_styles: state.keep_static_styles,
    })
}

#[tauri::command(async)]
fn set_settings(
    app: tauri::AppHandle,
    store: State<Store>,
    settings: Settings,
) -> Result<(), String> {
    let scanned = {
        let mut state = store.0.lock().map_err(|e| e.to_string())?;
        state.extra_dirs = settings.extra_dirs.clone();
        state.watch_enabled = settings.watch_enabled;
        state.auto_activate_imports = settings.auto_activate_imports;
        state.library_dir = settings.library_dir.clone();
        state.library_dir_enabled = settings.library_dir_enabled;
        state.affinity_enabled = settings.affinity_enabled;
        state.affinity_deactivate_on_quit = settings.affinity_deactivate_on_quit;
        state.online_fonts_enabled = settings.online_fonts_enabled;
        state.keep_static_styles = settings.keep_static_styles;
        store::save(&state)?;
        state.scan_dirs()
    };
    allow_dir(
        &app,
        &scanner::effective_managed_dir(
            settings
                .library_dir_enabled
                .then(|| settings.library_dir.as_deref())
                .flatten(),
        ),
    );
    allow_previews(&app, &scanned);
    apply_watch(&app)
}

#[tauri::command]
fn portable_dir() -> Option<String> {
    store::portable_dir().map(|dir| dir.to_string_lossy().into_owned())
}

#[tauri::command]
fn default_library_dir() -> String {
    scanner::managed_font_dir().to_string_lossy().into_owned()
}

fn allow_dir(app: &tauri::AppHandle, dir: &std::path::Path) {
    let dir = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let _ = app.asset_protocol_scope().allow_directory(&dir, true);
}

fn allow_previews(app: &tauri::AppHandle, extra: &[String]) {
    let scope = app.asset_protocol_scope();
    for (dir, _) in scanner::all_dirs(extra) {
        let dir = std::fs::canonicalize(&dir).unwrap_or(dir);
        let _ = scope.allow_directory(&dir, true);
    }
}

fn apply_watch(app: &tauri::AppHandle) -> Result<(), String> {
    let handle: State<watcher::WatchHandle> = app.state();
    let mut slot = handle.0.lock().map_err(|e| e.to_string())?;
    let (enabled, scanned) = {
        let store: State<Store> = app.state();
        let state = store.0.lock().map_err(|e| e.to_string())?;
        (state.watch_enabled, state.scan_dirs())
    };
    *slot = None;
    if enabled {
        let dirs = scanner::all_dirs(&scanned).into_iter().map(|(d, _)| d).collect();
        *slot = Some(watcher::start(app.clone(), dirs)?);
    }
    Ok(())
}

fn close_to_tray_enabled(app: &tauri::AppHandle) -> bool {
    app.try_state::<Store>()
        .and_then(|store| {
            store
                .0
                .lock()
                .ok()
                .and_then(|s| s.prefs.get("closeToTray").and_then(|v| v.as_bool()))
        })
        .unwrap_or(false)
}

fn show_main(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn build_tray(app: &tauri::AppHandle) -> tauri::Result<()> {
    use tauri::menu::{Menu, MenuItem};
    use tauri::tray::TrayIconBuilder;

    let show = MenuItem::with_id(app, "show", "Show ZFontManager", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &quit])?;

    let icon = app
        .default_window_icon()
        .ok_or_else(|| tauri::Error::InvalidIcon(std::io::Error::other("no bundled window icon")))?
        .clone();

    let builder = TrayIconBuilder::with_id("main-tray")
        .icon(icon)
        .tooltip("ZFontManager")
        .menu(&menu);

    let builder = if cfg!(target_os = "windows") {
        builder.show_menu_on_left_click(false)
    } else {
        builder
    };

    builder
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_main(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let tauri::tray::TrayIconEvent::Click {
                button: tauri::tray::MouseButton::Left,
                button_state: tauri::tray::MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

#[tauri::command]
fn set_autostart(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    use tauri_plugin_autostart::ManagerExt;
    let mgr = app.autolaunch();
    if enabled {
        mgr.enable().map_err(|e| e.to_string())
    } else {
        mgr.disable().map_err(|e| e.to_string())
    }
}

#[tauri::command]
fn get_autostart(app: tauri::AppHandle) -> Result<bool, String> {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_prefs(store: State<Store>) -> Result<serde_json::Value, String> {
    let state = store.0.lock().map_err(|e| e.to_string())?;
    Ok(state.prefs.clone())
}

#[tauri::command]
fn set_prefs(store: State<Store>, prefs: serde_json::Value) -> Result<(), String> {
    let mut state = store.0.lock().map_err(|e| e.to_string())?;
    state.prefs = prefs;
    store::save(&state)
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err(format!("refusing to open non-web URL: {url}"));
    }

    #[cfg(target_os = "linux")]
    let spawned = std::process::Command::new("xdg-open").arg(&url).spawn();

    #[cfg(target_os = "macos")]
    let spawned = std::process::Command::new("open").arg(&url).spawn();

    #[cfg(target_os = "windows")]
    let spawned = {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        std::process::Command::new("cmd")
            .args(["/C", "start", "", &url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
    };

    spawned.map(|_| ()).map_err(|e| e.to_string())
}

#[tauri::command]
async fn studio_available() -> bool {
    #[cfg(feature = "studio-bridge")]
    return studio_bridge::available().await;
    #[cfg(not(feature = "studio-bridge"))]
    false
}

#[tauri::command]
async fn studio_open(paths: Vec<String>) -> Result<(), String> {
    #[cfg(feature = "studio-bridge")]
    return studio_bridge::open(paths).await;
    #[cfg(not(feature = "studio-bridge"))]
    {
        let _ = paths;
        Err("not available".into())
    }
}

#[tauri::command]
fn adobe_available() -> bool {
    adobe::available()
}

#[tauri::command]
async fn apply_font_in_app(
    app: String,
    postscript_name: String,
    label: String,
) -> Result<String, String> {
    let target = adobe::Target::parse(&app)?;
    tauri::async_runtime::spawn_blocking(move || adobe::apply(target, &postscript_name, &label))
        .await
        .map_err(|e| e.to_string())?
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct EditorsInfo {
    editors: Vec<editors::Editor>,
    suggested: Option<editors::Editor>,
}

async fn detect_fontforge() -> Result<Option<editors::Editor>, String> {
    tauri::async_runtime::spawn_blocking(editors::detect_fontforge)
        .await
        .map_err(|e| e.to_string())
}

fn save_editors(
    store: &State<'_, Store>,
    list: Vec<editors::Editor>,
) -> Result<Vec<editors::Editor>, String> {
    let mut state = store.0.lock().map_err(|e| e.to_string())?;
    state.editors = Some(list.clone());
    store::save(&state)?;
    Ok(list)
}

fn current_editors(store: &State<'_, Store>) -> Result<Vec<editors::Editor>, String> {
    let state = store.0.lock().map_err(|e| e.to_string())?;
    Ok(state.editors.clone().unwrap_or_default())
}

#[tauri::command]
async fn editors_get(store: State<'_, Store>) -> Result<EditorsInfo, String> {
    let detected = detect_fontforge().await?;
    let mut state = store.0.lock().map_err(|e| e.to_string())?;
    if state.editors.is_none() {
        if let Some(found) = &detected {
            state.editors = Some(vec![found.clone()]);
            store::save(&state)?;
        }
    }
    let editors = state.editors.clone().unwrap_or_default();
    let suggested = detected.filter(|found| !editors::knows(&editors, found));
    Ok(EditorsInfo { editors, suggested })
}

#[tauri::command]
async fn editor_add(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    store: State<'_, Store>,
    title: String,
) -> Result<Option<Vec<editors::Editor>>, String> {
    use tauri_plugin_dialog::DialogExt;
    let dialog = app.dialog().file().set_title(title).set_parent(&window);
    #[cfg(target_os = "windows")]
    let dialog = dialog.add_filter("Programs", &["exe", "bat", "cmd", "com"]);
    let picked = tauri::async_runtime::spawn_blocking(move || dialog.blocking_pick_file())
        .await
        .map_err(|e| e.to_string())?;
    let Some(picked) = picked else {
        return Ok(None);
    };
    let path = picked.into_path().map_err(|e| e.to_string())?;
    editors::check_program(&path)?;
    let mut list = current_editors(&store)?;
    let program = path.to_string_lossy().into_owned();
    if !list.iter().any(|e| e.program == program) {
        list.push(editors::Editor {
            id: editors::next_id(&list),
            name: editors::display_name(&path),
            program,
            args: String::new(),
        });
    }
    save_editors(&store, list).map(Some)
}

#[tauri::command]
async fn editor_add_detected(store: State<'_, Store>) -> Result<Vec<editors::Editor>, String> {
    let found = detect_fontforge()
        .await?
        .ok_or_else(|| "FontForge was not found".to_string())?;
    let mut list = current_editors(&store)?;
    if !editors::knows(&list, &found) {
        list.insert(0, found);
    }
    save_editors(&store, list)
}

#[tauri::command]
fn editor_update(
    store: State<'_, Store>,
    id: String,
    name: String,
    args: String,
) -> Result<Vec<editors::Editor>, String> {
    let mut list = current_editors(&store)?;
    let editor = list
        .iter_mut()
        .find(|e| e.id == id)
        .ok_or_else(|| "unknown editor".to_string())?;
    if !name.trim().is_empty() {
        editor.name = name.trim().to_string();
    }
    editor.args = args.trim().to_string();
    save_editors(&store, list)
}

#[tauri::command]
fn editor_remove(store: State<'_, Store>, id: String) -> Result<Vec<editors::Editor>, String> {
    let mut list = current_editors(&store)?;
    list.retain(|e| e.id != id);
    save_editors(&store, list)
}

#[tauri::command]
async fn editor_open(store: State<'_, Store>, id: String, path: String) -> Result<(), String> {
    let editor = current_editors(&store)?
        .into_iter()
        .find(|e| e.id == id)
        .ok_or_else(|| "unknown editor".to_string())?;
    if !std::path::Path::new(&path).is_file() {
        return Err(format!("{path} was not found"));
    }
    tauri::async_runtime::spawn_blocking(move || editors::open(&editor, &path))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(target_os = "macos")]
fn install_macos_zoom_monitor(handle: tauri::AppHandle) {
    use block2::RcBlock;
    use objc2_app_kit::{NSEvent, NSEventMask, NSEventModifierFlags, NSEventType};
    use std::cell::RefCell;
    use std::ptr::NonNull;
    use std::time::{Duration, Instant};
    use tauri::Emitter;

    struct State {
        mag_acc: f64,
        last_mag: Instant,
        scroll_acc: f64,
        last_scroll: Instant,
    }

    let state = RefCell::new(State {
        mag_acc: 0.0,
        last_mag: Instant::now(),
        scroll_acc: 0.0,
        last_scroll: Instant::now(),
    });

    let block = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
        let ev = unsafe { event.as_ref() };
        let ty = ev.r#type();
        let mods = ev.modifierFlags();
        let now = Instant::now();

        if ty == NSEventType::Magnify {
            let mag = ev.magnification();
            if mag != 0.0 {
                let mut st = state.borrow_mut();
                if now.duration_since(st.last_mag) > Duration::from_millis(350)
                    || (st.mag_acc != 0.0 && mag.signum() != st.mag_acc.signum())
                {
                    st.mag_acc = 0.0;
                }
                st.last_mag = now;
                st.mag_acc += mag;
                if st.mag_acc.abs() >= 0.12 {
                    let step: i8 = if st.mag_acc > 0.0 { 1 } else { -1 };
                    st.mag_acc = 0.0;
                    let _ = handle.emit("native-zoom", step);
                }
            }
            return std::ptr::null_mut();
        }

        if ty == NSEventType::ScrollWheel
            && (mods.contains(NSEventModifierFlags::Command)
                || mods.contains(NSEventModifierFlags::Control))
        {
            let dy = ev.scrollingDeltaY();
            if dy != 0.0 {
                if !ev.hasPreciseScrollingDeltas() {
                    let step: i8 = if dy > 0.0 { 1 } else { -1 };
                    let _ = handle.emit("native-zoom", step);
                } else {
                    let mut st = state.borrow_mut();
                    if now.duration_since(st.last_scroll) > Duration::from_millis(350)
                        || (st.scroll_acc != 0.0 && dy.signum() != st.scroll_acc.signum())
                    {
                        st.scroll_acc = 0.0;
                    }
                    st.last_scroll = now;
                    st.scroll_acc += dy;
                    if st.scroll_acc.abs() >= 30.0 {
                        let step: i8 = if st.scroll_acc > 0.0 { 1 } else { -1 };
                        st.scroll_acc = 0.0;
                        let _ = handle.emit("native-zoom", step);
                    }
                }
            }
            return std::ptr::null_mut();
        }

        if ty == NSEventType::KeyDown
            && mods.contains(NSEventModifierFlags::Command)
            && !mods.contains(NSEventModifierFlags::Option)
            && !mods.contains(NSEventModifierFlags::Control)
        {
            let code = ev.keyCode();
            if code == 24 || code == 69 {
                let _ = handle.emit("native-zoom", 1i8);
                return std::ptr::null_mut();
            }
            if code == 27 || code == 78 {
                let _ = handle.emit("native-zoom", -1i8);
                return std::ptr::null_mut();
            }
            if code == 29 || code == 82 {
                let _ = handle.emit("native-zoom", 0i8);
                return std::ptr::null_mut();
            }
        }

        event.as_ptr()
    });

    let mask = NSEventMask::Magnify | NSEventMask::ScrollWheel | NSEventMask::KeyDown;
    if let Some(monitor) =
        unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &block) }
    {
        std::mem::forget(monitor);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "windows")]
    if let Some(dir) = store::portable_dir() {
        unsafe { std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", dir.join("WebView2")) };
    }
    let mut state = store::load();
    diag::session_start();
    activation::reconcile(&mut state);
    #[cfg(feature = "studio-bridge")]
    studio_bridge::cleanup_leftovers();

    let ui_scale_pref = state
        .prefs
        .get("uiScale")
        .and_then(|v| v.as_f64())
        .map(|s| s.clamp(0.5, 2.0));
    let scanned = state.scan_dirs();
    let library_dir = state.active_library_dir().map(|s| s.to_owned());
    let linked_dirs: Vec<String> = state.linked.iter().cloned().collect();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .manage(Store(std::sync::Mutex::new(state)))
        .manage(watcher::WatchHandle(std::sync::Mutex::new(None)))
        .setup(move |app| {
            #[cfg(feature = "studio-bridge")]
            {
                app.manage(studio_bridge::StudioBridge(std::sync::Mutex::new(None)));
                studio_bridge::start(app.handle());
            }
            #[cfg(target_os = "macos")]
            install_macos_zoom_monitor(app.handle().clone());
            if let Some(window) = app.get_webview_window("main") {
                fit_window(&window, ui_scale_pref);
            }
            let tray_ok = build_tray(app.handle()).is_ok();
            if let Some(window) = app.get_webview_window("main") {
                let handle = app.handle().clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        if tray_ok && close_to_tray_enabled(&handle) {
                            api.prevent_close();
                            if let Some(w) = handle.get_webview_window("main") {
                                let _ = w.hide();
                            }
                        }
                    }
                });
            }
            allow_previews(app.handle(), &scanned);
            allow_dir(app.handle(), &store::covers_dir());
            allow_dir(
                app.handle(),
                &scanner::effective_managed_dir(library_dir.as_deref()),
            );
            for path in &linked_dirs {
                if let Some(parent) = std::path::Path::new(path).parent() {
                    allow_dir(app.handle(), parent);
                }
            }
            let watch_app = app.handle().clone();
            std::thread::spawn(move || {
                let _ = apply_watch(&watch_app);
            });
            if !cfg!(target_os = "linux") {
                let affinity_app = app.handle().clone();
                std::thread::spawn(move || loop {
                    affinity::tick(&affinity_app);
                    std::thread::sleep(std::time::Duration::from_secs(2));
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            set_autostart,
            get_autostart,
            scan_fonts,
            set_font_active,
            set_fonts_active,
            set_fonts_active_session,
            install_fonts,
            uninstall_font,
            check_duplicates,
            uninstall_duplicate,
            list_trash,
            affinity_connection,
            affinity_link,
            affinity_session_activate,
            online_catalogue,
            online_family,
            online_download,
            online_preview,
            online_card_preview,
            online_clear_staging,
            online_hosts,
            nerd_catalogue,
            nerd_preview,
            nerd_download,
            nerd_clear_staging,
            restore_from_trash,
            delete_trash_entry,
            empty_trash,
            get_tags,
            set_tags,
            get_collections,
            set_collection,
            delete_collection,
            rename_collection,
            export_font,
            export_fonts,
            is_scanned_folder,
            export_collection,
            write_text_file,
            read_text_file,
            write_binary_file,
            get_features,
            get_favorites,
            get_covers,
            set_cover,
            remove_cover,
            set_favorite,
            get_notes,
            set_note,
            play_sound,
            get_charset,
            get_preview_font,
            portable_dir,
            fonts_with_char,
            set_ui_scale,
            get_prefs,
            set_prefs,
            get_settings,
            set_settings,
            default_library_dir,
            open_url,
            adobe_available,
            apply_font_in_app,
            studio_available,
            studio_open,
            editors_get,
            editor_add,
            editor_add_detected,
            editor_update,
            editor_remove,
            editor_open
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                revert_session_activations(app);
                #[cfg(feature = "studio-bridge")]
                studio_bridge::shutdown(app);
            }
        });
}
