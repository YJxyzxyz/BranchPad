# M0 技术与数据验证记录

## 结论与范围

- 状态：**完成（人工复核与范围确认已完成，证据见 [PR #1](https://github.com/YJxyzxyz/BranchPad/pull/1)）。**
- 任务分支：`chore/m0-toolchain`。
- 验证日期：2026-11-29。
- 对应验收：M0 技术验证；不提前宣告任何 `BP-*` 通过。
- 用户场景：确认 BranchPad 的桌面技术、Git 只读检测和本地数据格式有真实可执行基础。
- 本次不做：仓库管理闭环、自动抽屉切换、命令/链接管理、账号、云同步、AI/Agent、命令执行或发布。

源代码验证提交 SHA：`2a1d4970a75495eec695177c9efd52444923bc3a`。初次验证和系统依赖安装后的全部复验均在同一源码状态上执行；后续文档提交不改变实现。

范围更新后的最终验证提交 SHA：`b8cac4614c1088a261459f9cd03d4df1d1230e58`。移除全局快捷键后的检查、测试、构建与生产冒烟均在该源码状态上执行。

## 范围更新与人工复核（2026-11-30）

- 用户报告人工验证已完成，并批准合入 [PR #1](https://github.com/YJxyzxyz/BranchPad/pull/1)。
- 用户明确后续不考虑全局快捷键。已移除 `tauri-plugin-global-shortcut`、`Ctrl+Alt+B` 处理器和界面状态；应用启动器、托盘及后续单实例机制承担打开与呼出。
- BP-013 已改为“应用启动与窗口呼出”，不再要求全局快捷键。本文早期快捷键失败记录仅用于说明范围调整原因，不是后续待办。
- M0 退出条件已满足；M1 尚未开始，完整 MVP 和其他 `BP-*` 不因此提前通过。

### 范围更新后的最终验证

- `npm run check`、`npm test`（3 个前端单元测试 + 12 个核心集成测试）、`npm run test:e2e`（1 个场景）和 `npm run tauri build` 全部通过。
- 移除插件后的 release 与 `.deb`（1.72 MiB）成功生成，SHA-256 为 `a1001703adff0e7bc507b323ca2e61698c4054656be94d8f073ac823c420d612`。
- 最终生产窗口不再显示全局快捷键或 `Ctrl+Alt+B`，托盘显示已创建；资源仅为 `tauri://localhost` 本地 JS/CSS，托盘退出状态码为 0。

## 环境

| 项目               | 实测值                                                                                                               |
| ------------------ | -------------------------------------------------------------------------------------------------------------------- |
| 操作系统           | Ubuntu 26.04.1 LTS，Linux x86_64                                                                                     |
| 桌面 / 显示服务器  | GNOME Shell 50.1（Ubuntu）/ Wayland                                                                                  |
| 显示会话           | `DISPLAY=:0`，`WAYLAND_DISPLAY=wayland-0`，用户 D-Bus 会话可用                                                       |
| Git                | 2.53.0                                                                                                               |
| Node.js / npm      | 22.23.5 / 10.9.9，用户级安装                                                                                         |
| Rust / Cargo       | 1.100.1 / 1.100.1；rustfmt 1.11.0、clippy 0.1.100，stable 用户级安装                                                 |
| Tauri              | 2.13.0；wry 0.58.2，tauri-build 2.8.0；全局快捷键插件已移除                                                          |
| Tauri Linux 开发库 | glib 2.88.0、GTK 3.24.52、WebKitGTK/JavaScriptCoreGTK 2.52.6、libsoup 3.6.6、librsvg 2.61.3 等均通过 pkg-config 检查 |
| 其他构建前提       | GCC 15.2.0、GNU Make 4.4.1、`build-essential` 已安装；最终复验使用系统工具链，不使用 Zig                             |
| GUI 自动化         | libxdo/XTEST、GNOME D-Bus、WebKit HTTP inspector；截图与 Shell Introspect 被系统策略拒绝                             |
| 桌面服务           | BranchPad StatusNotifier 对象、菜单与退出已实测；人工复核已完成                                                      |     |

## M0 检查矩阵

| M0 项目                               | 状态               | 当前证据或限制                                                                  |
| ------------------------------------- | ------------------ | ------------------------------------------------------------------------------- |
| MVP 范围、路线图、验收矩阵和开发约束  | 已验证             | 初始文档已存在，本次复核并保持 M0 范围                                          |
| Node.js / npm                         | 已验证             | 实际执行 `node --version`、`npm --version`                                      |
| Rust / Cargo / rustfmt / clippy       | 通过               | 系统 GCC 下完整 `npm run check` 通过，覆盖全部核心与应用目标                    |
| Tauri Linux 系统依赖                  | 通过               | `tauri info` 环境项全部通过，完整应用编译、链接与打包成功                       |
| 最小应用脚手架和命令入口              | 通过               | 真实开发窗口和解包 release 均启动成功，前端静态检查与构建通过                   |
| 前端生产构建                          | 通过               | `npm run build`：TypeScript 与 Vite 8.4.0 构建成功                              |
| 浏览器 E2E                            | 通过（不代表桌面） | `npm run test:e2e`：Playwright Firefox 1 个场景通过                             |
| 真实 Tauri 开发启动                   | 通过               | Wayland 和 X11-on-Wayland 开发窗口均真实启动，DOM 状态正确                      |
| 窗口呼出与备用入口                    | 通过（人工复核）   | 用户已完成人工验证；全局快捷键已移出范围，使用应用启动器、单实例机制与托盘      |
| 系统托盘与降级入口                    | 通过（人工复核）   | 用户报告人工验证已完成；托盘打开、退出与再次启动流程已复核                      |
| 普通、空、detached、中文分支只读检测  | 通过               | 4 个集成测试通过，全部使用临时 Git 仓库并对比状态                               |
| `.git/HEAD` 外部变化监听              | 通过               | 监听 `.git` 并过滤 HEAD，连续两次外部切换均在 2 秒超时内收到事件                |
| 低频轮询与手动刷新兜底                | 通过               | 轮询与手动刷新集成测试通过，默认轮询间隔 1 秒                                   |
| Markdown 原子写入、重启恢复和失败保护 | 通过               | 4 个存储测试通过；替换前故障保留旧字节、无正式半文件，重试与重建 Store 恢复成功 |
| 数据目录、仓库 ID、抽屉 ID、格式版本  | 通过               | 数据目录 2 项、ID/空数据/版本 4 项测试通过；见 [数据契约](DATA_FORMAT.md)       |
| 受管仓库无污染                        | 通过               | 各 Git 状态、监听及存储操作前后的 `git status --porcelain` 完全一致             |
| Linux 桌面应用与 `.deb` 构建          | 通过               | release 与 1.82 MiB `.deb` 成功生成；临时解包启动、托盘退出和本地资源检查通过   |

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

| 依赖                            | 用途与必要性                                    | 范围        |
| ------------------------------- | ----------------------------------------------- | ----------- |
| Tauri 2                         | 桌面窗口与托盘；当前验证基线为 Rust >=1.90      | 运行        |
| React / TypeScript              | 既有架构约束要求的界面与类型安全                | 运行 / 开发 |
| `notify`                        | 监听外部工具替换 `.git/HEAD` 产生的文件事件     | 运行        |
| `sha2`                          | 生成带版本域分隔的稳定仓库和抽屉 ID             | 运行        |
| Vite / Vitest / Testing Library | 前端构建、组件和错误路径测试                    | 开发        |
| Playwright                      | 可重复的 Firefox 浏览器 M0 冒烟；不冒充桌面验收 | 开发        |
| ESLint / Prettier               | 静态检查与统一格式                              | 开发        |
| `tempfile`                      | 隔离临时 Git 仓库和应用数据目录，不接触私人仓库 | 开发        |

Zig 0.17.1 只是为当前机器缺失的 `cc` 实际使用的用户级验证工具，不属于项目清单、运行依赖或发布依赖。安装 `build-essential` 后已全部改用系统工具链复验，不再依赖这条临时路径。

## 管理员介入与复验

本任务未执行 sudo。初次阻塞所需的管理员命令为：

```bash
sudo apt update
sudo apt install build-essential curl wget file libssl-dev libgtk-3-dev \
  libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev
```

用户安装后，pkg-config 和 `tauri info` 已确认依赖齐全，最终复验全部使用系统 GCC，不再使用 Zig。

## 系统依赖安装后的复验

### 标准检查与构建

```bash
export PATH="$HOME/.local/share/branchpad-tools/node/bin:$HOME/.cargo/bin:$PATH"
npm run check
# 通过：前端、核心 Rust、应用 Rust 全部通过，包含应用 clippy -D warnings。

npm test
# 通过：3 个 Vitest 单元测试 + 12 个 Rust 核心集成测试。

npm run test:e2e
# 通过：1 个 Playwright Firefox 场景。

npm run build
# 通过：TypeScript 与 Vite 生产构建。

npm run tauri build
# 通过：release 二进制和 BranchPad_0.0.0_amd64.deb（1.82 MiB）。
```

安装包 SHA-256：

```text
43d424ecb38afeadc5a32c653cea8ae78260567459cd8972d119e102e6fcc001
```

### 真实桌面与生产冒烟（范围更新前）

- 执行 `npm run dev`，Wayland 开发二进制成功启动；随后执行 `GDK_BACKEND=x11 npm run dev`，X11-on-Wayland 窗口也成功启动。
- 通过仅限本机的 `WEBKIT_INSPECTOR_HTTP_SERVER=127.0.0.1:9223` 读取真实 DOM：两种后端均显示快捷键“已注册”、托盘“已创建”，数据目录为 `/home/shaw/.local/share/com.branchpad.dev`。该调试端口仅用于验收，默认不启用。
- 通过 StatusNotifierWatcher 和 `com.canonical.dbusmenu` 读取到标题 `branchpad` 及菜单“打开 BranchPad”（ID 2）和“退出”（ID 3），不是仅检查宿主服务是否存在。
- 临时解包 `.deb` 后直接启动其中的 release 二进制，Wayland 生产窗口显示相同正确状态；资源仅为 `tauri://localhost` 的 JS/CSS，无远程资源请求。托盘退出使进程以状态码 0 结束。
- GNOME Screenshot 和 Shell Introspect 接口均被系统策略拒绝，因此没有截图证据；验收证据来自真实 DOM、窗口属性、D-Bus 菜单和进程状态。

### 历史：已移除的快捷键与早期托盘测试

- 在 Wayland 和 X11-on-Wayland 下分别使用 libxdo 窗口序列与 XTEST 发送 `Ctrl+Alt+B`，`document.visibilityState` 均保持 `visible`。临时处理器日志没有收到任何事件，已排除匹配条件问题并删除诊断日志。
- `/dev/uinput` 仅 root 可写，未进行内核级/物理按键注入。当时只能判定注册成功但合成按键行为不可用，不能按原快捷键方案通过；该方案现已按用户决定移除。
- X11 窗口最小化后为 `hidden`，点击托盘“打开 BranchPad”后仍为 `hidden` 且未聚焦，故当时自动走查不能判定托盘打开通过；随后用户已完成人工复核。
- 保持上述状态再次启动 BranchPad，实际出现第二个主窗口，证明“再次启动打开主窗口”的备用入口有效；同时确认当前允许多实例，后续桌面体验阶段需处理该限制。
- 各实例均通过托盘“退出”正常关闭。最终无 BranchPad 进程，1420、9222、9223、9224 端口均未监听。

## 已知限制

- 当前只实现 M0 技术探针，不是可添加仓库并编辑抽屉的 MVP。
- Git 路径输出要求 UTF-8；中文分支名已纳入测试，非 UTF-8 路径尚未覆盖。
- detached HEAD 使用提交 ID 作为抽屉身份，M0 不承诺后续 detached 工作流。
- 故障注入覆盖原子替换前失败；断电崩溃、目录同步失败后的界面恢复不属于本次通过范围。
- 浏览器 E2E 只验证界面声明和本地网络边界，不能替代 Linux 桌面验收。
- 全局快捷键已按用户决定移出产品范围，不再作为后续功能或验收项；BP-013 改为验证应用启动器或单实例机制打开并聚焦已有窗口。
- 再次启动作为备用入口会创建第二个实例，而不是聚焦既有实例；M3 应评估单实例和可靠的窗口恢复策略。
- 本文及验证证据已记录在 [PR #1](https://github.com/YJxyzxyz/BranchPad/pull/1)；用户已确认人工验证完成并批准合入，M0 完成。
