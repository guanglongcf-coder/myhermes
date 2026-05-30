# MyHermes 程序运行流程文档

---

## 一、应用启动流程

```
[用户双击 myhermes.exe]
         ↓
[1. Rust 运行时初始化]
         ↓
[2. env_logger::init() - 初始化日志系统]
         ↓
[3. 创建全局状态管理器]
    ├─ PtyManager (终端管理)
    ├─ ChatManager (聊天管理)
    ├─ hermes_path (Hermes 路径缓存)
    └─ is_installed (安装状态缓存)
         ↓
[4. Tauri Builder 配置]
    ├─ 注册 shell 插件
    ├─ 注册全局状态
    └─ 注册 invoke_handler (前端调用接口)
         ↓
[5. .setup() 回调]
    ├─ 检查 Hermes 是否安装
    ├─ 查找 Hermes 路径
    └─ 设置系统托盘
         ↓
[6. 启动 Tauri 应用窗口]
```

**核心代码位置**：[src/lib.rs#L161-L214](file:///d:/myhermes/src-tauri/src/lib.rs#L161-L214)

---

## 二、安装流程详解

### 2.1 安装阶段顺序（`run_full_install`）

| 阶段 | ID | 函数 | 关键操作 |
|------|----|------|----------|
| 1 | `python` | `install_python()` | 检查/安装 Python 3.11 |
| 2 | `uv` | `install_uv()` | 检查/安装 uv 包管理器 |
| 3 | `git` | `install_git()` | 检查/安装 Git |
| 4 | `node` | `install_node()` | 检查/安装 Node.js |
| 5 | `extract` | `extract_hermes()` | **解压并运行官方安装脚本** |
| 6 | `venv` | `create_venv()` | 创建虚拟环境 |
| 7 | `deps` | `install_deps()` | 安装 Python 依赖 |
| 8 | `path` | `setup_path()` | 配置环境变量 PATH |
| 9 | `config` | `generate_config()` | 生成配置文件 |

**代码位置**：[src/installer.rs#L207-L219](file:///d:/myhermes/src-tauri/src/installer.rs#L207-L219)

### 2.2 `extract_hermes()` 函数流程（关键）

```
[extract_hermes(repo_dir, app) 开始]
         ↓
[1. 检查 %LOCALAPPDATA%\hermes\hermes-agent 是否已存在]
         ↓
[2. 定位打包的 hermes-agent.zip]
    └─ get_bundled_dir() 获取资源目录
         ↓
[3. 解压到临时目录 %TEMP%\myhermes_install_temp]
         ↓
[4. 查找 hermes-agent-main 子目录]
         ↓
[5. 执行官方安装脚本]
    ├─ 路径: temp\hermes-agent-main\scripts\install.ps1
    ├─ 参数: -InstallDir %LOCALAPPDATA%\hermes\hermes-agent
    └─ 调用: powershell -NoProfile -ExecutionPolicy ByPass -File <脚本>
         ↓
[6. 清理临时目录]
         ↓
[7. 返回 "Hermes 安装完成"]
```

**关键代码位置**：[src/installer.rs#L762-L843](file:///d:/myhermes/src-tauri/src/installer.rs#L762-L843)

---

## 三、可能导致闪退的关键节点

### 3.1 启动阶段闪退

| 节点 | 可能原因 | 排查方法 |
|------|----------|----------|
| 日志初始化 | `env_logger` 配置问题 | 检查环境变量 `RUST_LOG` |
| 全局状态锁 | `Mutex` 死锁 | 检查线程同步逻辑 |
| 系统托盘设置 | 托盘图标资源不存在 | 检查 `tray::setup_tray()` |
| 前端页面加载 | HTML/JS 资源缺失 | 检查 `dist` 目录 |

### 3.2 安装阶段闪退（`extract` 阶段）

```
[闪退高发区]
    ↓
[extract_hermes()]
    ├─ 1. get_bundled_dir() 返回无效路径
    │      → 检查 resources 目录是否正确打包
    │
    ├─ 2. Expand-Archive 解压失败
    │      → hermes-agent.zip 损坏或路径过长
    │
    ├─ 3. 找不到 hermes-agent-main 子目录
    │      → ZIP 结构不符合预期
    │
    └─ 4. **PowerShell 脚本执行异常**
           → install.ps1 运行时错误（最可能原因）
```

### 3.3 PowerShell 脚本执行问题（已修复）

**问题根因**：
- `install_uv()` 安装 uv 后仅设置**用户级环境变量**，当前 myhermes 进程的 PATH 未刷新
- `install.ps1` 在子进程中执行时**看不到新安装的 uv**，导致脚本失败
- 原代码中 `run_cmd()` 的返回值被忽略（`let _result = ...`），错误未被捕获

**修复方案**：
```rust
// 在调用 install.ps1 时显式传递 PATH 环境变量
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

// 使用 run_cmd_with_env 传递更新后的 PATH
let result = run_cmd_with_env("powershell", &[...], &[("PATH", &new_path)]).await;

// 添加错误处理
if let Err(e) = result {
    return Err(format!("install.ps1 执行失败: {}", e));
}
```

**修复后调用方式**：
```powershell
powershell -NoProfile -ExecutionPolicy ByPass -File "install.ps1" -InstallDir "path"
# 环境变量: PATH=%LOCALAPPDATA%\uv;原PATH
```

**修复位置**：[src/installer.rs#L827-L856](file:///d:/myhermes/src-tauri/src/installer.rs#L827-L856)

---

## 四、调试建议

### 4.1 启用详细日志

在运行程序前设置环境变量：
```powershell
set RUST_LOG=debug
myhermes.exe
```

### 4.2 手动测试关键步骤

**步骤 1：手动解压并运行官方安装脚本**
```powershell
# 手动解压
Expand-Archive -Path "resources\hermes-agent.zip" -DestinationPath "temp"

# 进入解压目录
cd temp\hermes-agent-main

# 手动运行官方安装脚本
.\scripts\install.ps1 -InstallDir "$env:LOCALAPPDATA\hermes\hermes-agent"
```

**步骤 2：检查安装结果**
```powershell
# 检查目录结构
dir "$env:LOCALAPPDATA\hermes\hermes-agent"

# 检查 venv 是否创建
dir "$env:LOCALAPPDATA\hermes\hermes-agent\venv\Scripts"

# 检查 hermes.exe 是否存在
Test-Path "$env:LOCALAPPDATA\hermes\hermes-agent\venv\Scripts\hermes.exe"
```

### 4.3 关键路径检查清单

| 路径 | 用途 | 必须存在 |
|------|------|----------|
| `resources\hermes-agent.zip` | 打包的源码 | ✅ |
| `%TEMP%\myhermes_install_temp` | 临时解压目录 | 运行时创建 |
| `%LOCALAPPDATA%\hermes` | Hermes 主目录 | 安装后创建 |
| `%LOCALAPPDATA%\hermes\hermes-agent` | 源码目录 | 安装后创建 |
| `%LOCALAPPDATA%\hermes\hermes-agent\venv` | 虚拟环境 | 安装后创建 |

---

## 五、代码优化建议

### 5.1 增加超时控制和错误处理

当前 `extract_hermes()` 中调用 `install.ps1` 没有超时控制：

```rust
// 当前代码（简化）
let _result = run_cmd("powershell", &[...]).await;
```

**建议改进**：增加超时和错误处理

### 5.2 增加调试日志输出

在关键步骤增加日志输出，方便定位问题：
- 解压开始/完成
- PowerShell 脚本执行开始/完成/退出码
- 临时目录路径
- 安装结果验证

---

## 六、排查步骤指南

请按照以下顺序排查，告诉我在哪个步骤出现问题：

**Step 1**: 程序能否正常启动？
- [ ] 能启动，显示主窗口
- [ ] 启动后立即闪退
- [ ] 启动后在某个页面闪退

**Step 2**: 如果能启动，安装流程能走到哪一步？
- [ ] Python 安装
- [ ] uv 安装  
- [ ] Git 安装
- [ ] Node.js 安装
- [ ] **Hermes 仓库释放**（闪退点？）
- [ ] 虚拟环境创建
- [ ] 依赖安装

**Step 3**: 如果在 `extract` 阶段闪退，请手动执行以下命令并告诉我结果：
```powershell
Expand-Archive -Path "d:\myhermes\src-tauri\resources\hermes-agent.zip" -DestinationPath "d:\myhermes\src-tauri\resources\temp" -Force
cd d:\myhermes\src-tauri\resources\temp\hermes-agent-main
.\scripts\install.ps1 -InstallDir "$env:LOCALAPPDATA\hermes\hermes-agent"
```

---

## 附录：目录结构

```
myhermes/
├── src-tauri/
│   ├── src/
│   │   ├── lib.rs          # 主入口和命令定义
│   │   ├── installer.rs    # 安装逻辑（关键）
│   │   ├── config.rs       # 配置管理
│   │   ├── process.rs      # 进程管理
│   │   ├── pty.rs          # 终端管理
│   │   ├── tray.rs         # 系统托盘
│   │   └── chat.rs         # 聊天管理
│   ├── resources/
│   │   └── hermes-agent.zip # 打包的 Hermes 源码
│   └── target/
│       └── release/
│           └── myhermes.exe # 生成的可执行文件
├── dist/                    # 前端资源
└── docs/
    └── run_flow.md          # 本文档
```

---

**文档版本**: v1.0  
**创建日期**: 2026-05-29  
**适用项目**: MyHermes