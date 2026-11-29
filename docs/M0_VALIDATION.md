# M0 技术与数据验证记录

## 结论与范围

- 状态：**进行中，尚未满足全部退出条件，不进入 M1。**
- 任务分支：`chore/m0-toolchain`。
- 验证日期：2026-11-29。
- 对应验收：M0 技术验证；不提前宣告任何 `BP-*` 通过。
- 用户场景：确认 BranchPad 的桌面技术、Git 只读检测和本地数据格式有真实可执行基础。
- 本次不做：仓库管理闭环、自动抽屉切换、命令/链接管理、账号、云同步、AI/Agent、命令执行或发布。

源代码验证提交 SHA：`2a1d4970a75495eec695177c9efd52444923bc3a`。上述核心测试、前端检查和桌面失败均在该源码状态上执行；后续文档提交不改变实现。

## 环境

| 项目               | 实测值                                                                                                         |
| ------------------ | -------------------------------------------------------------------------------------------------------------- |
| 操作系统           | Ubuntu 26.04.1 LTS，Linux x86_64                                                                               |
| 桌面 / 显示服务器  | GNOME Shell 50.1（Ubuntu）/ Wayland                                                                            |
| 显示会话           | `DISPLAY=:0`，`WAYLAND_DISPLAY=wayland-0`，用户 D-Bus 会话可用                                                 |
| Git                | 2.53.0                                                                                                         |
| Node.js / npm      | 22.23.5 / 10.9.9，用户级安装                                                                                   |
| Rust / Cargo       | 1.100.1 / 1.100.1；rustfmt 1.11.0、clippy 0.1.100，stable 用户级安装                                           |
| Tauri / 快捷键插件 | 2.13.0 / 2.4.1；wry 0.58.2，tauri-build 2.8.0                                                                  |
| Tauri Linux 开发库 | `gtk+-3.0`、`webkit2gtk-4.1`、`javascriptcoregtk-4.1`、`libsoup-3.0`、`librsvg-2.0` 的 pkg-config 检查均未找到 |
| 其他构建前提       | 系统没有 `cc`、`gcc`、`make`，`build-essential` 未安装；核心补验使用用户级 Zig 0.17.1                          |
| GUI 自动化         | 真实显示会话存在；`xdotool`、`wmctrl`、Xvfb 不存在                                                             |
| 桌面服务           | 用户会话中的 StatusNotifierWatcher 与 desktop portal Ping 成功；这不等于应用托盘或快捷键验收通过               |

## M0 检查矩阵

| M0 项目                               | 状态                   | 当前证据或限制                                                                        |
| ------------------------------------- | ---------------------- | ------------------------------------------------------------------------------------- |
| MVP 范围、路线图、验收矩阵和开发约束  | 已验证                 | 初始文档已存在，本次复核并保持 M0 范围                                                |
| Node.js / npm                         | 已验证                 | 实际执行 `node --version`、`npm --version`                                            |
| Rust / Cargo / rustfmt / clippy       | 核心通过，应用阻塞     | 版本命令、`cargo fmt --check` 与核心 clippy 通过；应用 clippy 因系统开发库缺失失败    |
| Tauri Linux 系统依赖                  | 阻塞                   | 缺少编译器、GTK/WebKit 等开发库，且本任务禁止使用 sudo                                |
| 最小应用脚手架和命令入口              | 前端已检查，桌面待验证 | Tauri CLI 2.13.0；前端静态检查、单测和构建通过，不能以文件存在代替桌面启动            |
| 前端生产构建                          | 通过                   | `npm run build`：TypeScript 与 Vite 8.4.0 构建成功                                    |
| 浏览器 E2E                            | 通过（不代表桌面）     | `npm run test:e2e`：Playwright Firefox 1 个场景通过                                   |
| 真实 Tauri 开发启动                   | 阻塞                   | `npm run dev` 在 glib-sys 构建阶段失败，未出现桌面窗口                                |
| 全局快捷键与降级入口                  | 阻塞                   | 上游说明 Linux 仅支持 X11；当前 Wayland 下尚未对 BranchPad 窗口实测，不能预判注册结果 |
| 系统托盘与降级入口                    | 阻塞                   | 未对 BranchPad 托盘实测；宿主服务 Ping 不是验收                                       |
| 普通、空、detached、中文分支只读检测  | 通过                   | 4 个集成测试通过，全部使用临时 Git 仓库并对比状态                                     |
| `.git/HEAD` 外部变化监听              | 通过                   | 监听 `.git` 并过滤 HEAD，连续两次外部切换均在 2 秒超时内收到事件                      |
| 低频轮询与手动刷新兜底                | 通过                   | 轮询与手动刷新集成测试通过，默认轮询间隔 1 秒                                         |
| Markdown 原子写入、重启恢复和失败保护 | 通过                   | 4 个存储测试通过；替换前故障保留旧字节、无正式半文件，重试与重建 Store 恢复成功       |
| 数据目录、仓库 ID、抽屉 ID、格式版本  | 通过                   | 数据目录 2 项、ID/空数据/版本 4 项测试通过；见 [数据契约](DATA_FORMAT.md)             |
| 受管仓库无污染                        | 通过                   | 各 Git 状态、监听及存储操作前后的 `git status --porcelain` 完全一致                   |
| Linux 桌面应用与 `.deb` 构建          | 阻塞                   | `npm run tauri build` 在 release glib-sys 阶段失败，无二进制或 `.deb`                 |

## 实际执行记录

已完成：

```bash
node --version
npm --version
for lib in glib-2.0 gtk+-3.0 webkit2gtk-4.1 javascriptcoregtk-4.1 libsoup-3.0 librsvg-2.0; do
  pkg-config --modversion "$lib"
done
# 上述库均未找到，逐项执行并记录实际错误。

gdbus call --session --dest org.kde.StatusNotifierWatcher \
  --object-path /StatusNotifierWatcher --method org.freedesktop.DBus.Peer.Ping
gdbus call --session --dest org.freedesktop.portal.Desktop \
  --object-path /org/freedesktop/portal/desktop --method org.freedesktop.DBus.Peer.Ping
# 两个用户会话服务均返回 ()；仅作为环境信息。

node --check eslint.config.js
git diff --check
# 通过；JSON 文件另以 JSON.parse 实际解析通过。
```

工具链和前端实际执行：

```bash
npm ci --no-audit --no-fund
# 通过，按锁文件安装 233 个直接及传递开发/运行依赖。

npx tauri --version
npx tauri info
# tauri-cli 2.13.0；Node/Rust 正常，webkit2gtk-4.1 与 rsvg2 开发依赖明确缺失。

npx playwright install firefox
npm run check:frontend
npm run test:unit
npm run build
npm run test:e2e
# 最终通过：3 个 Vitest 单元测试、1 个 Playwright Firefox 场景；前端生产构建成功。
```

前端检查曾真实失败两次并已修正，没有降低规则或删除断言：

- `react-hooks/set-state-in-effect` 指出初始化 effect 同步触发加载状态；改为异步读取后应用结果，并丢弃卸载后的响应。
- 状态文本测试发现 JSX 换行丢失分隔空格；修正界面文本后 3 个测试全部通过。

另在 Kimi Code 内置浏览器打开实际 Vite 页面，DOM 走查确认边界说明完整，点击“重新检查”后按钮恢复可用。随后通过 `vite preview` 对生产构建重复相同走查，结果同样通过。截图接口两次返回 `PAGE_NOT_READY`，因此没有截图证据；临时标签页和预览服务均已关闭。

Rust 核心与桌面最终实际执行结果：

普通系统 PATH 下，最初的 `cargo test`、`npm run check`、`npm run dev` 和 `npm run tauri build` 均在构建脚本链接阶段失败于 `linker cc not found`。诊断性 `rust-lld` 变通产生 SIGSEGV，已删除且未写入项目配置。随后安装经官方 SHA-256 校验的用户级 Zig 0.17.1，使用以下环境重新执行原命令：

```bash
export PATH="$HOME/.local/share/branchpad-tools/bin:$HOME/.local/share/branchpad-tools/node/bin:$HOME/.cargo/bin:$PATH"
export CC="$HOME/.local/share/branchpad-tools/bin/cc"
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER="$HOME/.local/share/branchpad-tools/bin/cc"

npm test
# 通过：3 个 Vitest 单元测试 + 12 个 Rust 核心集成测试；无跳过、无忽略。

npm run check:rust:core
# 通过：rustfmt 与全部核心目标 clippy -D warnings。

npm run check
# 前端和核心 Rust 检查通过；应用 clippy 在 glib-sys / gobject-sys / gdk-sys /
# gio-sys / cairo-sys-rs / gdk-pixbuf-sys 的 pkg-config 检查处失败。

npm run dev
npm run tauri build
# debug 与 release 均在 glib-sys 的 glib-2.0.pc 检查处失败。
# 没有桌面窗口、应用二进制或 .deb；dev 的 Vite 服务在失败后已停止。
```

核心 clippy 曾指出共享测试夹具的 `app_data` 和 `head_commit` 在部分集成测试二进制中未使用；已将数据路径移入存储测试、提交查询内联到 detached 测试。修正后全部核心测试与 `-D warnings` 通过，没有添加 `allow` 或删除测试。

`tauri dev` 首次运行由官方 CLI 下载并校验了 Tauri GStreamer 资产插件，这是开发工具准备流量，不是 BranchPad 业务代码的网络请求或遥测。生产运行网络边界仍需在可构建后单独验收。

## 依赖用途与维护状态

M0 直接依赖均来自官方或持续发布的主流生态项目；npm 版本已从 registry 实时查询，Rust 版本由 Cargo 锁文件固定。核心使用 `notify 8.2.2` 与 `sha2 0.10.9` 的稳定兼容 API，上游均有更新发布；本阶段不为追逐主版本额外改动 API。没有为简单需求加入状态管理、数据库或网络服务。

| 依赖                                     | 用途与必要性                                               | 范围        |
| ---------------------------------------- | ---------------------------------------------------------- | ----------- |
| Tauri 2 / `tauri-plugin-global-shortcut` | 桌面窗口、托盘、全局快捷键；快捷键插件当前要求 Rust >=1.90 | 运行        |
| React / TypeScript                       | 既有架构约束要求的界面与类型安全                           | 运行 / 开发 |
| `notify`                                 | 监听外部工具替换 `.git/HEAD` 产生的文件事件                | 运行        |
| `sha2`                                   | 生成带版本域分隔的稳定仓库和抽屉 ID                        | 运行        |
| Vite / Vitest / Testing Library          | 前端构建、组件和错误路径测试                               | 开发        |
| Playwright                               | 可重复的 Firefox 浏览器 M0 冒烟；不冒充桌面验收            | 开发        |
| ESLint / Prettier                        | 静态检查与统一格式                                         | 开发        |
| `tempfile`                               | 隔离临时 Git 仓库和应用数据目录，不接触私人仓库            | 开发        |

Zig 0.17.1 只是为当前机器缺失的 `cc` 实际使用的用户级验证工具，不属于项目清单、运行依赖或发布依赖。安装 `build-essential` 后应使用系统工具链重新验证，不再依赖这条临时路径。

## 管理员介入

本任务未执行 sudo。当前必须的管理员命令为：

```bash
sudo apt update
sudo apt install build-essential curl wget file libssl-dev libgtk-3-dev \
  libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev
```

安装后还需重新执行真实桌面启动、快捷键、托盘和 `npm run tauri build`。在这些限制解除前，M0 保持“进行中”。

解除阻塞后的复验顺序：

```bash
export PATH="$HOME/.local/share/branchpad-tools/node/bin:$HOME/.cargo/bin:$PATH"
npm ci
npm run check
npm test
npm run test:e2e
npm run build
npm run dev
```

1. 确认主窗口真实出现，状态页数据目录为系统应用数据目录，不是受管仓库。
2. 在当前 Wayland 会话按 `Ctrl+Alt+B`，验证隐藏、再次呼出、聚焦及状态提示；仅凭注册成功不算通过。
3. 若 Wayland 不可用，执行 `GDK_BACKEND=x11 npm run dev` 重测 X11 降级路径，并分别记录结果。
4. 右键托盘图标，实际执行“打开 BranchPad”和“退出”；托盘不可见时验证应用启动器能重新打开主窗口。
5. 关闭并重新启动应用，确认不依赖浏览器预览，也没有因快捷键或托盘失败而无法退出。
6. 最后执行 `npm run tauri build`，只有桌面二进制和 `.deb` 真实生成后才勾选构建验证。

## 已知限制

- 当前只实现 M0 技术探针，不是可添加仓库并编辑抽屉的 MVP。
- Git 路径输出要求 UTF-8；中文分支名已纳入测试，非 UTF-8 路径尚未覆盖。
- detached HEAD 使用提交 ID 作为抽屉身份，M0 不承诺后续 detached 工作流。
- 故障注入覆盖原子替换前失败；断电崩溃、目录同步失败后的界面恢复不属于本次通过范围。
- 浏览器 E2E 只验证界面声明和本地网络边界，不能替代 Linux 桌面验收。
- 上游 [`global-hotkey` Wayland issue](https://github.com/tauri-apps/global-hotkey/issues/28) 说明 Linux 全局快捷键仅支持 X11。当前 GNOME/Wayland 下必须分别实测注册结果与实际按键事件，并验证应用启动器降级入口；仅凭注册成功也不能代替按键走查。
