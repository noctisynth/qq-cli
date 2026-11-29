# RFC-0009：NapCat 能力扩展与直接 API 调用

状态：已采纳（Accepted；主线领域与直接调用已于 v0.2.0–v0.2.2 离线交付，剩余格式/事件与真机验收见 [TODO.md](../TODO.md)）。现行规范见 [specs/api-coverage.md](../specs/api-coverage.md)。

## 问题与决策

`v0.1.0` 仅覆盖了 NapCat `v4.18.38` 178 个注册 action 中的 16 个；仅靠持续补充领域白名单会长期滞后，而只暴露通用 HTTP 客户端又会丢失受管实例、连接归属与写入防重保障。

决定采用**领域任务命令 + 受检直接 API 调用**双入口，取代 [0002-cli-api-client.md](0002-cli-api-client.md) 中排除 raw action 与群管理的旧边界：

- 将除 8 项 OCR/AI/探针能力外的 168 项基线 action（含语音获取/转文字；`bot_exit`/`set_restart` 由既有 `napcat stop`/`restart` 承担）纳入必要覆盖，按账号、联系人、群管理、消息互动/转发/撤回、收藏/表情、文件/闪传/在线传输/流式、相册、空间、工具与上游缓存清理分领域提供稳定任务入口。
- 提供 `api list` / `api describe` / `api call` / `api stream`，完整复用现有实例选择、签名运行与同 socket 归属、账号核对、权限策略及共享 `--request-id` 防重域；上游未来新增 action 无需 CLI 白名单更新即可尝试，未知 action 保守按写效应管理。
- 允许原创受管适配器（`friend_requests.cjs`）复用固定版本已有会话的 `getBuddyReq`/`onBuddyReqChange` 补齐普通好友申请查询（`contact friend-requests`），不扩展主动加好友或修改上游产物。

## 关键取舍

- 直接 API 的动态 `params`/`result` 作为 [0006-single-source-contracts.md](0006-single-source-contracts.md) 的具名例外限定在 `core/contracts/api/json.rs`，不向其他领域 DTO 放宽或恢复全局 `Value` 桥。
- 凭据与底层工具（Cookie/CSRF/RKey/`send_packet` 等）统一通过 `api call` 显式调用，敏感响应不落盘、不缓存正文；上游未提供的主题/建群接口不虚构。
- v0.2.2 进一步补齐本地音频语音发送（`message send`/`reply --voice`），并将导出 Skill 改为 CLI 驱动发现，避免版本漂移。
