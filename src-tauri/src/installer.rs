use std::process::Command;
use std::path::{Path, PathBuf};
use tauri::Emitter;
use std::fs;

/// Resolve %LOCALAPPDATA%
fn get_local_appdata() -> String {
    std::env::var("LOCALAPPDATA").unwrap_or_else(|_| {
        let home = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\Default".into());
        format!("{}\\AppData\\Local", home)
    })
}

/// Manifest of install stages for the frontend wizard
pub fn get_manifest() -> Result<serde_json::Value, String> {
    Ok(serde_json::json!({
        "protocol_version": 1,
        "stages": [
            {
                "id": "python",
                "label": "安装 Python 3.11",
                "description": "Hermes 运行环境",
                "optional": false,
            },
            {
                "id": "uv",
                "label": "安装 uv 包管理器",
                "description": "快速 Python 包管理工具",
                "optional": false,
            },
            {
                "id": "git",
                "label": "安装 Git",
                "description": "版本控制与仓库克隆",
                "optional": false,
            },
            {
                "id": "node",
                "label": "安装 Node.js",
                "description": "Web UI 构建工具链",
                "optional": false,
            },
            {
                "id": "extract",
                "label": "释放 Hermes 仓库",
                "description": "解压 Hermes 源代码",
                "optional": false,
            },
            {
                "id": "venv",
                "label": "创建虚拟环境",
                "description": "隔离 Python 依赖",
                "optional": false,
            },
            {
                "id": "deps",
                "label": "安装 Python 依赖",
                "description": "安装所有 Python 包（可能需要几分钟）",
                "optional": false,
            },
            {
                "id": "path",
                "label": "配置环境变量",
                "description": "将 hermes 添加到 PATH",
                "optional": false,
            },
            {
                "id": "config",
                "label": "生成默认配置",
                "description": "创建 config.yaml 和 .env",
                "optional": false,
            },
            {
                "id": "platform",
                "label": "安装平台 SDK",
                "description": "Playwright 浏览器等",
                "optional": true,
            },
        ],
    }))
}

/// Get the bundled resources directory (where installer exe is located)
fn get_bundled_dir() -> String {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| "C:\\Program Files\\MyHermes".to_string());
    
    // Check for resources in multiple possible locations
    // 1. Tauri bundle format: <exe_dir>/resources
    let resources_dir = format!("{}\\resources", exe_dir);
    if Path::new(&resources_dir).exists() {
        return resources_dir;
    }
    
    // 2. Development mode: <project_dir>/src-tauri/resources
    let project_resources = format!("{}\\..\\..\\src-tauri\\resources", exe_dir);
    if Path::new(&project_resources).exists() {
        return project_resources;
    }
    
    // 3. Fallback to project root (only for development)
    let fallback_resources = "D:\\myhermes\\src-tauri\\resources";
    if Path::new(fallback_resources).exists() {
        return fallback_resources.to_string();
    }
    
    exe_dir
}

/// Check if hermes needs setup (repo extracted but not fully installed)
pub fn needs_setup() -> bool {
    let appdata = get_local_appdata();
    
    // First check official install path: %LOCALAPPDATA%\hermes\hermes-agent
    let official_agent_dir = format!("{}\\hermes\\hermes-agent", appdata);
    let official_venv_dir = format!("{}\\venv", official_agent_dir);
    
    if std::path::Path::new(&official_agent_dir).exists() {
        // Check if we have source files
        let has_source = std::path::Path::new(&format!("{}\\pyproject.toml", official_agent_dir)).exists()
            || std::path::Path::new(&format!("{}\\cli.py", official_agent_dir)).exists();
        
        if has_source {
            // Check if venv is created and has python
            if std::path::Path::new(&official_venv_dir).exists() {
                let venv_python = format!("{}\\Scripts\\python.exe", official_venv_dir);
                if std::path::Path::new(&venv_python).exists() {
                    return false; // Already fully set up
                }
            }
            return true; // Need to set up venv
        }
    }
    
    // Fallback to old path: %LOCALAPPDATA%\myhermes
    let repo_dir = format!("{}\\myhermes", appdata);
    let agent_dir = format!("{}\\myhermes\\hermes-agent", appdata);
    
    let check_dir = if std::path::Path::new(&agent_dir).exists() {
        agent_dir.clone()
    } else {
        repo_dir.clone()
    };
    
    if std::path::Path::new(&check_dir).exists() {
        // Check if we have source files
        let has_source = std::path::Path::new(&format!("{}\\requirements.txt", check_dir)).exists()
            || std::path::Path::new(&format!("{}\\server.py", check_dir)).exists()
            || std::path::Path::new(&format!("{}\\bootstrap.py", check_dir)).exists()
            || std::path::Path::new(&format!("{}\\pyproject.toml", check_dir)).exists();
        
        if has_source {
            // Check if venv is created (check both repo_dir/venv and agent_dir/venv)
            let venv_paths = [
                format!("{}\\venv", repo_dir),
                format!("{}\\venv", agent_dir),
            ];
            
            let mut has_venv = false;
            let mut has_python = false;
            
            for venv_path in &venv_paths {
                if std::path::Path::new(venv_path).exists() {
                    has_venv = true;
                    let venv_python = format!("{}\\Scripts\\python.exe", venv_path);
                    if std::path::Path::new(&venv_python).exists() {
                        has_python = true;
                    }
                }
            }
            
            if !has_venv || !has_python {
                return true;
            }
        } else {
            // No source files found, needs setup
            return true;
        }
    } else {
        // Directory doesn't exist, needs setup
        return true;
    }
    false
}

/// Check installation status and return what needs to be done
pub fn check_installation_status() -> serde_json::Value {
    let appdata = get_local_appdata();
    
    // First check official install path: %LOCALAPPDATA%\hermes\hermes-agent
    let official_repo_dir = format!("{}\\hermes", appdata);
    let official_agent_dir = format!("{}\\hermes\\hermes-agent", appdata);
    let official_venv_dir = format!("{}\\venv", official_agent_dir);
    
    if std::path::Path::new(&official_agent_dir).exists() {
        let has_source = std::path::Path::new(&format!("{}\\pyproject.toml", official_agent_dir)).exists()
            || std::path::Path::new(&format!("{}\\cli.py", official_agent_dir)).exists();
        let has_venv = std::path::Path::new(&official_venv_dir).exists();
        let has_python = std::path::Path::new(&format!("{}\\Scripts\\python.exe", official_venv_dir)).exists();
        
        let has_hermes_exe = std::path::Path::new(&format!("{}\\Scripts\\hermes.exe", official_venv_dir)).exists();
        let has_hermes_bat = std::path::Path::new(&format!("{}\\Scripts\\hermes.bat", official_venv_dir)).exists();
        let has_hermes_py = std::path::Path::new(&format!("{}\\Scripts\\hermes.py", official_venv_dir)).exists();
        
        return serde_json::json!({
            "has_repo": true,
            "has_source": has_source,
            "has_venv": has_venv,
            "has_python": has_python,
            "has_hermes_exe": has_hermes_exe,
            "has_hermes_bat": has_hermes_bat,
            "has_hermes_py": has_hermes_py,
            "needs_setup": needs_setup(),
            "repo_dir": official_repo_dir,
            "check_dir": official_agent_dir,
        });
    }
    
    // Fallback to old path: %LOCALAPPDATA%\myhermes
    let repo_dir = format!("{}\\myhermes", appdata);
    let agent_dir = format!("{}\\myhermes\\hermes-agent", appdata);
    
    let check_dir = if std::path::Path::new(&agent_dir).exists() {
        agent_dir
    } else {
        repo_dir.clone()
    };
    
    let has_repo = std::path::Path::new(&repo_dir).exists();
    let has_source = std::path::Path::new(&check_dir).exists() && (
        std::path::Path::new(&format!("{}\\requirements.txt", check_dir)).exists() ||
        std::path::Path::new(&format!("{}\\server.py", check_dir)).exists() ||
        std::path::Path::new(&format!("{}\\bootstrap.py", check_dir)).exists() ||
        std::path::Path::new(&format!("{}\\pyproject.toml", check_dir)).exists()
    );
    let has_venv = std::path::Path::new(&format!("{}\\venv", repo_dir)).exists();
    let has_python = std::path::Path::new(&format!("{}\\venv\\Scripts\\python.exe", repo_dir)).exists();
    
    let has_hermes_exe = std::path::Path::new(&format!("{}\\venv\\Scripts\\hermes.exe", repo_dir)).exists();
    let has_hermes_bat = std::path::Path::new(&format!("{}\\venv\\Scripts\\hermes.bat", repo_dir)).exists();
    let has_hermes_py = std::path::Path::new(&format!("{}\\venv\\Scripts\\hermes.py", repo_dir)).exists();
    
    serde_json::json!({
        "has_repo": has_repo,
        "has_source": has_source,
        "has_venv": has_venv,
        "has_python": has_python,
        "has_hermes_exe": has_hermes_exe,
        "has_hermes_bat": has_hermes_bat,
        "has_hermes_py": has_hermes_py,
        "needs_setup": needs_setup(),
        "repo_dir": repo_dir,
        "check_dir": check_dir,
    })
}

/// Run all install stages automatically
pub async fn run_full_install(app: tauri::AppHandle) -> Result<String, String> {
    let stages = vec!["python", "uv", "git", "node", "extract", "venv", "deps", "path", "config"];
    
    for stage in stages {
        let result = run_stage(stage, app.clone()).await;
        if let Err(e) = result {
            return Err(format!("Stage {} failed: {}", stage, e));
        }
    }
    
    Ok("Installation completed successfully".to_string())
}

/// Get the actual repo directory (checks for hermes-agent/hermes-agent-main subdirectory)
fn get_actual_repo_dir(repo_dir: &str) -> String {
    // First check for official install at %LOCALAPPDATA%\hermes\hermes-agent
    let appdata = get_local_appdata();
    let official_hermes_dir = format!("{}\\hermes\\hermes-agent", appdata);
    if Path::new(&official_hermes_dir).exists() {
        let official_has_source = Path::new(&format!("{}\\requirements.txt", official_hermes_dir)).exists()
            || Path::new(&format!("{}\\pyproject.toml", official_hermes_dir)).exists()
            || Path::new(&format!("{}\\cli.py", official_hermes_dir)).exists();
        if official_has_source {
            return official_hermes_dir;
        }
    }
    
    // First check if main repo_dir has source files
    let main_has_source = Path::new(&format!("{}\\requirements.txt", repo_dir)).exists()
        || Path::new(&format!("{}\\pyproject.toml", repo_dir)).exists()
        || Path::new(&format!("{}\\cli.py", repo_dir)).exists();
    
    if main_has_source {
        return repo_dir.to_string();
    }
    
    // Then check hermes-agent subdirectory
    let agent_dir = format!("{}\\hermes-agent", repo_dir);
    if Path::new(&agent_dir).exists() {
        let agent_has_source = Path::new(&format!("{}\\requirements.txt", agent_dir)).exists()
            || Path::new(&format!("{}\\pyproject.toml", agent_dir)).exists()
            || Path::new(&format!("{}\\cli.py", agent_dir)).exists();
        if agent_has_source {
            return agent_dir;
        }
    }
    
    // Then check hermes-agent-main subdirectory (from GitHub download)
    let agent_main_dir = format!("{}\\hermes-agent-main", repo_dir);
    if Path::new(&agent_main_dir).exists() {
        let agent_main_has_source = Path::new(&format!("{}\\requirements.txt", agent_main_dir)).exists()
            || Path::new(&format!("{}\\pyproject.toml", agent_main_dir)).exists()
            || Path::new(&format!("{}\\cli.py", agent_main_dir)).exists();
        if agent_main_has_source {
            return agent_main_dir;
        }
    }
    
    repo_dir.to_string()
}

/// Run a single install stage. Emits progress events to the frontend.
pub async fn run_stage(stage: &str, app: tauri::AppHandle) -> Result<String, String> {
    // First check official install path: %LOCALAPPDATA%\hermes\hermes-agent
    let appdata = get_local_appdata();
    let official_repo_dir = format!("{}\\hermes", appdata);
    let official_agent_dir = format!("{}\\hermes\\hermes-agent", appdata);
    
    let (repo_dir, actual_repo_dir) = if std::path::Path::new(&official_agent_dir).exists() {
        // Use official install path
        (official_repo_dir.clone(), official_agent_dir.clone())
    } else {
        // Fallback to old path: %LOCALAPPDATA%\myhermes
        let old_repo_dir = format!("{}\\myhermes", appdata);
        (old_repo_dir.clone(), get_actual_repo_dir(&old_repo_dir))
    };

    let _ = app.emit("install-progress", serde_json::json!({
        "stage": stage,
        "progress": 0,
        "message": format!("正在执行: {}...", stage_label(stage)),
    }));

    let result = match stage {
        "python" => install_python(&app).await,
        "uv" => install_uv(&app).await,
        "git" => install_git(&app).await,
        "node" => install_node(&app).await,
        "extract" => extract_hermes(&repo_dir, &app).await,
        "venv" => create_venv(&repo_dir, &actual_repo_dir).await,
        "deps" => install_deps(&repo_dir, &actual_repo_dir, &app).await,
        "path" => setup_path(&repo_dir).await,
        "config" => generate_config(&repo_dir, &actual_repo_dir).await,
        "platform" => install_platform_sdks(&actual_repo_dir).await,
        _ => Err(format!("Unknown stage: {}", stage)),
    };

    let _ = app.emit("install-progress", serde_json::json!({
        "stage": stage,
        "progress": 100,
        "status": if result.is_ok() { "done" } else { "error" },
        "message": if result.is_ok() { format!("✓ {}", stage_label(stage)) } else { format!("✗ {}", result.as_ref().unwrap_err()) },
    }));

    result
}

fn stage_label(stage: &str) -> &str {
    match stage {
        "python" => "安装 Python",
        "uv" => "安装 uv",
        "git" => "安装 Git",
        "node" => "安装 Node.js",
        "extract" => "释放 Hermes 仓库",
        "venv" => "创建虚拟环境",
        "deps" => "安装依赖",
        "path" => "配置路径",
        "config" => "生成配置",
        "platform" => "平台 SDK",
        _ => stage,
    }
}

async fn run_cmd(cmd: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(cmd)
        .args(args)
        .output()
        .map_err(|e| format!("Failed to run {}: {}", cmd, e))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("{} failed: {}", cmd, stderr.trim()))
    }
}

async fn run_cmd_with_env(cmd: &str, args: &[&str], envs: &[(&str, &str)]) -> Result<String, String> {
    let mut child = Command::new(cmd);
    child.args(args);
    for (k, v) in envs {
        child.env(k, v);
    }
    let output = child.output()
        .map_err(|e| format!("Failed to run {}: {}", cmd, e))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("{} failed: {}", cmd, stderr.trim()))
    }
}

async fn run_cmd_with_progress(app: &tauri::AppHandle, stage: &str, cmd: String, args: Vec<String>, envs: Option<Vec<(String, String)>>) -> Result<String, String> {
    emit_progress(app, stage, 30, format!("执行命令: {} {}", cmd, args.join(" ")));
    
    // Use blocking task to run sync command without blocking the async runtime
    let result = tokio::task::spawn_blocking(move || {
        let mut child = Command::new(&cmd);
        child.args(&args);
        child.stdout(std::process::Stdio::piped());
        child.stderr(std::process::Stdio::piped());
        
        if let Some(envs) = envs {
            for (k, v) in envs {
                child.env(k, v);
            }
        }
        
        child.output()
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))?;
    
    let output = result.map_err(|e| format!("Command failed: {}", e))?;
    
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    
    // Emit progress for each line
    let mut progress = 30;
    for line in stdout.lines() {
        if !line.trim().is_empty() {
            emit_progress(app, stage, progress.min(90), format!("{}", line.trim()));
            progress += 5;
        }
    }
    for line in stderr.lines() {
        if !line.trim().is_empty() {
            emit_progress(app, stage, progress.min(90), format!("{}", line.trim()));
            progress += 5;
        }
    }
    
    if output.status.success() {
        emit_progress(app, stage, 100, "命令执行完成");
        Ok(stdout)
    } else {
        Err(format!("命令执行失败: {}", stderr.trim()))
    }
}


// Helper to emit progress
fn emit_progress(app: &tauri::AppHandle, stage: &str, progress: u8, message: impl Into<String>) {
    let _ = app.emit("install-progress", serde_json::json!({
        "stage": stage,
        "progress": progress,
        "message": message.into(),
    }));
}

async fn install_python(app: &tauri::AppHandle) -> Result<String, String> {
    emit_progress(app, "python", 5, "检查 Python 是否已安装...");
    
    // Check if Python is already installed
    if let Ok(path) = which::which("python") {
        emit_progress(app, "python", 10, format!("找到 Python: {}", path.display()));
        if let Ok(ver) = run_cmd("python", &["--version"]).await {
            emit_progress(app, "python", 100, "Python 已安装");
            return Ok(format!("Python 已安装: {}", ver.trim()));
        } else {
            emit_progress(app, "python", 15, "Python 命令执行失败，尝试其他方式...");
        }
    } else {
        emit_progress(app, "python", 10, "未在 PATH 中找到 Python");
    }

    // Try to use bundled Python embeddable (zip)
    let bundled_dir = get_bundled_dir();
    let bundled_python_zip = format!("{}\\python.zip", bundled_dir);
    let appdata = std::env::var("LOCALAPPDATA")
        .unwrap_or_else(|_| format!("{}\\AppData\\Local",
            std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\Default".into())));
    let python_dir = format!("{}\\myhermes\\python", appdata);
    
    emit_progress(app, "python", 20, format!("bundled_dir: {}", bundled_dir));
    emit_progress(app, "python", 25, format!("bundled_python_zip: {}", bundled_python_zip));
    emit_progress(app, "python", 30, "正在解压 Python (使用本地包)...");
    
    if Path::new(&bundled_python_zip).exists() {
        // Create Python directory
        fs::create_dir_all(&python_dir).map_err(|e| format!("创建目录失败: {}", e))?;
        
        // Extract Python zip
        let ps_script = format!(
            "Expand-Archive -Path '{}' -DestinationPath '{}' -Force", 
            bundled_python_zip, python_dir
        );
        if let Ok(_) = run_cmd("powershell", &["-NoProfile", "-ExecutionPolicy", "ByPass", "-c", &ps_script]).await {
            // Verify extraction
            let python_exe = format!("{}\\python.exe", python_dir);
            if Path::new(&python_exe).exists() {
                // Add Python to PATH
                let ps_script = format!(
                    "$userPath = [Environment]::GetEnvironmentVariable('Path', 'User'); \
                     if ($userPath -notlike '*{}*') {{ \
                         [Environment]::SetEnvironmentVariable('Path', $userPath + ';{}', 'User') \
                     }}", python_dir, python_dir);
                run_cmd("powershell", &["-c", &ps_script]).await.ok();
                
                emit_progress(app, "python", 100, "Python 解压完成");
                return Ok("Python 3.11 解压完成".to_string());
            }
        }
    }

    // Try to use bundled Python MSI
    let bundled_python_msi = format!("{}\\python.msi", bundled_dir);
    if Path::new(&bundled_python_msi).exists() {
        emit_progress(app, "python", 30, "正在安装 Python (使用本地包)...");
        if let Ok(_) = run_cmd("msiexec", &["/i", &bundled_python_msi, "/qn", "/norestart"]).await {
            emit_progress(app, "python", 100, "Python 安装完成");
            return Ok("Python 3.11 安装完成".to_string());
        }
    }

    // Fallback: Use winget or download
    emit_progress(app, "python", 20, "正在安装 Python...");
    
    // Try winget first
    if let Ok(_) = run_cmd("winget", &["install", "--id", "Python.Python.3.11", "-e", "--silent"]).await {
        emit_progress(app, "python", 100, "Python 安装完成");
        return Ok("Python 3.11 安装完成".to_string());
    }
    
    // Try uv to install python
    emit_progress(app, "python", 50, "通过 uv 安装 Python...");
    if let Ok(_) = run_cmd("uv", &["python", "install", "3.11"]).await {
        emit_progress(app, "python", 100, "Python 安装完成");
        return Ok("Python 3.11 安装完成".to_string());
    }
    
    emit_progress(app, "python", 100, "Python 安装失败");
    Err("无法安装 Python，请手动安装".to_string())
}

async fn install_uv(app: &tauri::AppHandle) -> Result<String, String> {
    emit_progress(app, "uv", 10, "检查 uv 是否已安装...");
    
    // Check PATH first
    if which::which("uv").is_ok() {
        let ver = run_cmd("uv", &["--version"]).await?;
        emit_progress(app, "uv", 100, "uv 已安装");
        return Ok(format!("uv 已安装: {}", ver.trim()));
    }

    // Check common uv installation paths
    let local_appdata = std::env::var("LOCALAPPDATA")
        .unwrap_or_else(|_| "C:\\Users\\Default\\AppData\\Local".to_string());
    let uv_paths = [
        format!("{}\\uv\\uv.exe", local_appdata),
        format!("{}\\uv\\bin\\uv.exe", local_appdata),
        "C:\\Program Files\\uv\\uv.exe".to_string(),
        "C:\\Program Files (x86)\\uv\\uv.exe".to_string(),
    ];
    
    for path in uv_paths.iter() {
        if Path::new(path).exists() {
            // Add uv to PATH
            let uv_dir = Path::new(path).parent().unwrap().to_path_buf();
            let ps_script = format!(
                "$userPath = [Environment]::GetEnvironmentVariable('Path', 'User'); \
                 if ($userPath -notlike '*{}*') {{ \
                     [Environment]::SetEnvironmentVariable('Path', $userPath + ';{}', 'User') \
                 }}", uv_dir.display(), uv_dir.display());
            run_cmd("powershell", &["-c", &ps_script]).await.ok();
            emit_progress(app, "uv", 100, "uv 已安装（从现有路径）");
            return Ok("uv 已安装（从现有路径）".to_string());
        }
    }

    emit_progress(app, "uv", 30, "正在安装 uv...");
    
    // First try: use bundled uv.exe directly (most reliable, no zip needed)
    let bundled_dir = get_bundled_dir();
    emit_progress(app, "uv", 35, format!("bundled_dir: {}", bundled_dir));
    let bundled_uv_exe = format!("{}\\uv.exe", bundled_dir);
    emit_progress(app, "uv", 40, format!("bundled_uv_exe: {}", bundled_uv_exe));
    emit_progress(app, "uv", 45, format!("exists: {}", Path::new(&bundled_uv_exe).exists()));
    
    if Path::new(&bundled_uv_exe).exists() {
        emit_progress(app, "uv", 50, "正在复制 uv (使用本地包)...");
        
        let uv_install_dir = format!("{}\\uv", local_appdata);
        if !Path::new(&uv_install_dir).exists() {
            fs::create_dir_all(&uv_install_dir).ok();
        }
        
        // Copy all three uv files if they exist
        for filename in ["uv.exe", "uvx.exe", "uvw.exe"].iter() {
            let src = format!("{}\\{}", bundled_dir, filename);
            let dest = format!("{}\\{}", uv_install_dir, filename);
            if Path::new(&src).exists() {
                fs::copy(&src, &dest).ok();
            }
        }
        
        // Check if copy succeeded
        let uv_exe = format!("{}\\uv.exe", uv_install_dir);
        if Path::new(&uv_exe).exists() {
            // Add uv directory to PATH
            let ps_script = format!(
                "$userPath = [Environment]::GetEnvironmentVariable('Path', 'User'); \
                 if ($userPath -notlike '*{}*') {{ \
                     [Environment]::SetEnvironmentVariable('Path', $userPath + ';{}', 'User') \
                 }}", uv_install_dir, uv_install_dir);
            run_cmd("powershell", &["-c", &ps_script]).await.ok();
            emit_progress(app, "uv", 100, "uv 安装完成");
            return Ok("uv 安装完成".to_string());
        }
    }
    
    // Fallback: use bundled uv.zip
    let bundled_uv_zip = format!("{}\\uv.zip", bundled_dir);
    let uv_install_dir = format!("{}\\uv", local_appdata);
    
    if Path::new(&bundled_uv_zip).exists() {
        emit_progress(app, "uv", 50, "正在解压 uv (使用本地包)...");
        
        if !Path::new(&uv_install_dir).exists() {
            fs::create_dir_all(&uv_install_dir).ok();
        }
        
        let ps_script = format!(
            "Expand-Archive -Path '{}' -DestinationPath '{}' -Force",
            bundled_uv_zip, uv_install_dir
        );
        
        match run_cmd("powershell", &["-NoProfile", "-ExecutionPolicy", "ByPass", "-Command", &ps_script]).await {
            Ok(_) => {
                let uv_exe = format!("{}\\uv.exe", uv_install_dir);
                if Path::new(&uv_exe).exists() {
                    let ps_script = format!(
                        "$userPath = [Environment]::GetEnvironmentVariable('Path', 'User'); \
                         if ($userPath -notlike '*{}*') {{ \
                             [Environment]::SetEnvironmentVariable('Path', $userPath + ';{}', 'User') \
                         }}", uv_install_dir, uv_install_dir);
                    run_cmd("powershell", &["-c", &ps_script]).await.ok();
                    emit_progress(app, "uv", 100, "uv 安装完成");
                    return Ok("uv 安装完成".to_string());
                }
            }
            Err(_e) => {
                emit_progress(app, "uv", 40, "解压失败，尝试其他方式...");
            }
        }
    }

    // Try official installer via powershell
    emit_progress(app, "uv", 60, "通过官方脚本安装 uv...");
    match run_cmd("powershell", &[
        "-NoProfile", "-ExecutionPolicy", "ByPass",
        "-Command",
        &format!(
            "$ErrorActionPreference = 'Stop'; \
             $uvDir = '{}'; \
             $env:UV_INSTALL_DIR = $uvDir; \
            irm https://astral.sh/uv/install.ps1 | iex; \
             if (Test-Path (Join-Path $uvDir 'uv.exe')) {{ exit 0 }} else {{ exit 1 }}",
            uv_install_dir
        ),
    ]).await {
        Ok(_) => {
            // Verify installation
            let uv_exe = format!("{}\\uv.exe", uv_install_dir);
            if Path::new(&uv_exe).exists() {
                let ps_script = format!(
                    "$userPath = [Environment]::GetEnvironmentVariable('Path', 'User'); \
                     if ($userPath -notlike '*{}*') {{ \
                     [Environment]::SetEnvironmentVariable('Path', $userPath + ';{}', 'User') \
                     }}", uv_install_dir, uv_install_dir);
                run_cmd("powershell", &["-c", &ps_script]).await.ok();
                emit_progress(app, "uv", 100, "uv 安装完成");
                return Ok("uv 安装完成".to_string());
            }
        }
        Err(_e) => {
            emit_progress(app, "uv", 70, "官方脚本安装失败，尝试通过 pip...");
        }
    }

    // Try pip install uv as last resort
    emit_progress(app, "uv", 80, "通过 pip 安装 uv...");
    match run_cmd("pip", &["install", "uv"]).await {
        Ok(_) => {
            emit_progress(app, "uv", 100, "uv 安装完成");
            return Ok("uv 安装完成".to_string());
        }
        Err(e) => {
            emit_progress(app, "uv", 100, "uv 安装失败");
            return Err(format!("无法安装 uv: {}. 请手动安装 uv (运行: pip install uv)", e));
        }
    }
}

/// Helper function to find uv executable
fn find_uv_executable() -> Option<String> {
    // Check PATH first
    if let Ok(path) = which::which("uv") {
        return Some(path.to_string_lossy().to_string());
    }
    
    // Check common installation paths
    let local_appdata = std::env::var("LOCALAPPDATA")
        .unwrap_or_else(|_| "C:\\Users\\Default\\AppData\\Local".to_string());
    let uv_paths = [
        format!("{}\\uv\\uv.exe", local_appdata),
        format!("{}\\uv\\bin\\uv.exe", local_appdata),
        "C:\\Program Files\\uv\\uv.exe".to_string(),
        "C:\\Program Files (x86)\\uv\\uv.exe".to_string(),
    ];
    
    // Also check bundled resources directory (in case it was manually copied)
    let bundled_dir = get_bundled_dir();
    let bundled_uv_candidates = [
        format!("{}\\uv.exe", bundled_dir),
        format!("{}\\bin\\uv.exe", bundled_dir),
        format!("{}\\uv\\uv.exe", bundled_dir),
    ];
    
    let all_paths: Vec<_> = uv_paths.iter().chain(bundled_uv_candidates.iter()).collect();
    
    for path in all_paths.iter() {
        if Path::new(path).exists() {
            return Some(path.to_string());
        }
    }
    
    None
}

async fn install_git(app: &tauri::AppHandle) -> Result<String, String> {
    emit_progress(app, "git", 10, "检查 Git 是否已安装...");
    
    // Check if git is already installed
    if which::which("git").is_ok() {
        emit_progress(app, "git", 100, "Git 已安装");
        return Ok("Git 已安装".to_string());
    }
    
    // Check common Git installation paths
    let git_paths = [
        "C:\\Program Files\\Git\\cmd\\git.exe",
        "C:\\Program Files\\Git\\bin\\git.exe",
        "C:\\Program Files (x86)\\Git\\cmd\\git.exe",
        "C:\\Program Files (x86)\\Git\\bin\\git.exe",
    ];
    
    for path in git_paths.iter() {
        if Path::new(path).exists() {
            let git_dir = Path::new(path).parent().unwrap().to_path_buf();
            let ps_script = format!(
                "$userPath = [Environment]::GetEnvironmentVariable('Path', 'User'); \
                 if ($userPath -notlike '*{}*') {{ \
                     [Environment]::SetEnvironmentVariable('Path', $userPath + ';{}', 'User') \
                 }}", git_dir.display(), git_dir.display());
            run_cmd("powershell", &["-c", &ps_script]).await.ok();
            emit_progress(app, "git", 100, "Git 已安装（从现有路径）");
            return Ok("Git 已安装（从现有路径）".to_string());
        }
    }

    // Try to use bundled Git installer
    let bundled_dir = get_bundled_dir();
    let bundled_git = format!("{}\\git.exe", bundled_dir);
    
    if Path::new(&bundled_git).exists() {
        emit_progress(app, "git", 30, "正在安装 Git (使用本地包)...");
        run_cmd(&bundled_git, &["/VERYSILENT", "/NORESTART", "/NOCANCEL", "/SP-", "/SUPPRESSMSGBOXES"]).await?;
        
        // Add Git to PATH
        let git_paths_to_add = [
            "C:\\Program Files\\Git\\cmd",
            "C:\\Program Files\\Git\\bin",
        ];
        
        for git_path in git_paths_to_add.iter() {
            if Path::new(git_path).exists() {
                let ps_script = format!(
                    "$userPath = [Environment]::GetEnvironmentVariable('Path', 'User'); \
                     if ($userPath -notlike '*{}*') {{ \
                         [Environment]::SetEnvironmentVariable('Path', $userPath + ';{}', 'User') \
                     }}", git_path, git_path);
                run_cmd("powershell", &["-c", &ps_script]).await.ok();
            }
        }
        
        emit_progress(app, "git", 100, "Git 安装完成");
        return Ok("Git 安装完成".to_string());
    }

    // Fallback to winget
    emit_progress(app, "git", 30, "正在安装 Git...");
    match run_cmd("winget", &["install", "--id", "Git.Git", "-e", "--silent"]).await {
        Ok(_) => {
            emit_progress(app, "git", 100, "Git 安装完成");
            Ok("Git 安装完成".to_string())
        }
        Err(e) => {
            emit_progress(app, "git", 100, "Git 安装失败");
            Err(format!("无法安装 Git: {}", e))
        }
    }
}

async fn install_node(app: &tauri::AppHandle) -> Result<String, String> {
    emit_progress(app, "node", 10, "检查 Node.js 是否已安装...");
    
    if which::which("node").is_ok() {
        emit_progress(app, "node", 100, "Node.js 已安装");
        return Ok("Node.js 已安装".to_string());
    }

    // Try to use bundled Node.js MSI
    let bundled_dir = get_bundled_dir();
    let bundled_node = format!("{}\\node.msi", bundled_dir);
    
    if Path::new(&bundled_node).exists() {
        emit_progress(app, "node", 30, "正在安装 Node.js (使用本地包)...");
        run_cmd("msiexec", &["/i", &bundled_node, "/qn", "/norestart", "ADDLOCAL=ALL"]).await?;
        emit_progress(app, "node", 100, "Node.js 安装完成");
        return Ok("Node.js 22 安装完成".to_string());
    }

    // Fallback to winget
    emit_progress(app, "node", 30, "正在安装 Node.js...");
    match run_cmd("winget", &["install", "--id", "OpenJS.NodeJS.LTS", "-e", "--silent"]).await {
        Ok(_) => {
            emit_progress(app, "node", 100, "Node.js 安装完成");
            Ok("Node.js 安装完成".to_string())
        }
        Err(e) => {
            emit_progress(app, "node", 100, "Node.js 安装失败");
            Err(format!("无法安装 Node.js: {}", e))
        }
    }
}

async fn extract_hermes(repo_dir: &str, app: &tauri::AppHandle) -> Result<String, String> {
    // Check if Hermes is already installed by looking for %LOCALAPPDATA%\hermes
    let appdata = get_local_appdata();
    let hermes_home = format!("{}\\hermes", appdata);
    let hermes_agent_dir = format!("{}\\hermes-agent", hermes_home);
    
    // Check if Hermes is already installed
    fn has_hermes_installed(dir: &str) -> bool {
        Path::new(&format!("{}\\pyproject.toml", dir)).exists() 
            || Path::new(&format!("{}\\cli.py", dir)).exists()
            || Path::new(&format!("{}\\venv\\Scripts\\hermes.exe", dir)).exists()
    }
    
    if Path::new(&hermes_agent_dir).exists() && has_hermes_installed(&hermes_agent_dir) {
        emit_progress(app, "extract", 100, "Hermes 已安装");
        return Ok("Hermes 已安装".to_string());
    }

    // Try to use bundled Hermes zip
    let bundled_dir = get_bundled_dir();
    let bundled_hermes = format!("{}\\hermes-agent.zip", bundled_dir);
    
    emit_progress(app, "extract", 5, &format!("检查捆绑包: {}", bundled_hermes));
    
    if Path::new(&bundled_hermes).exists() {
        emit_progress(app, "extract", 20, "找到本地 Hermes 包，正在解压...");
        
        // Create our temporary working directory
        let temp_work_dir = format!("{}\\myhermes_install_temp", std::env::temp_dir().display());
        let _ = fs::remove_dir_all(&temp_work_dir);
        fs::create_dir_all(&temp_work_dir).map_err(|e| format!("创建临时目录失败: {}", e))?;
        
        // Extract the zip
        let ps_script = format!(
            "Expand-Archive -Path '{}' -DestinationPath '{}' -Force", 
            bundled_hermes, temp_work_dir
        );
        
        run_cmd("powershell", &["-NoProfile", "-ExecutionPolicy", "ByPass", "-Command", &ps_script]).await
            .map_err(|e| format!("解压失败: {}", e))?;
        
        // Find the extracted hermes-agent-main folder
        let extracted_entries = std::fs::read_dir(&temp_work_dir)
            .map_err(|e| format!("读取目录失败: {}", e))?;
        
        let mut found_main_dir = None;
        for entry in extracted_entries {
            if let Ok(entry) = entry {
                let name = entry.file_name().to_string_lossy().to_string();
                if name == "hermes-agent-main" {
                    found_main_dir = Some(entry.path());
                    break;
                }
            }
        }
        
        // Run the official install.ps1 script
        if let Some(source_dir) = found_main_dir {
            emit_progress(app, "extract", 60, "正在运行官方安装脚本...");
            
            let install_script = format!("{}\\scripts\\install.ps1", source_dir.to_string_lossy());
            
            if Path::new(&install_script).exists() {
                // Run the official install script
                emit_progress(app, "extract", 70, "执行 install.ps1...");
                
                // Get uv path and ensure it's in PATH for the install script
                let uv_path = match which::which("uv") {
                    Ok(p) => p,
                    Err(_) => {
                        let local_appdata = std::env::var("LOCALAPPDATA").unwrap_or_default();
                        PathBuf::from(format!("{}\\uv\\uv.exe", local_appdata))
                    }
                };
                
                let uv_dir = uv_path.parent().unwrap().to_string_lossy().to_string();
                let current_path = std::env::var("PATH").unwrap_or_default();
                let new_path = format!("{};{}", uv_dir, current_path);
                
                emit_progress(app, "extract", 75, format!("设置 uv 路径: {}", uv_dir));
                
                let result = run_cmd_with_env("powershell", &[
                    "-NoProfile", 
                    "-ExecutionPolicy", 
                    "ByPass", 
                    "-File", 
                    &install_script,
                    "-InstallDir",
                    &hermes_agent_dir,
                    "-NonInteractive"
                ], &[("PATH", &new_path)]).await;
                
                if let Err(e) = result {
                    emit_progress(app, "extract", 0, format!("install.ps1 执行失败: {}", e));
                    let _ = fs::remove_dir_all(&temp_work_dir);
                    return Err(format!("install.ps1 执行失败: {}", e));
                }
                
                // Clean up temp directory
                let _ = fs::remove_dir_all(&temp_work_dir);
                
                emit_progress(app, "extract", 100, "Hermes 安装完成");
                return Ok("Hermes 安装完成".to_string());
            } else {
                // Fallback: copy to %LOCALAPPDATA%\myhermes and let our original code work
                emit_progress(app, "extract", 60, "未找到官方安装脚本，使用备用安装方式...");
                
                let agent_main_dir = format!("{}\\hermes-agent-main", repo_dir);
                if Path::new(&agent_main_dir).exists() {
                    let _ = fs::remove_dir_all(&agent_main_dir);
                }
                
                let ps_move = format!(
                    "Move-Item -Path '{}' -Destination '{}' -Force", 
                    source_dir.to_string_lossy(), agent_main_dir
                );
                let _ = run_cmd("powershell", &["-NoProfile", "-ExecutionPolicy", "ByPass", "-Command", &ps_move]).await;
                
                let _ = fs::remove_dir_all(&temp_work_dir);
                
                emit_progress(app, "extract", 100, "Hermes 仓库解压完成");
                return Ok("Hermes 仓库解压完成".to_string());
            }
        } else {
            let _ = fs::remove_dir_all(&temp_work_dir);
            return Err("解压后未找到 hermes-agent-main 目录".to_string());
        }
    } else {
        emit_progress(app, "extract", 100, "未找到本地包");
        return Err(format!("未找到捆绑包: {}", bundled_hermes));
    }
}

async fn create_venv(repo_dir: &str, _actual_repo_dir: &str) -> Result<String, String> {
    // Check if official install already did this
    let appdata = get_local_appdata();
    let hermes_venv_path = format!("{}\\hermes\\hermes-agent\\venv", appdata);
    if Path::new(&hermes_venv_path).exists() {
        return Ok("官方安装已创建虚拟环境".to_string());
    }
    
    let venv_path = format!("{}\\venv", repo_dir);
    
    // Check if venv already exists and has python.exe
    let venv_python = format!("{}\\Scripts\\python.exe", venv_path);
    if Path::new(&venv_path).exists() && Path::new(&venv_python).exists() {
        return Ok("虚拟环境已存在".to_string());
    }
    
    // If venv exists but is incomplete, clear it first
    if Path::new(&venv_path).exists() {
        let _ = fs::remove_dir_all(&venv_path);
    }
    
    // Find uv executable
    let uv_exe = find_uv_executable()
        .ok_or_else(|| "uv executable not found".to_string())?;
    
    run_cmd(&uv_exe, &["venv", &venv_path]).await?;
    Ok("虚拟环境创建完成".to_string())
}

fn is_chinese_system() -> bool {
    // Check Windows locale (LC_ALL, LANG, LANGUAGE)
    for env_var in &["LC_ALL", "LANG", "LANGUAGE"] {
        if let Ok(lang) = std::env::var(env_var) {
            let lang_lower = lang.to_lowercase();
            if lang_lower.starts_with("zh") || lang_lower.contains("zh_cn") || lang_lower.contains("zh_tw") {
                return true;
            }
        }
    }
    // Check Windows specific registry or system variables (fallback)
    if let Ok(_) = std::env::var("SYSTEMDRIVE") {
        // Simple heuristic: if the system is in China, likely to use Chinese
        // This is not 100% accurate but a reasonable fallback
        if let Ok(userprofile) = std::env::var("USERPROFILE") {
            if userprofile.to_lowercase().contains("chinese") {
                return true;
            }
        }
    }
    false
}

async fn install_deps(repo_dir: &str, actual_repo_dir: &str, app: &tauri::AppHandle) -> Result<String, String> {
    // Check if official install already did this
    let appdata = get_local_appdata();
    let hermes_hermes_exe = format!("{}\\hermes\\hermes-agent\\venv\\Scripts\\hermes.exe", appdata);
    if Path::new(&hermes_hermes_exe).exists() {
        return Ok("官方安装已完成依赖安装".to_string());
    }
    
    emit_progress(app, "deps", 20, "正在安装 Python 依赖...");
    
    let venv_path = format!("{}\\venv", repo_dir);
    let requirements_path = format!("{}\\requirements.txt", actual_repo_dir);
    let pyproject_path = format!("{}\\pyproject.toml", actual_repo_dir);
    
    // Check if requirements.txt or pyproject.toml exists
    let has_requirements = Path::new(&requirements_path).exists();
    let has_pyproject = Path::new(&pyproject_path).exists();
    
    if !has_requirements && !has_pyproject {
        return Err(format!("Neither requirements.txt nor pyproject.toml found at {}", actual_repo_dir));
    }

    emit_progress(app, "deps", 40, "正在下载依赖包...");
    
    // Get venv's python path
    let venv_python = format!("{}\\Scripts\\python.exe", venv_path);
    let _venv_pip = format!("{}\\Scripts\\pip.exe", venv_path);
    
    // Check if python.exe exists in venv
    if !Path::new(&venv_python).exists() {
        return Err(format!("Python not found in venv at {}", venv_path));
    }
    
    // Find uv executable
    let uv_exe = find_uv_executable()
        .ok_or_else(|| "uv executable not found".to_string())?;
    
    // Choose pip index url based on system language
    let pip_index_url = if is_chinese_system() {
        "https://pypi.tuna.tsinghua.edu.cn/simple"
    } else {
        "https://pypi.org/simple"
    };
    println!("Using pip index: {}", pip_index_url);
    
    // Always use uv pip install for reliability with real-time progress
    if has_requirements {
        emit_progress(app, "deps", 50, "使用 uv 安装依赖 (requirements.txt)...");
        let result = run_cmd_with_progress(app, "deps", uv_exe.clone(), vec![
            "pip".to_string(), "install".to_string(),
            "-r".to_string(), requirements_path.clone(),
            "--python".to_string(), venv_python.clone(),
        ], Some(vec![("PIP_INDEX_URL".to_string(), pip_index_url.to_string())])).await;
        
        if let Err(e) = result {
            return Err(format!("Failed to install requirements: {}", e));
        }
    } else if has_pyproject {
        emit_progress(app, "deps", 50, "使用 uv 安装依赖 (pyproject.toml)...");
        // Try with uv pip install -e .
        let result = run_cmd_with_progress(app, "deps", uv_exe.clone(), vec![
            "pip".to_string(), "install".to_string(),
            "-e".to_string(), actual_repo_dir.to_string(),
            "--python".to_string(), venv_python.clone(),
        ], Some(vec![("PIP_INDEX_URL".to_string(), pip_index_url.to_string())])).await;
        
        if let Err(e) = result {
            return Err(format!("Failed to install from pyproject: {}", e));
        }
    }
    
    emit_progress(app, "deps", 80, "正在创建启动脚本...");
    
    // Create a simple start script in venv/Scripts
    let hermes_bat = format!("{}\\Scripts\\hermes.bat", venv_path);
    let bootstrap_path = format!("{}\\bootstrap.py", actual_repo_dir);
    
    if Path::new(&bootstrap_path).exists() {
        let bat_content = format!(
            "@echo off\n\"{}\" \"{}\" %*",
            venv_python, bootstrap_path
        );
        fs::write(&hermes_bat, bat_content).map_err(|e| format!("Failed to create hermes.bat: {}", e))?;
    }
    
    // Create a simple Python wrapper
    let wrapper_script = format!("{}\\Scripts\\hermes.py", venv_path);
    let wrapper_content = format!(
        "#!/usr/bin/env python3\nimport sys\nimport os\nbootstrap_path = r'{}'\nif os.path.exists(bootstrap_path):\n    sys.path.insert(0, os.path.dirname(bootstrap_path))\n    exec(open(bootstrap_path, encoding='utf-8').read(), globals())\n",
        bootstrap_path
    );
    fs::write(&wrapper_script, &wrapper_content).map_err(|e| format!("Failed to create hermes.py: {}", e))?;
    
    // Create a hermes.exe placeholder (copy python.exe as a simple wrapper, or use a .pyw)
    let hermes_pyw = format!("{}\\Scripts\\hermes.pyw", venv_path);
    fs::write(&hermes_pyw, &wrapper_content).map_err(|e| format!("Failed to create hermes.pyw: {}", e))?;

    emit_progress(app, "deps", 100, "Python 依赖安装完成");
    Ok("Python 依赖安装完成".to_string())
}

async fn setup_path(repo_dir: &str) -> Result<String, String> {
    // Check if official install already did this
    let appdata = get_local_appdata();
    let hermes_home = format!("{}\\hermes", appdata);
    let hermes_env_exists = Path::new(&hermes_home).exists();
    
    if hermes_env_exists {
        // Check if hermes is already on PATH
        let current_path = std::env::var("PATH").unwrap_or_default();
        let hermes_path = format!("{}\\hermes-agent\\venv\\Scripts", hermes_home);
        if current_path.contains(&hermes_path) {
            return Ok("官方安装已配置路径".to_string());
        }
    }
    
    let script_dir = format!("{}\\venv\\Scripts", repo_dir);
    let ps_script = format!(
        "$userPath = [Environment]::GetEnvironmentVariable('Path', 'User'); \
         if ($userPath -notlike '*{}*') {{ \
             [Environment]::SetEnvironmentVariable('Path', $userPath + ';{}', 'User') \
         }}", script_dir, script_dir);

    run_cmd("powershell", &["-c", &ps_script]).await?;
    Ok("环境变量配置完成".to_string())
}

async fn generate_config(_repo_dir: &str, actual_repo_dir: &str) -> Result<String, String> {
    // Check if official install already did this
    let appdata = get_local_appdata();
    let hermes_home_official = format!("{}\\hermes", appdata);
    let hermes_config = format!("{}\\config.yaml", hermes_home_official);
    if Path::new(&hermes_config).exists() {
        return Ok("官方安装已生成配置".to_string());
    }
    
    let hermes_home = format!("{}\\myhermes",
        std::env::var("LOCALAPPDATA").unwrap_or_else(|_| {
            let home = std::env::var("USERPROFILE").unwrap_or_default();
            format!("{}\\AppData\\Local", home)
        }));

    // Run hermes setup script or generate defaults
    let script = format!("{}\\scripts\\install.ps1", actual_repo_dir);

    if Path::new(&script).exists() {
        run_cmd("powershell", &[
            "-NoProfile", "-ExecutionPolicy", "ByPass",
            "-c", &format!("& '{}' -Stage ConfigTemplates -NonInteractive -HermesHome '{}'", script, hermes_home),
        ]).await.ok();
    }

    // Ensure config.yaml exists
    let config_path = format!("{}\\config.yaml", hermes_home);
    if !Path::new(&config_path).exists() {
        fs::create_dir_all(&hermes_home).ok();
        let default_config = serde_json::json!({
            "_config_version": 21,
            "model": {
                "default": "deepseek/deepseek-chat",
                "provider": "openrouter",
            },
            "agent": {
                "max_turns": 90,
            },
            "display": {
                "skin": "default",
                "tool_progress": true,
            },
        });
        let yaml = serde_yaml::to_string(&default_config).unwrap();
        fs::write(&config_path, &yaml).ok();
    }

    Ok("默认配置已生成".to_string())
}

async fn install_platform_sdks(repo_dir: &str) -> Result<String, String> {
    // Check if official install already did this
    let appdata = get_local_appdata();
    let ms_playwright_path = format!("{}\\ms-playwright", appdata);
    if Path::new(&ms_playwright_path).exists() {
        return Ok("官方安装已安装 Playwright".to_string());
    }
    
    let venv_python = format!("{}\\venv\\Scripts\\python.exe", repo_dir);
    let playwright = format!("{}\\venv\\Scripts\\playwright.exe", repo_dir);

    if Path::new(&playwright).exists() {
        run_cmd(&playwright, &["install", "chromium"]).await.ok();
    } else if Path::new(&venv_python).exists() {
        run_cmd(&venv_python, &["-m", "playwright", "install", "chromium"]).await.ok();
    }

    Ok("平台 SDK 安装完成".to_string())
}
