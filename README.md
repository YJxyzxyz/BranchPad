# BranchPad

每个 Git 分支，都有自己的工作抽屉。

BranchPad 是一个本地优先的桌面小工具：切换 Git 分支时，自动切换与之绑定的笔记、常用命令和链接，让开发者不用重新寻找当前任务的临时上下文。

## 当前状态

项目处于 **M0：技术与数据验证（PR 收尾）**。工具链、Git 只读、监听、原子存储、真实桌面启动和 `.deb` 构建均已实测；全局快捷键与托盘打开存在已记录的 Wayland 限制。验证证据已纳入 [PR #1](https://github.com/YJxyzxyz/BranchPad/pull/1)，最终里程碑状态以 [M0 验证记录](docs/M0_VALIDATION.md) 和路线图为准，不提前宣称 BP-013、BP-014 或完整 MVP 通过。

## MVP 体验

1. 手动添加一个本地 Git 仓库。
2. 应用读取当前分支，并打开对应抽屉。
3. 在抽屉中记录笔记、保存常用命令和链接。
4. 在终端切换分支，抽屉随之切换。
5. 切回原分支或重启应用，原有内容仍然完整。

MVP 优先支持 Linux。命令仅支持复制，不直接执行；数据只保存在本机，不上传、不做遥测。

## 核心原则

- **小而完整：** 优先打通一个真实闭环，不做大型笔记平台。
- **本地优先：** 数据位于系统应用数据目录，不污染项目仓库。
- **Git 只读：** 产品本身不切换分支、不提交、不修改工作区。
- **安全默认：** 不自动执行命令，不主动发起网络请求。
- **可验证：** 每个功能关联验收编号，完成必须有测试或走查证据。

## 项目文档

- [开发路线图](docs/ROADMAP.md)：阶段、交付物、退出条件和后续范围。
- [验收图与验收标准](docs/ACCEPTANCE.md)：核心流程、发布门禁和 `BP-*` 验收矩阵。
- [AI 开发规范](AGENTS.md)：后续 AI 必须遵守的任务、Git、测试和提交流程。
- [Pull Request 模板](.github/pull_request_template.md)：用于绑定验收编号和验证证据。

## 技术方向

默认采用 **Tauri 2 + TypeScript + React + npm**，Rust 侧负责 Git 只读访问、文件监听、原子写入和桌面能力。数据以人类可读的本地 Markdown 为主，索引和设置可使用 JSON。

上述是当前架构约束；若技术验证证明目标平台不可行，必须先在 PR 中记录证据并同步修改路线图与本说明，再更换方案。

## 本地开发

### 前提

- Node.js `>=22.22.2 <23` 与 npm 10；版本由 `package.json` 和锁文件约束。
- Rust / Cargo `>=1.90`（当前全局快捷键插件的最低要求），并安装 `rustfmt`、`clippy`。
- Git。
- Tauri 2 的 Linux 系统依赖。

Ubuntu / Debian 的管理员安装命令如下；M0 没有也不会自动使用 `sudo`：

```bash
sudo apt update
sudo apt install build-essential curl wget file libssl-dev libgtk-3-dev \
  libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev
```

本次验证中的用户级 Node.js 位于 `~/.local/share/branchpad-tools/node/bin`，Rust 位于 `~/.cargo/bin`。对应 shell 可执行：

```bash
export PATH="$HOME/.local/share/branchpad-tools/node/bin:$HOME/.cargo/bin:$PATH"
```

### 命令

```bash
npm ci                 # 按锁文件安装依赖
npm run dev            # 真实 Tauri 开发启动，不是浏览器替代
npm run check          # 前端格式、类型、ESLint 与全部 Rust 静态检查
npm test               # React 单元测试与 Rust 核心集成测试
npm run test:e2e       # Playwright Firefox 浏览器 M0 冒烟测试
npm run build          # TypeScript 检查与前端生产构建
npm run tauri build    # Tauri 桌面应用及 Debian 安装包构建
```

`npm run test:e2e` 只覆盖浏览器中的界面声明与外部请求边界，不能代替真实桌面走查。首次运行前需执行 `npx playwright install firefox`，不要用 `--with-deps` 隐式请求管理员权限。

可单独运行不受 GTK/WebKit 开发库限制的核心检查：

```bash
npm run check:frontend
npm run check:rust:core
npm run test:core
```

桌面不可用或系统依赖未安装时，验证记录必须明确列出失败或阻塞；不得通过删除检查、跳过测试或把浏览器结果改名为桌面结果来规避。

## 开发协作

数据目录、仓库 ID、分支抽屉 ID、Markdown 格式版本和失败语义见 [数据契约](docs/DATA_FORMAT.md)。M0 实测证据与剩余限制见 [验证记录](docs/M0_VALIDATION.md)。

具体命令契约与完成定义见 [AGENTS.md](AGENTS.md)。在公开发布前，还需补齐开源许可证、贡献指南、安装说明、演示 GIF 和隐私说明。
