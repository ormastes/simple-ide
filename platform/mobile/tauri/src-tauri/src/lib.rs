//! Simple Office for Android and iOS: a WebView around the Simple engine.

mod engine;

use base64::{engine::general_purpose::STANDARD, Engine as _};
use std::io::{Read, Write};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::{DialogExt, FilePath};
use tauri_plugin_fs::{FsExt, OpenOptions};

const MAX_IMPORT: u64 = 20 << 20;

#[tauri::command(async)]
fn office_event(fields: Vec<String>, engine: State<'_, engine::Engine>) -> Result<Vec<String>, String> {
    engine.send(&fields)
}

fn file_name(app: &AppHandle, path: &FilePath) -> String {
    // Android gives a content:// address; its display name needs a lookup.
    app.path().file_name(&path.to_string()).unwrap_or_default()
}

/// Lets the person pick a file and opens a copy of it. An empty answer means
/// they cancelled.
#[tauri::command(async)]
fn office_import(app: AppHandle, engine: State<'_, engine::Engine>) -> Result<Vec<String>, String> {
    let Some(path) = app.dialog().file().blocking_pick_file() else { return Ok(vec![]) };
    let name = file_name(&app, &path);
    let mut options = OpenOptions::new();
    options.read(true);
    let file = app.fs().open(path, options).map_err(|e| format!("The file could not be opened: {e}"))?;
    let mut data = Vec::new();
    file.take(MAX_IMPORT + 1).read_to_end(&mut data).map_err(|e| format!("The file could not be read: {e}"))?;
    if data.len() as u64 > MAX_IMPORT {
        return Err("Files over 20 MB are not supported".into());
    }
    engine.send(&["import".into(), name, STANDARD.encode(data)])
}

/// Saves the open document where the person chooses. True when saved.
#[tauri::command(async)]
fn office_export(format: String, app: AppHandle, engine: State<'_, engine::Engine>) -> Result<bool, String> {
    let reply = engine.send(&["export".into(), format.clone()])?;
    let [kind, name, _mime, body] = reply.as_slice() else {
        return Err(reply.last().cloned().unwrap_or_default());
    };
    if kind != "export" {
        return Err("The document could not be exported".into());
    }
    let data = STANDARD.decode(body).map_err(|e| e.to_string())?;
    // The filter gives Android the file type, so a second copy is "name (1).docx".
    let picker = app.dialog().file().set_file_name(name).add_filter(&format, &[&format]);
    let Some(path) = picker.blocking_save_file() else { return Ok(false) };
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    let mut file = app.fs().open(path, options).map_err(|e| format!("The file could not be saved: {e}"))?;
    file.write_all(&data).and_then(|_| file.flush()).map_err(|e| format!("The file could not be saved: {e}"))?;
    Ok(true)
}

/// The store's side of updates. Only Android has one; elsewhere every question
/// is answered with nothing, so nothing is ever shown.
struct Store(#[cfg(target_os = "android")] tauri::plugin::PluginHandle<tauri::Wry>);

impl Store {
    #[cfg(target_os = "android")]
    async fn ask(&self, command: &str) -> Result<String, String> {
        #[derive(serde::Deserialize)]
        struct Answer {
            value: String,
        }
        self.0.run_mobile_plugin_async::<Answer>(command, ()).await.map(|a| a.value).map_err(|e| e.to_string())
    }
    #[cfg(not(target_os = "android"))]
    async fn ask(&self, _: &str) -> Result<String, String> {
        Ok(String::new())
    }
}

fn store_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri::plugin::Builder::new("store")
        .setup(|app, _api| {
            #[cfg(target_os = "android")]
            app.manage(Store(_api.register_android_plugin("com.simple.office", "UpdatePlugin")?));
            #[cfg(not(target_os = "android"))]
            app.manage(Store());
            Ok(())
        })
        .build()
}

/// notice: "show" when an update found earlier may be offered now.
/// check: asks the store and stores the answer for a later start.
/// start | restart: the store's own flow. later | skip: the person's choice.
/// "downloaded" means an update waits for a restart.
#[tauri::command]
async fn office_update(action: String, store: State<'_, Store>, engine: State<'_, engine::Engine>) -> Result<String, String> {
    if action == "start" || action == "restart" {
        return store.ask(&action).await;
    }
    let facts = store.ask("facts").await?;
    if facts.is_empty() {
        return Ok(facts);
    }
    let tell = |what: &str, offered: String| {
        engine.send(&["update".into(), what.into(), offered, facts.clone()]).map(|r| r.last().cloned().unwrap_or_default())
    };
    match action.as_str() {
        "notice" => tell("ask", String::new()),
        "check" => {
            let found = store.ask("check").await?;
            if found != "downloaded" {
                tell("seen", found)?;
                return Ok(String::new());
            }
            Ok(found)
        }
        "later" | "skip" => tell(&action, String::new()),
        _ => Err(format!("Unknown action: {action}")),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(store_plugin())
        .setup(|app| {
            let folder = app.path().app_data_dir()?.join("documents");
            std::fs::create_dir_all(&folder)?;
            app.manage(engine::Engine::start(folder.to_string_lossy().into_owned())?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![office_event, office_import, office_export, office_update])
        .run(tauri::generate_context!())
        .expect("Simple Office could not start");
}
