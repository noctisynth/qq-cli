# RFC-0002：面向 coding agent 的 QQ CLI 需求

状态：已采纳（Accepted；范围后续由 [0009-api-coverage-and-direct-call.md](0009-api-coverage-and-direct-call.md) 扩展）。现行规范见 [specs/cli.md](../specs/cli.md) 与 [specs/api-coverage.md](../specs/api-coverage.md)，未完成验收见 [TODO.md](../TODO.md)。

## 问题与目标

Agent 需要以稳定、低调用成本、可机器判定的方式操作个人 QQ，同时让用户继续正常使用官方 QQ 窗口。选定采用 Rust CLI：Agent 与用户共享同一会话，后台读写不抢鼠标、键盘或焦点，CLI 退出不关闭 QQ；不依赖 LiteLoader、不修改或 fork NapCat、不以独立机器人或第二会话冒充共享会话。

## 核心需求范围

- 离线 `schema` / `skill` 自省；帮助、默认值、错误与 `nextAction` 适配 coding agent 按需读取。
- 固定版本 NapCat 安装、多实例与显式维护（详见 [0003-managed-runtime.md](0003-managed-runtime.md) 与 [0004-cli-ux-consolidation.md](0004-cli-ux-consolidation.md)）。
- 好友、群/成员、最近会话的发现与资料读取，保持各自查询范围不混淆。
- 私聊/群消息读取、分页历史、范围搜索、导出续写与受限合并转发展开。
- 文本、引用回复、群提及、图片、文件与语音发送，请求去重与未知结果离线查询。
- 受检媒体下载与仅清理自有缓存；有界及显式持续事件流、缺口说明与恢复。
- 多账号作用域隔离，以及 Codex / OpenCode 宿主的完整任务闭环。

## 取舍与非目标

- 通过紧凑 JSON/NDJSON、合理默认值、消息引用推导和按需帮助降低调用成本，不要求每次先跑 `doctor`/`schema`/`dry-run`。
- 不暴露 `profile`/托管模式切换、公开绑定/改绑、QQ 密码、营销或自动回复。（原排除的直接 raw action 与群管理已由 [0009-api-coverage-and-direct-call.md](0009-api-coverage-and-direct-call.md) 纳入受检范围。）
- 不用 UI 自动化替代业务 API；不承诺覆盖全部 QQ 功能、无限云端历史、永久兼容或免封。
- 外部端点接入暂无已确认需求。

## 验收标准

- 公共命令、实际输出、派生 Schema 与内置 Skill 保持一致，范围内能力不得用 `NOT_IMPLEMENTED` 占位。
- 未知或部分结果必须显式可判定，副作用不明时禁止自动重试。
- Windows 与 macOS 分别完成功能、可靠性、用户文档与 Codex/OpenCode 闭环验收后视为完整交付。
