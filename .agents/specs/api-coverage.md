# NapCat 能力覆盖与直接 API 规范

定义基于 [rfcs/0009-api-coverage-and-direct-call.md](../rfcs/0009-api-coverage-and-direct-call.md) 扩展的 NapCat 全量覆盖矩阵、受检直接 API 调用（JSON 与流式）、原创普通好友申请适配器以及语音/缓存/底层工具契约。基线核对自 NapCat `v4.18.38`（提交 `bbd0d2ac` 的 `action/index.ts` 与 `router.ts`）。

## 覆盖范围（178 项注册基线）

| 分类 | 数量 | 说明 |
| --- | ---: | --- |
| 原已接入基线 | 16 | `get_status`/`get_login_info`/`get_version_info`/联系人·群·最近会话/消息读取·历史·转发·发送/图片·文件获取 |
| 新增必要覆盖（R01–R18） | 152 | 覆盖账号、联系人与好友关系、群查询/管理/请求/公告/精华/待办/签到、消息撤回/转发/已读/互动/卡片、收藏与表情、文件目录/流式传输/闪传/在线文件、群相册、QQ 空间/频道、凭据与底层工具、上游缓存清理、语音获取与转文字 |
| 已有生命周期去重 | 2 | `bot_exit`、`set_restart` 由既有 `napcat stop`/`restart` 承担，不另建领域入口，仍保留在 178 项目录中 |
| 暂缓实现 | 8 | `can_send_image`、`can_send_record`、`ocr_image`、`.ocr_image`、`translate_en2zh`、`get_ai_record`、`get_ai_characters`、`send_group_ai_record`（用户仍可经 `api call` 显式调用） |

固定上游中未公开 QQ 主题/皮肤/聊天背景与建群 action，不虚构接口；频道 `get_guild_list`/`get_guild_service_profile` 在固定上游中为空处理器，记为上游缺口。

## 直接 API 调用（`api` 命令族）

复用现有实例选择、签名运行/socket 归属、账号身份校验、权限策略（`read`/`send`/`mediaDownload`/`targets`）与共享 `--request-id` 防重域；不接受任意外部 URL、端口、令牌或 WebUI 路径。

- **`api list` / `api describe <action>`**：完全离线。目录维护 178 项固定注册名，标注效应分类（`read`/`write`/`unknown`）、目标规则、是否敏感结果（`sensitiveResult`）、上游兼容占位说明（`compatibilityOnly`/`resultNote`）及派生 `parameterSchema`（未冻结项标 `parametersKnown: false`）。未知 action 返回 `known: false` 与保守写效应，不伪造字段，不阻断后续 `call`。
- **`api call <action> [--params-file <file> | --stdin] [--request-id <key>] [--dry-run] [--timeout <s>]`**：
  - `<action>` 为 1–128 字节 ASCII 协议名（字母、数字、`_` 及可选单个前导 `.`；禁止路径分隔符、百分号编码、空白、控制字符、`:` 与 `..`），兼容大小写（如 `ArkSharePeer`）。已知 `_async`/`_rate_limited` 后缀按基础名分类，但异步确认不等同最终完成。
  - 参数源互斥，省略时默认 `{}`；严格校验语法、精确数值与重复键。
  - 未知 action 默认按写效应处理（禁止用 `get_` 前缀推定只读），必须带 `--request-id` 走前置意图与防重；受限 `targets` 无法证明范围时拒绝调用。
  - 动态 `params`/`result` 仅限 `core/contracts/api/json.rs` 协议边界，保真上游 `status`/`retcode`/`data` 与未知字段；不向其他领域 DTO 扩散。
- **`api stream <action>`**：有界原生流式入口，经 `transport/stream` 与 `owned_wire` 逐帧回调并受共享请求键、身份与分块预算约束；`file stage` 与流式下载在领域层核对上传确认与下载完成。

## 扩展领域能力要点

- **账号、联系人与群（R01–R05）**：
  - `account`：昵称/头像/个性签名/在线状态/DIY 状态/点赞列表/机型（上游 `get_online_clients`/`_get_model_show` 等兼容占位显式标注）。
  - `contact`：在保留 `list`/`get` 好友范围基础上，新增陌生人资料（`profile`）、分类好友（`categories`）、单向好友（`unilateral`）、备注（`remark`）、删除（`remove [--block] [--both]`）、点赞/戳一戳/卡片/输入状态、可疑申请（`requests`/`accept-doubt`，因上游可疑接口无拒绝分支不伪造拒绝）与普通好友审批（`respond`）。
  - `group`：群扩展信息/详情/分享链/荣誉/禁言列表/@全体余量、踢人/禁言/全员禁言/管理员/群名片/群名/退群/头衔/头像/备注/加群策略与权限、加群请求查询与审批、群公告/精华快照/待办/签到。
- **普通好友申请查询适配器（`contact friend-requests`）**：
  - NapCat 固定基线缺少普通好友申请查询 action；允许原创受管适配器 `friend_requests.cjs` 在已初始化的同一 session 与既有受管 OneBot HTTP 端口上注册 `POST /qq_cli_get_friend_requests`（严格 `{}` 载荷与精确 Bearer 鉴权，不改上游文件、不开新端口）。
  - 调用 `getBuddyService().getBuddyReq()` 与 `onBuddyReqChange`，仅投影 `isInitiator=false`、`isDecide=false`、`reqType=1`、`isDoubt=false` 的待处理入站申请，原样输出 `flag = reqTime`、`uid`、`nickname`、`message`（重复 `reqTime` 或无效字段拒绝，避免 `contact respond` 审批错行）。底层行上限 10000，始终标 `complete: false`；`uid` 不能当 QQ 号，受限 `targets` 时拒绝查询与裸 flag 审批。
  - 原生查询超时或抛错后在该进程内禁用此通道，防止迟到且无关联 ID 的回调串入后续查询。
  - Windows 新准备使用 `r1 templateVersion = 2` 绑定 `friend_loader.cjs` + `friend_requests.cjs`（旧 `templateVersion = 1` 保持原入口）；macOS 将 `friend_requests.cjs` 纳入 4 文件适配组摘要与发布核验。
- **消息扩展与语音（R06–R09、R18）**：
  - 消息撤回（`delete_msg`）、标记已读、单条与合并转发（显式自复制作用域）、表情回应与回应列表、Ark 卡片与来源绑定按钮、收藏摘要与自定义表情导入（内容绑定快照）。
  - 语音下载：`media download <f1> --output <file> [--format original|mp3|amr|wma|m4a|spx|ogg|wav|flac]`（映射 `get_record`，`--format` 仅限 `record` 段，转换结果按实际字节计数）。
  - 语音转文字：`message transcribe <m1> --request-id <key> [--dry-run]`（映射 `fetch_ptt_text`，触发上游 `translatePtt2Text` 故归为写操作；仅非空文本记 `accepted` 且仅当次输出，不将转写文本落盘；原生失败/空文本/超时均记 `unknown`）。
  - 语音发送：`message send`/`reply --voice <file>`（v0.2.2 新增，本地音频发为 QQ 语音，与 `--image`/`--file` 共享 16 项上限与 `a1` 影本防重）。
- **文件、闪传、在线传输、相册与空间（R10–R15）**：
  - `file`（群/私聊目录、上传、移动/重命名/删除、分块暂存与受检 URL）、`flash`（闪传任务创建/查询/列表/解析/下载，使用 `attachments/tree` 有界目录快照，允许未命名闪传保留空 `name`）、`online`（私聊在线文件/目录发送、列表、接收/拒绝/取消；原生 `msgId`/`elementId` 不签发 `m1`/`f1`，`send` 轮询超时或原生 `result=-1` 记 `unknown`）、`album`（群相册列表/媒体/点赞/评论/上传图片与视频）、`qzone`（发/删空间动态）。
- **凭据/底层工具（R16）与上游缓存清理（R17）**：
  - R16 的 11 项工具统一经 `api call` 显式调用，不另建同义领域命令；`send_packet` 为写操作，其余 10 项为只读；Cookie/CSRF/ClientKey/RKey 7 项标 `sensitiveResult`（原始参数、凭据响应与 packet 字节均不入 ledger/日志；全账号凭据与 `send_packet` 在 `targets` 受限时拒绝）；`check_url_safely` 在上游固定返回 `level: 1`，标 `compatibilityOnly`。
  - `napcat clean-cache --request-id <key> [--dry-run]` 映射 `clean_cache`（上游非递归逐项 unlink `NapCatTempPath` 与 `nt_data` 下媒体/日志直属文件，部分失败只写上游日志），受限 `targets` 拒绝，回执始终标 `cleanupVerified: false`。
