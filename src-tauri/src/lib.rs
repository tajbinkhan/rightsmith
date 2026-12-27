mod apps;
mod config;
mod finder;
mod macos;
mod suggest;

use serde::Serialize;
use std::{
    path::PathBuf,
    sync::{Mutex, MutexGuard},
};
use tauri::{Manager, State};

use apps::AppInfo;
use config::{Action, Config, MenuItem};
use finder::ExtensionStatus;

struct AppState {
    dir: PathBuf,
    apps: Mutex<Vec<AppInfo>>,
    config: Mutex<Config>,
}

#[derive(Serialize)]
struct Snapshot {
    apps: Vec<AppInfo>,
    config: Config,
    extension: ExtensionStatus,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl AppState {
    /// Applies a change and keeps it only if it could be saved.
    fn update(&self, change: impl FnOnce(&mut Config) -> Result<(), String>) -> Result<Config, String> {
        let mut current = lock(&self.config);
        let mut next = current.clone();
        change(&mut next)?;
        next.save(&self.dir).map_err(|e| format!("Couldn’t save your menu: {e}"))?;
        *current = next.clone();
        Ok(next)
    }
}

/// Scans the Mac for apps and returns everything the window shows.
#[tauri::command(async)]
fn scan(state: State<'_, AppState>) -> Result<Snapshot, String> {
    let apps = apps::scan(&apps::default_roots());
    *lock(&state.apps) = apps.clone();
    let mut config = lock(&state.config).clone();
    if config.refresh(&apps) {
        config = state.update(|c| {
            c.refresh(&apps);
            Ok(())
        })?;
    }
    Ok(Snapshot { apps, config, extension: finder::status() })
}

#[tauri::command(async)]
fn add_app(id: String, state: State<'_, AppState>) -> Result<Config, String> {
    let item = lock(&state.apps)
        .iter()
        .find(|app| app.id == id)
        .map(MenuItem::for_app)
        .ok_or("That app is no longer installed.")?;
    state.update(|config| {
        config.add(item);
        Ok(())
    })
}

#[tauri::command(async)]
fn add_action(action: Action, state: State<'_, AppState>) -> Result<Config, String> {
    let item = MenuItem::for_action(action).ok_or("Unknown action.")?;
    state.update(|config| {
        config.add(item);
        Ok(())
    })
}

#[tauri::command(async)]
fn save_config(config: Config, state: State<'_, AppState>) -> Result<Config, String> {
    state.update(|current| {
        *current = config;
        current.validate()
    })
}

/// The ids of items that would show for a file with this extension.
#[tauri::command(async)]
fn items_for_file(extension: String, state: State<'_, AppState>) -> Vec<String> {
    lock(&state.config)
        .items
        .iter()
        .filter(|item| item.contexts.files)
        .filter(|item| !item.only_matching || macos::opens_extension(item, &extension))
        .map(|item| item.id.clone())
        .collect()
}

#[tauri::command(async)]
fn app_icon(id: String, state: State<'_, AppState>) -> Option<String> {
    let path = lock(&state.apps).iter().find(|app| app.id == id)?.path.clone();
    macos::icon_data_url(&path, 64.0)
}

#[tauri::command(async)]
fn extension_status() -> ExtensionStatus {
    finder::status()
}

#[tauri::command(async)]
fn enable_extension() -> Result<ExtensionStatus, String> {
    finder::enable()
}

#[tauri::command(async)]
fn open_extension_settings() -> Result<(), String> {
    finder::open_settings()
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_config_dir()?;
            let config = Config::load(&dir);
            app.manage(AppState { dir, apps: Mutex::default(), config: Mutex::new(config) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            scan,
            add_app,
            add_action,
            save_config,
            items_for_file,
            app_icon,
            extension_status,
            enable_extension,
            open_extension_settings
        ])
        .run(tauri::generate_context!())
        .expect("Rightsmith could not start");
}
