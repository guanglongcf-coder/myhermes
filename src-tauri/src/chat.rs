use std::process::{Command, Stdio};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter};

pub struct ChatManager {
    active: Mutex<bool>,
}

impl ChatManager {
    pub fn new() -> Self {
        Self {
            active: Mutex::new(false),
        }
    }

    pub fn is_running(&self) -> bool {
        *self.active.lock().unwrap()
    }

    pub fn start(&mut self, _app: AppHandle, _hermes_path: Option<String>) -> Result<(), String> {
        let local_appdata = crate::config::get_local_appdata();
        let hermes_agent_dir = format!("{}\\hermes\\hermes-agent", local_appdata);
        let hermes_exe = format!("{}\\venv\\Scripts\\hermes.exe", hermes_agent_dir);

        if !std::path::Path::new(&hermes_exe).exists() {
            return Err(format!("Hermes not found at: {}", hermes_exe));
        }

        println!("Chat started - Hermes ready at: {}", hermes_exe);
        *self.active.lock().unwrap() = true;
        Ok(())
    }

    pub async fn send_message_async(&mut self, app: AppHandle, message: String) -> Result<(), String> {
        println!("Sending message: {}", message);

        let local_appdata = crate::config::get_local_appdata();
        let hermes_agent_dir = format!("{}\\hermes\\hermes-agent", local_appdata);
        let hermes_exe = format!("{}\\venv\\Scripts\\hermes.exe", hermes_agent_dir);

        if !std::path::Path::new(&hermes_exe).exists() {
            let err = format!("Hermes not found at: {}. Please check installation.", hermes_exe);
            println!("ERROR: {}", err);
            return Err(err);
        }

        println!("Executing: {} -z \"{}\"", hermes_exe, message);

        let mut command = Command::new(&hermes_exe);
        command
            .args(&["-z", &message])
            .current_dir(&hermes_agent_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }

        let output = tokio::task::spawn_blocking(move || command.output()).await
            .map_err(|e| format!("Failed to spawn task: {}", e))?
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

    pub fn send_message(&mut self, app: AppHandle, message: String) -> Result<(), String> {
        println!("Sending message: {}", message);

        let local_appdata = crate::config::get_local_appdata();
        let hermes_agent_dir = format!("{}\\hermes\\hermes-agent", local_appdata);
        let hermes_exe = format!("{}\\venv\\Scripts\\hermes.exe", hermes_agent_dir);

        if !std::path::Path::new(&hermes_exe).exists() {
            let err = format!("Hermes not found at: {}. Please check installation.", hermes_exe);
            println!("ERROR: {}", err);
            return Err(err);
        }

        println!("Executing: {} -z \"{}\"", hermes_exe, message);

        let mut command = Command::new(&hermes_exe);
        command
            .args(&["-z", &message])
            .current_dir(&hermes_agent_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }

        let output = command.output().map_err(|e| {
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

    pub fn stop(&mut self) -> Result<(), String> {
        println!("Stopping chat");
        *self.active.lock().unwrap() = false;
        Ok(())
    }
}

impl Drop for ChatManager {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
