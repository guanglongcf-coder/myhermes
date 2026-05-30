// use std::process::{Command, Stdio};

/// Always return false - no detection at all
pub fn is_hermes_running() -> bool {
    false
}

/// Start hermes gateway - disabled completely
pub fn start_hermes_gateway() -> Result<String, String> {
    println!("Gateway start called - COMPLETELY DISABLED");
    Ok("Disabled".to_string())
}

/// Stop hermes gateway - disabled
pub fn stop_hermes_gateway() -> Result<(), String> {
    println!("Gateway stop called - DISABLED");
    Ok(())
}

/// Read hermes logs - minimal version
pub fn get_logs(_since_minutes: u32) -> Result<String, String> {
    Ok("Logs disabled for now".to_string())
}
