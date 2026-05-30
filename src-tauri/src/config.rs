use serde_json;
use std::fs;

/// Resolve %LOCALAPPDATA%
pub fn get_local_appdata() -> String {
    std::env::var("LOCALAPPDATA").unwrap_or_else(|_| {
        let home = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\Default".into());
        format!("{}\\AppData\\Local", home)
    })
}

/// Get hermes home path (~/.hermes or %LOCALAPPDATA%/hermes)
pub fn get_hermes_home() -> String {
    if let Ok(h) = std::env::var("HERMES_HOME") {
        return h;
    }
    format!("{}\\hermes", get_local_appdata())
}

/// Search for hermes executable in common locations
pub fn find_hermes() -> Option<String> {
    if let Ok(path) = which::which("hermes") {
        return Some(path.to_string_lossy().to_string());
    }

    let candidates = get_common_hermes_paths();
    
    for candidate in candidates {
        if std::path::Path::new(&candidate).exists() {
            return Some(candidate);
        }
    }

    if let Some(repo_path) = find_hermes_repo() {
        let venv_path = format!("{}\\venv", repo_path);
        if std::path::Path::new(&venv_path).exists() {
            let hermes_bat = format!("{}\\Scripts\\hermes.bat", venv_path);
            let hermes_py = format!("{}\\Scripts\\hermes.py", venv_path);
            if std::path::Path::new(&hermes_bat).exists() {
                return Some(hermes_bat);
            }
            if std::path::Path::new(&hermes_py).exists() {
                return Some(hermes_py);
            }
            return Some(venv_path);
        }
    }

    None
}

/// Find hermes repository directory (extracted source code)
pub fn find_hermes_repo() -> Option<String> {
    let local_appdata = get_local_appdata();
    let userprofile = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\Default".into());
    
    let candidates = vec![
        format!("{}\\hermes\\hermes-agent", local_appdata),
        format!("{}\\hermes-agent", local_appdata),
        format!("{}\\git\\hermes-agent", local_appdata),
        format!("{}\\hermes", local_appdata),
        format!("{}\\.hermes", userprofile),
        format!("{}\\hermes", userprofile),
        format!("{}\\hermes-agent", userprofile),
        format!("{}\\git\\hermes-agent", userprofile),
        format!("{}\\Projects\\hermes-agent", userprofile),
        format!("{}\\code\\hermes-agent", userprofile),
        "C:\\Program Files\\hermes".to_string(),
        "C:\\Program Files\\hermes-agent".to_string(),
        "C:\\Program Files (x86)\\hermes".to_string(),
        "C:\\Program Files (x86)\\hermes-agent".to_string(),
        format!("{}\\AppData\\Roaming\\hermes", userprofile),
        format!("{}\\AppData\\Roaming\\hermes-agent", userprofile),
    ];
    
    for candidate in candidates {
        if std::path::Path::new(&candidate).exists() {
            let key_files = ["pyproject.toml", "cli.py", "hermes_cli", "setup.py", "README.md"];
            let has_key_files = key_files.iter().any(|f| {
                std::path::Path::new(&format!("{}\\{}", candidate, f)).exists()
            });
            if has_key_files {
                return Some(candidate);
            }
            let has_hermes_dirs = ["hermes_cli", "hermes_server", "scripts"].iter().any(|d| {
                std::path::Path::new(&format!("{}\\{}", candidate, d)).is_dir()
            });
            if has_hermes_dirs {
                return Some(candidate);
            }
        }
    }
    
    None
}

/// Get common hermes installation paths to search
pub fn get_common_hermes_paths() -> Vec<String> {
    let local_appdata = get_local_appdata();
    let userprofile = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\Default".into());
    
    vec![
        format!("{}\\hermes\\hermes-agent\\venv\\Scripts\\hermes.exe", local_appdata),
        format!("{}\\hermes\\venv\\Scripts\\hermes.exe", local_appdata),
        format!("{}\\hermes\\bin\\hermes.exe", local_appdata),
        format!("{}\\hermes-agent\\venv\\Scripts\\hermes.exe", local_appdata),
        format!("{}\\.hermes\\venv\\Scripts\\hermes.exe", userprofile),
        format!("{}\\hermes\\venv\\Scripts\\hermes.exe", userprofile),
        "C:\\Program Files\\hermes\\hermes.exe".to_string(),
        "C:\\Program Files (x86)\\hermes\\hermes.exe".to_string(),
        format!("{}\\git\\hermes-agent\\venv\\Scripts\\hermes.exe", local_appdata),
        format!("{}\\Projects\\hermes-agent\\venv\\Scripts\\hermes.exe", userprofile),
        format!("{}\\hermes\\hermes-agent\\venv\\Scripts\\hermes.cmd", local_appdata),
        format!("{}\\hermes\\venv\\Scripts\\hermes.cmd", local_appdata),
    ]
}

/// Check if hermes is installed on the system (fully functional)
pub fn is_hermes_installed() -> bool {
    for candidate in get_common_hermes_paths() {
        if std::path::Path::new(&candidate).exists() {
            return true;
        }
    }

    if let Some(repo_path) = find_hermes_repo() {
        let venv_python = format!("{}\\venv\\Scripts\\python.exe", repo_path);
        if std::path::Path::new(&venv_python).exists() {
            let venv_path = format!("{}\\venv", repo_path);
            let hermes_exe = format!("{}\\Scripts\\hermes.exe", venv_path);
            let hermes_bat = format!("{}\\Scripts\\hermes.bat", venv_path);
            let hermes_py = format!("{}\\Scripts\\hermes.py", venv_path);
            
            if std::path::Path::new(&hermes_exe).exists() 
                || std::path::Path::new(&hermes_bat).exists()
                || std::path::Path::new(&hermes_py).exists()
                || std::path::Path::new(&format!("{}\\bootstrap.py", repo_path)).exists()
            {
                return true;
            }
        }
    }

    false
}

/// Get hermes version (SAFE - NO PROCESS CALLS!)
pub fn get_hermes_version() -> String {
    if let Some(repo_path) = find_hermes_repo() {
        let pyproject_path = format!("{}\\pyproject.toml", repo_path);
        if std::path::Path::new(&pyproject_path).exists() {
            if let Ok(content) = std::fs::read_to_string(&pyproject_path) {
                for line in content.lines() {
                    let trimmed = line.trim();
                    if trimmed.starts_with("version") && trimmed.contains('=') {
                        if let Some(version_start) = trimmed.find('\"') {
                            if let Some(version_end) = trimmed[version_start+1..].find('\"') {
                                let version = &trimmed[version_start+1..version_start+1+version_end];
                                if !version.is_empty() {
                                    return version.to_string();
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if find_hermes_repo().is_some() {
        return "Repo extracted".to_string();
    }

    "Not installed".into()
}

/// Provider to env variable mapping
fn get_provider_env_key(provider: &str) -> Option<String> {
    let provider_lower = provider.to_lowercase();
    match provider_lower.as_str() {
        "deepseek" => Some("DEEPSEEK_API_KEY".to_string()),
        "openai" => Some("OPENAI_API_KEY".to_string()),
        "anthropic" => Some("ANTHROPIC_API_KEY".to_string()),
        "openrouter" => Some("OPENROUTER_API_KEY".to_string()),
        "google" | "gemini" => Some("GOOGLE_API_KEY".to_string()),
        "novita" => Some("NOVITA_API_KEY".to_string()),
        "ollama" => Some("OLLAMA_API_KEY".to_string()),
        "glm" | "z.ai" => Some("GLM_API_KEY".to_string()),
        "kimi" | "moonshot" => Some("KIMI_API_KEY".to_string()),
        "arcee" | "arceeai" => Some("ARCEEAI_API_KEY".to_string()),
        "minimax" => Some("MINIMAX_API_KEY".to_string()),
        "opencode" => Some("OPENCODE_ZEN_API_KEY".to_string()),
        "huggingface" | "hf" => Some("HF_TOKEN".to_string()),
        "xiaomi" | "mimo" => Some("XIAOMI_API_KEY".to_string()),
        _ => None,
    }
}

/// Update .env file with API key for specific provider
fn update_env_file(provider: &str, api_key: &str) -> Result<(), String> {
    let env_key = get_provider_env_key(provider)
        .ok_or_else(|| format!("Unknown provider: {}", provider))?;
    
    let env_path = format!("{}\\.env", get_hermes_home());
    let path = std::path::Path::new(&env_path);

    let content = if path.exists() {
        fs::read_to_string(path)
            .map_err(|e| format!("Failed to read .env: {}", e))?
    } else {
        String::new()
    };

    let lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();
    let mut found = false;
    let mut updated_lines: Vec<String> = Vec::new();

    for line in lines.iter() {
        let trimmed = line.trim();
        if trimmed.starts_with(&env_key) && trimmed.contains('=') {
            updated_lines.push(format!("{}={}", env_key, api_key));
            found = true;
        } else {
            updated_lines.push(line.clone());
        }
    }

    if !found {
        updated_lines.push(format!("{}={}", env_key, api_key));
    }

    let new_content = updated_lines.join("\n");
    fs::write(path, new_content)
        .map_err(|e| format!("Failed to write .env: {}", e))?;

    println!("Updated .env: {}={} for provider {}", env_key, api_key, provider);
    Ok(())
}

/// Load and parse hermes config.yaml
pub fn load_hermes_config() -> Result<serde_json::Value, String> {
    let config_path = format!("{}\\config.yaml", get_hermes_home());
    let path = std::path::Path::new(&config_path);

    if !path.exists() {
        return Ok(serde_json::json!({
            "note": "config.yaml not found",
            "path": config_path,
            "hermes_home": get_hermes_home(),
        }));
    }

    let content = fs::read_to_string(path)
        .map_err(|e| format!("Failed to read config: {}", e))?;

    let value: serde_json::Value = serde_yaml::from_str(&content)
        .map_err(|e| format!("Failed to parse config: {}", e))?;

    Ok(value)
}

/// Write config back to hermes config.yaml AND update .env with API key
pub fn write_hermes_config(config: serde_json::Value) -> Result<(), String> {
    let config_path = format!("{}\\config.yaml", get_hermes_home());
    let path = std::path::Path::new(&config_path);

    let yaml_str = serde_yaml::to_string(&config)
        .map_err(|e| format!("Failed to serialize config: {}", e))?;

    fs::write(path, &yaml_str)
        .map_err(|e| format!("Failed to write config: {}", e))?;

    if let Some(model) = config.get("model") {
        if let Some(provider) = model.get("provider").and_then(|p| p.as_str()) {
            if let Some(api_key) = model.get("api_key").and_then(|k| k.as_str()) {
                if !api_key.is_empty() && !api_key.starts_with("sk-placeholder") {
                    update_env_file(provider, api_key)?;
                }
            }
        }
    }

    Ok(())
}

#[allow(dead_code)]
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct HermesConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<AgentConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terminal: Option<TerminalConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<DisplayConfig>,
    #[serde(flatten)]
    pub extra: serde_json::Value,
}

#[allow(dead_code)]
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct ModelConfig {
    pub default: Option<String>,
    pub provider: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_length: Option<u32>,
}

#[allow(dead_code)]
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct AgentConfig {
    pub max_turns: Option<u32>,
    pub tool_use_enforcement: Option<bool>,
}

#[allow(dead_code)]
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct TerminalConfig {
    pub backend: Option<String>,
    pub timeout: Option<u32>,
}

#[allow(dead_code)]
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct DisplayConfig {
    pub skin: Option<String>,
    pub tool_progress: Option<bool>,
    pub show_reasoning: Option<bool>,
}

/// Read .env file
#[allow(dead_code)]
pub fn load_env_file() -> Result<Vec<(String, String)>, String> {
    let env_path = format!("{}\\.env", get_hermes_home());
    let path = std::path::Path::new(&env_path);

    if !path.exists() {
        return Ok(vec![]);
    }

    let content = fs::read_to_string(path)
        .map_err(|e| format!("Failed to read .env: {}", e))?;

    let mut vars = Vec::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(eq_pos) = line.find('=') {
            let key = line[..eq_pos].trim().to_string();
            let val = line[eq_pos + 1..].trim().to_string();
            vars.push((key, val));
        }
    }

    Ok(vars)
}