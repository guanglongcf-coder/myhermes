# MyHermes

> Hermes Agent 的 Windows 原生伴侣 — 安装向导 · 内嵌终端 · 状态监控 · 配置管理

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows%2010%2B-blue)
[![Tauri](https://img.shields.io/badge/Tauri-v2-ffc131)](https://v2.tauri.app)

---

## 功能

| 功能 | 说明 |
|------|------|
| 📦 **一键安装向导** | GUI 引导安装 Hermes Agent 及其依赖（Python/Git/Node） |
| 💻 **内嵌终端** | 基于 xterm.js + ConPTY 的终端，直接运行 `hermes` CLI |
| 📊 **控制面板** | 实时查看 Hermes 和 Gateway 运行状态 |
| ⚙️ **配置管理** | 图形化编辑 `config.yaml` 和 `.env` |
| 📝 **日志查看** | 实时查看 Agent / Gateway 日志 |
| 🗂️ **系统托盘** | 后台常驻，一键启动/停止 |

## 快速开始

### 构建要求

- **Windows 10 17763+**（ConPTY 支持）
- **Rust MSVC toolchain**: [rustup.rs](https://rustup.rs)
- **Node.js 18+**: [nodejs.org](https://nodejs.org)

### 构建

```bash
npm install
npm run tauri:dev     # 开发模式
npm run tauri:build   # 发布构建
```

构建产物在 `src-tauri/target/release/bundle/nsis/`。

## 项目结构

```
myhermes/
├── src/                       # React 前端
│   ├── App.tsx                # 主应用（路由 + 安装状态判断）
│   ├── pages/
│   │   ├── InstallWizard.tsx  # 安装向导（5步）
│   │   ├── Dashboard.tsx      # 控制面板
│   │   ├── TerminalPage.tsx   # xterm.js 终端
│   │   ├── ConfigPage.tsx     # 配置编辑器
│   │   └── LogViewer.tsx      # 日志查看器
│   ├── components/
│   │   └── Sidebar.tsx        # 侧边导航
│   └── i18n/                  # 国际化
├── src-tauri/                 # Rust 后端
│   ├── src/
│   │   ├── lib.rs             # Tauri 入口 + 命令注册
│   │   ├── pty.rs             # ConPTY 桥接
│   │   ├── config.rs          # config.yaml 读写
│   │   ├── installer.rs       # 安装阶段编排
│   │   ├── process.rs         # 进程管理
│   │   └── tray.rs            # 系统托盘
│   └── Cargo.toml
├── package.json
└── vite.config.ts
```

## 架构

```
用户操作 → React (Tauri invoke) → Rust 命令 → 系统调用
                                         ├── 安装: PowerShell 各阶段
                                         ├── 终端: ConPTY → hermes CLI
                                         ├── 配置: 读写 config.yaml / .env
                                         ├── 状态: 检测 hermes 进程
                                         └── 日志: 读取 ~/.hermes/logs/
```

## 为什么做这个？

Hermes Agent 本身是 CLI/TUI 工具，Windows 用户体验不够友好。MyHermes 提供：
- 图形化安装，避免手配环境
- 终端嵌入桌面，不用切窗口
- 托盘常驻，开机自启
- 配置可视化，不用手写 YAML

## 相关项目

- [Hermes Agent](https://github.com/NousResearch/hermes-agent) — 开源 AI 助手框架

## License

[MIT](LICENSE)
