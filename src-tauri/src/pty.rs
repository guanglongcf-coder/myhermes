use std::sync::Mutex;
use tauri::AppHandle;

/// Disabled PTY manager
pub struct PtyManager {
    _dummy: Mutex<bool>,
}

impl PtyManager {
    pub fn new() -> Self {
        Self {
            _dummy: Mutex::new(false),
        }
    }

    pub fn is_running(&self) -> bool {
        false
    }

    pub fn spawn(&mut self, _app: AppHandle, _hermes_path: Option<String>) -> Result<(), String> {
        println!("PTY spawn requested - disabled, use chat instead");
        Ok(())
    }

    pub fn write(&mut self, _data: String) -> Result<(), String> {
        Err("PTY disabled".to_string())
    }

    pub fn resize(&mut self, _cols: u16, _rows: u16) -> Result<(), String> {
        Ok(())
    }

    pub fn kill(&mut self) -> Result<(), String> {
        Ok(())
    }
}
