# BranchPad M0 数据契约

本文定义技术与数据验证阶段实际实现的目录、ID 和格式。它不是完整 MVP 的迁移承诺；格式变更必须显式提升版本并提供兼容策略。

## 应用数据目录

Tauri 使用应用标识 `com.branchpad.dev` 解析系统应用数据目录。Linux 上为：

- 设置了绝对路径 `$XDG_DATA_HOME` 时：`$XDG_DATA_HOME/com.branchpad.dev/`；
- 否则：`$HOME/.local/share/com.branchpad.dev/`。

核心 `DataStore` 由调用方传入该根目录，便于测试注入临时目录。应用不向受管 Git 仓库写入设置、索引、笔记、缓存或日志。

## 仓库 ID

仓库 ID 是 Git 返回的 canonical worktree 根路径与版本化域分隔字符串的 SHA-256，编码为 64 个小写十六进制字符：

```text
SHA256("branchpad\0repository\0v1\0" + canonical_worktree_root_bytes)
```

ID 使用本地路径而不是 remote URL，因此不同本地克隆完全隔离；移动或重命名仓库会获得新 ID。ID 只用于定位数据，不是密码或安全凭证。

## 分支键与抽屉 ID

分支键保留完整 Git 身份，避免仅使用显示名称造成歧义：

| HEAD 状态            | 分支键                           |
| -------------------- | -------------------------------- |
| 普通分支             | `branch:refs/heads/<完整分支名>` |
| 空仓库的 unborn HEAD | `branch:refs/heads/<完整分支名>` |
| detached HEAD        | `detached:<完整提交对象 ID>`     |

抽屉 ID 为：

```text
SHA256("branchpad\0pad\0v1\0" + repository_id + "\0" + branch_key_utf8)
```

同名分支在不同仓库中拥有不同抽屉。分支删除不会触发任何数据删除；同名分支重建后仍使用同一个分支键和抽屉 ID。

## 文件布局与版本

当前格式版本为 **1**，每个抽屉是一个可直接阅读的 UTF-8 Markdown 文件：

```text
<app-data>/
└── repositories/
    └── <repository-id>/
        └── pads/
            └── <pad-id>/
                └── pad.md
```

`pad.md` 示例：

```markdown
---
branchpad-format-version: 1
branch-key: branch:refs/heads/功能/演示
---

# 当前任务

这里只放虚拟验收内容。
```

前置元数据用于版本和身份校验，正文原样保留，包括空行与末尾换行。读取器拒绝缺失元数据、空分支键和未知格式版本，不把无法识别的文件静默当成空抽屉。

设置与仓库索引在 M0 尚未实现，不预先创建虚构的 JSON 文件。

## 原子写入与失败语义

保存过程为：

1. 校验两个 ID 均为 64 个小写十六进制字符，拒绝路径分隔符、相对路径和绝对路径注入。
2. 在 `pad.md` 所在目录创建唯一临时文件，完整写入 UTF-8 内容并调用文件 `sync_all`。
3. 使用同目录 `rename` 原子替换正式文件。
4. 打开并同步父目录，尽量持久化目录项变更。

替换前发生写入或故障注入错误时，旧 `pad.md` 不变，临时文件被清理。M0 实测的是“完整写入临时文件后、原子替换前失败”的注入点；崩溃恢复、替换后的目录同步失败界面和自动重试属于后续数据安全工作，不能据此宣称 BP-016 已通过。

## 只读与网络边界

Git 查询直接启动 `git --no-optional-locks -C <path>`，仅使用 `rev-parse`、`symbolic-ref` 和 `show-ref`，不经过 shell，不执行写操作。测试夹具为了构造场景会执行 `init`、`commit`、`switch` 和 `checkout`，这些命令不属于应用查询路径。

运行时没有账号、云同步、遥测、广告或命令条目执行路径。前端不加载远程字体、脚本或图片；唯一网络访问应是用户后续主动打开的 `http`/`https` 链接，该功能不属于 M0。
