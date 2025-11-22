use tauri::{Manager, State};
use std::sync::Mutex;

mod finder;
mod monitor;
mod pios;
mod office;
mod auth;
mod filesystem;

use finder::Finder;
use monitor::SystemMonitor;
use pios::PiOSSystem;
use office::OfficeSuite;
use auth::AuthManager;
use filesystem::FileSystemManager;

#[derive(Clone, serde::Serialize)]
struct Payload {
    args: Vec<String>,
    cwd: String,
}

struct AppState {
    finder: Mutex<Finder>,
    monitor: Mutex<SystemMonitor>,
    pios: Mutex<PiOSSystem>,
    office: Mutex<OfficeSuite>,
    auth: Mutex<AuthManager>,
    filesystem: Mutex<FileSystemManager>,
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! Welcome to Bing365 - MS 365 Alternative with piOS v1.35.3", name)
}

#[tauri::command]
fn get_system_info(state: State<AppState>) -> Result<std::collections::HashMap<String, String>, String> {
    let pios = state.pios.lock().unwrap();
    Ok(pios.get_system_info())
}

#[tauri::command]
fn get_system_metrics(state: State<AppState>) -> Result<monitor::SystemMetrics, String> {
    let monitor = state.monitor.lock().unwrap();
    monitor.get_current_metrics().map_err(|e| e.to_string())
}

#[tauri::command]
fn browse_directory(path: String, state: State<AppState>) -> Result<finder::FinderState, String> {
    let mut finder = state.finder.lock().unwrap();
    finder.navigate_to(&path).map_err(|e| e.to_string())?;
    Ok(finder.get_state().clone())
}

#[tauri::command]
fn login_user(credentials: auth::LoginCredentials, state: State<AppState>) -> Result<auth::LoginResult, String> {
    let mut auth = state.auth.lock().unwrap();
    auth.login(credentials).map_err(|e| e.to_string())
}

#[tauri::command]
fn create_document(template_id: String, state: State<AppState>) -> Result<String, String> {
    let mut office = state.office.lock().unwrap();
    office.create_document(&template_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn check_for_updates(state: State<AppState>) -> Result<Vec<pios::SystemUpdate>, String> {
    let mut pios = state.pios.lock().unwrap();
    pios.check_for_updates().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_recent_files(state: State<AppState>) -> Result<Vec<filesystem::FileReference>, String> {
    let filesystem = state.filesystem.lock().unwrap();
    Ok(filesystem.get_recent_files().clone())
}

#[tauri::command]
fn search_files(query: filesystem::SearchQuery, state: State<AppState>) -> Result<filesystem::SearchResult, String> {
    let filesystem = state.filesystem.lock().unwrap();
    filesystem.search_files(query).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_office_templates(state: State<AppState>) -> Result<Vec<office::Template>, String> {
    let office = state.office.lock().unwrap();
    Ok(office.templates.clone())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_state = AppState {
        finder: Mutex::new(Finder::new()),
        monitor: Mutex::new(SystemMonitor::new()),
        pios: Mutex::new(PiOSSystem::new()),
        office: Mutex::new(OfficeSuite::new()),
        auth: Mutex::new(AuthManager::new()),
        filesystem: Mutex::new(FileSystemManager::new()),
    };

    tauri::Builder::default()
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            greet,
            get_system_info,
            get_system_metrics,
            browse_directory,
            login_user,
            create_document,
            check_for_updates,
            get_recent_files,
            search_files,
            get_office_templates
        ])
        .setup(|app| {
            let window = app.get_webview_window("main").unwrap();
            window.set_title("Bing365 - Microsoft 365 Alternative with piOS v1.35.3")?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn main() {
    run();
}
