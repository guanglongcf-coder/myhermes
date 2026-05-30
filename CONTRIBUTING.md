# Contributing to MyHermes

感谢你对 MyHermes 的关注！欢迎各种形式的贡献。

## 🐛 Bug 反馈

- 先搜一下 [Issues](https://github.com/你的用户名/myhermes/issues) 看是否已经有人报过
- 新建 issue 时请附上：
  - Windows 版本（`winver`）
  - 错误截图或日志
  - 复现步骤

## 💡 功能建议

欢迎开 Discussion 或 Issue 讨论新想法。

## 🔧 Pull Request

1. Fork 本仓库
2. 创建特性分支：`git checkout -b feat/xxx`
3. 提交改动
4. 确保能编译：`npm run tauri:build`
5. 发起 PR

## 📋 代码风格

- Rust: `cargo clippy` 无 warning
- TypeScript/React: 项目已有 ESLint + Prettier 配置
- 提交信息用中文或英文均可，清晰即可
