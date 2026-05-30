mod pty;
mod config;
mod installer;
mod process;
mod tray;
mod chat;

use tauri::Manager;
use tauri::Emitter;
use std::sync::Mutex;
use std::sync::Arc;

/// Global app state shared across Tauri commands
pub struct AppState {
    pub pty_manager: Arc<Mutex<pty::PtyManager>>,
    pub chat_manager: Arc<Mutex<chat::ChatManager>>,
    pub hermes_path: Mutex<Option<String>>,
    pub is_installed: Mutex<bool>,
}

#[tauri::command]
fn get_hermes_status(state: tauri::State<AppState>) -> Result<serde_json::Value, String> {
    let is_installed = *state.is_installed.lock().map_err(|e| e.to_string())?;
    let hermes_path = state.hermes_path.lock().map_err(|e| e.to_string())?.clone();
    let pty_running = state.pty_manager.lock().map_err(|e| e.to_string())?.is_running();

    // Use cache for better performance
    let running = process::is_hermes_running();

    Ok(serde_json::json!({
        "installed": is_installed,
        "hermes_path": hermes_path,
        "pty_running": pty_running,
        "gateway_running": running,
        "version": config::get_hermes_version(),
    }))
}

#[tauri::command]
fn get_hermes_config() -> Result<serde_json::Value, String> {
    config::load_hermes_config().map_err(|e| e.to_string())
}

#[tauri::command]
fn save_hermes_config(config_data: serde_json::Value) -> Result<(), String> {
    config::write_hermes_config(config_data).map_err(|e| e.to_string())
}

#[tauri::command]
fn start_terminal(app: tauri::AppHandle, state: tauri::State<AppState>) -> Result<(), String> {
    let mut pty_mgr = state.pty_manager.lock().map_err(|e| e.to_string())?;
    let hermes_path = state.hermes_path.lock().map_err(|e| e.to_string())?.clone();
    pty_mgr.spawn(app, hermes_path).map_err(|e| e.to_string())
}

#[tauri::command]
fn write_terminal(state: tauri::State<AppState>, data: String) -> Result<(), String> {
    let mut pty_mgr = state.pty_manager.lock().map_err(|e| e.to_string())?;
    pty_mgr.write(data).map_err(|e| e.to_string())
}

#[tauri::command]
fn resize_terminal(state: tauri::State<AppState>, cols: u16, rows: u16) -> Result<(), String> {
    let mut pty_mgr = state.pty_manager.lock().map_err(|e| e.to_string())?;
    pty_mgr.resize(cols, rows).map_err(|e| e.to_string())
}

#[tauri::command]
fn kill_terminal(state: tauri::State<AppState>) -> Result<(), String> {
    let mut pty_mgr = state.pty_manager.lock().map_err(|e| e.to_string())?;
    pty_mgr.kill().map_err(|e| e.to_string())
}

#[tauri::command]
fn start_gateway() -> Result<String, String> {
    process::start_hermes_gateway().map_err(|e| e.to_string())
}

#[tauri::command]
fn stop_gateway() -> Result<(), String> {
    process::stop_hermes_gateway().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_logs(since_minutes: Option<u32>) -> Result<String, String> {
    process::get_logs(since_minutes.unwrap_or(30)).map_err(|e| e.to_string())
}

#[tauri::command]
async fn run_install_stage(stage: String, app: tauri::AppHandle) -> Result<String, String> {
    installer::run_stage(&stage, app).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn run_full_install(app: tauri::AppHandle) -> Result<String, String> {
    installer::run_full_install(app).await.map_err(|e| e.to_string())
}

#[tauri::command]
fn check_installation_status() -> Result<serde_json::Value, String> {
    Ok(installer::check_installation_status())
}

#[tauri::command]
fn get_installer_manifest() -> Result<serde_json::Value, String> {
    installer::get_manifest().map_err(|e| e.to_string())
}

#[tauri::command]
fn detect_system() -> Result<serde_json::Value, String> {
    let has_python = which::which("python").is_ok() || which::which("python3").is_ok();
    let has_git = which::which("git").is_ok();
    let has_node = which::which("node").is_ok();
    let has_uv = which::which("uv").is_ok();
    
    // Enhanced hermes detection
    let hermes_path = config::find_hermes();
    let hermes_installed = config::is_hermes_installed();
    let hermes_home = config::get_hermes_home();
    let hermes_version = config::get_hermes_version();

    Ok(serde_json::json!({
        "has_python": has_python,
        "has_git": has_git,
        "has_node": has_node,
        "has_uv": has_uv,
        "hermes_installed": hermes_installed,
        "hermes_path": hermes_path,
        "hermes_home": hermes_home,
        "hermes_version": hermes_version,
        "os": "windows",
        "appdata": config::get_local_appdata(),
    }))
}

// Chat commands
#[tauri::command]
fn is_chat_running(state: tauri::State<AppState>) -> Result<bool, String> {
    let chat_mgr = state.chat_manager.lock().map_err(|e| e.to_string())?;
    Ok(chat_mgr.is_running())
}

#[tauri::command]
fn start_chat(app: tauri::AppHandle, state: tauri::State<AppState>) -> Result<(), String> {
    let mut chat_mgr = state.chat_manager.lock().map_err(|e| e.to_string())?;
    let hermes_path = state.hermes_path.lock().map_err(|e| e.to_string())?.clone();
    chat_mgr.start(app, hermes_path).map_err(|e| e.to_string())
}

#[tauri::command]
async fn send_chat_message(app: tauri::AppHandle, _state: tauri::State<'_, AppState>, message: String) -> Result<(), String> {
    // Get hermes path first (no lock held across await)
    let local_appdata = crate::config::get_local_appdata();
    let hermes_agent_dir = format!("{}\\hermes\\hermes-agent", local_appdata);
    let hermes_exe = format!("{}\\venv\\Scripts\\hermes.exe", hermes_agent_dir);

    if !std::path::Path::new(&hermes_exe).exists() {
        let err = format!("Hermes not found at: {}. Please check installation.", hermes_exe);
        println!("ERROR: {}", err);
        return Err(err);
    }

    println!("Sending message: {}", message);
    println!("Executing: {} -z \"{}\"", hermes_exe, message);

    // Use tokio::process to avoid blocking
    let output = tokio::process::Command::new(&hermes_exe)
        .args(&["-z", &message])
        .current_dir(&hermes_agent_dir)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .creation_flags(0x08000000) // CREATE_NO_WINDOW
        .output()
        .await
        .map_err(|e| {
            let err = format!("Failed to execute hermes: {}", e);
            println!("ERROR: {}", err);
            err
        })?;

    let stdout_str = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr_str = String::from_utf8_lossy(&output.stderr).to_string();

    println!("Hermes stdout: {}", stdout_str);
    if !stderr_str.trim().is_empty() {
        println!("Hermes stderr: {}", stderr_str);
    }

    if !stdout_str.trim().is_empty() {
        let _ = app.emit("chat-output", stdout_str.trim().to_string());
    } else {
        let _ = app.emit("chat-output", "No response from Hermes".to_string());
    }

    Ok(())
}

#[tauri::command]
fn stop_chat(state: tauri::State<AppState>) -> Result<(), String> {
    let mut chat_mgr = state.chat_manager.lock().map_err(|e| e.to_string())?;
    chat_mgr.stop().map_err(|e| e.to_string())
}

pub fn run() {
    env_logger::init();

    let pty_mgr = Arc::new(Mutex::new(pty::PtyManager::new()));
    let chat_mgr = Arc::new(Mutex::new(chat::ChatManager::new()));

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(AppState {
            pty_manager: pty_mgr,
            chat_manager: chat_mgr,
            hermes_path: Mutex::new(None),
            is_installed: Mutex::new(config::is_hermes_installed()),
        })
        .setup(|app| {
            // Check if hermes is installed and set state
            let state = app.state::<AppState>();
            {
                let mut installed = state.is_installed.lock().unwrap();
                *installed = config::is_hermes_installed();
            }
            {
                let mut path = state.hermes_path.lock().unwrap();
                *path = config::find_hermes();
            }

            // Setup system tray
            tray::setup_tray(app.handle())?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_hermes_status,
            get_hermes_config,
            save_hermes_config,
            start_terminal,
            write_terminal,
            resize_terminal,
            kill_terminal,
            start_gateway,
            stop_gateway,
            get_logs,
            run_install_stage,
            run_full_install,
            check_installation_status,
            get_installer_manifest,
            detect_system,
            is_chat_running,
            start_chat,
            send_chat_message,
            stop_chat,
        ])
        .run(tauri::generate_context!())
        .expect("error while running myhermes");
}
