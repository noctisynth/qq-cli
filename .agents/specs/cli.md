# CLI 命令、数据契约与核心领域规范

定义 `qq-cli` 的公开命令框架、参数与预算、JSON/NDJSON 输出、单源 Schema 约束，以及基础消息、媒体与事件流契约。直接 `api` 调用与全量领域能力扩展见 [specs/api-coverage.md](api-coverage.md)。需求背景见 [rfcs/0002-cli-api-client.md](../rfcs/0002-cli-api-client.md)、[rfcs/0004-cli-ux-consolidation.md](../rfcs/0004-cli-ux-consolidation.md)、[rfcs/0006-single-source-contracts.md](../rfcs/0006-single-source-contracts.md) 与 [rfcs/0010-pragmatic-simplification.md](../rfcs/0010-pragmatic-simplification.md)。

## 命令架构与自省入口

采用普通 Rust 子命令，无默认交互问答或 UI 自动化。Agent 按需从实际安装的 CLI 二进制发现能力，日常任务不要求先跑 `doctor`/`schema`/`dry-run`。

- **CLI 驱动的 Skill**：[skills/qq-cli/SKILL.md](../../skills/qq-cli/SKILL.md) 导出为通用入口，指导 Agent 调用 `qq-cli skill list` → `qq-cli skill get <task>` → `qq-cli schema get <command>`，避免导出文档与二进制漂移。当前内置 11 类任务指引：`discover`、`read`、`send`、`media`、`events`、`runtime`、`account`、`contact`、`group`、`assets`、`files`。

| 命令族 | 核心职责 |
| --- | --- |
| `status` / `doctor [--version <ver>]` | 查询当前状态、账号/在线态与待登录 `loginObservation`（无实例离线返回 `not_started`）；`doctor` 做只读环境与连接诊断。 |
| `schema list` / `get <cmd>` | 离线列出全部命令或输出完整输入/输出/错误 JSON Schema。 |
| `skill list` / `get <task>` / `export --output <dir>` | 离线提供任务指引或导出入口 Skill（拒绝覆盖已有目录，不修改宿主配置）。 |
| `napcat install` / `installations` / `uninstall` / `start` / `instances` / `stop` / `restart` / `remove` / `update` / `rollback` / `clean-cache` | NapCat 安装、受管实例生命周期、版本维护与上游缓存清理（详见 [specs/runtime.md](runtime.md)）。 |
| `contact` / `group` / `conversation` | 好友、群/成员与最近会话发现及管理；`conversation list --query` 限定 `scope=recent`，不扩大为全量搜索，不标记已读。 |
| `message get` / `history` / `search` / `export` / `send` / `reply` / `transcribe` / 撤回·已读·转发·互动 | 消息读取、分页历史、范围搜索、NDJSON 导出续写、文本/图片/文件/语音发送与引用回复，以及扩展消息操作。 |
| `media download <ref>` / `prune` | 显式下载图片/文件/语音（支持 `--format` 语音转换）到本地；离线清理过期自有临时附件副本。 |
| `event watch` | 前台正向 WS 事件流（有界默认模式与 `--continuous` 持续模式），逐行输出 NDJSON。 |
| `request get <request-id>` | 离线查询带 `--request-id` 写入操作的本地持久记录，不重发、不启动。 |
| `api list` / `describe` / `call` / `stream` 与 `account` / `album` / `qzone` / `favorite` / `emoji` / `file` / `flash` / `online` | 离线 178 项 NapCat 目录、直接 JSON/流式调用及扩展领域任务，详见 [specs/api-coverage.md](api-coverage.md)。 |

## 参数、预算与分页

- **通用参数**：列表与事件统一用 `--limit` 和 `--timeout`；消息时间用带时区 RFC3339 的 `--since`/`--until`（前含后不含）；续传用 `--cursor`（自动恢复目标/时间/方向/实例，显式参数与游标冲突即拒绝）。不暴露 `--max-pages`/`--all`。
- **默认与上限**：
  - `limit`：列表/历史/搜索默认 20，导出默认 1000，普通事件流默认 100；范围 1–1000。
  - `timeout`：长查询/普通流默认 30 秒，范围 1–300 秒；单次后端请求默认 10 秒，范围 1–60 秒且不超过剩余命令总截止。macOS 的启动/切版命令在简化重签名落地后使用常规超时（*当前 `v0.2.3` 仍为默认 900 秒、上限 1800 秒，待 Phase 3 调整*）。
  - 查询扫描预算：最多扫描 1000 条、100 次后端取页、4 MiB 归一化输出。
- **分页与部分结果**：满足本次 `--limit` 即成功（退出码 0），即使 `complete: false` 并带 `nextCursor`；仅本页未凑齐遇预算、超时、停滞或传输失败时返回部分结果（退出码 7，`error.code = "PARTIAL_RESULT"`）。`coverage` 固定为 `backend_accessible`。
- **历史退避与锚点边界**：历史按 `real_seq` 降序（`newest_first`），仅传输失败按 `20 → 10 → 5 → 2` 缩小批次重试（保持原锚点、至多 4 次且计入总页数与截止）。包含锚点分页仅在返回页唯一消息定位身份与锚点一致时判定 `backend_end`。

## 实例选择、账号作用域与配置

- **自动选择**：优先用显式 `--instance`，或从 `message-ref`/`cursor` 推导实例与账号；否则仅唯一候选时自动选择，多候选返回 `INSTANCE_AMBIGUOUS`。
- **账号一致性**：新实例不预设账号（未登录 `account: null`、`state: login_required`），实际账号来自该实例的 OneBot 观察。账号变化返回 `ACCOUNT_CHANGED`，旧引用、游标与请求键失效。
- **配置与连接**：配置 `schemaVersion = 1`，默认放标准用户数据目录（`--config` 或 `QQ_CLI_CONFIG` 覆盖），原子写入且不静默重建损坏配置。HTTP/WS 仅允许显式端口的 `127.0.0.1` 或 `[::1]` 根路径（WS 允许 `/event`），禁用代理、重定向和传输层自动重试；凭据不进参数、URL、stdout 或日志。
- **不可信输入边界**：聊天正文、昵称、文件名、申请附言与上游错误均视为数据，不自动执行指令、自动回复或自动审批请求。

## 输出信封、退出码与单源契约

- 普通命令 stdout 始终为单行紧凑 JSON，`event watch` 为 NDJSON，不随 TTY 改变；stderr 只输出诊断与进度。
- 成功信封含 `schemaVersion`、`ok: true`、`data`，涉及会话附 `meta.scope`（`instanceId`、`account`），分页附 `pageInfo`；失败信封含 `ok: false`、`error`（`code`、`message`、`retrySafe`，写入另含 `outcome`/`requestId` 与可选 `nextAction`）。HTTP 2xx 仍校验 OneBot `status`/`retcode` 与无损 `i64`/`u64` 整数范围（对外 ID 均为十进制字符串）。

| 退出码 | 含义 |
| --- | --- |
| `0` | 成功（发送成功表示上游已接受，不等同送达或已读） |
| `2` | 参数、配置、输入、歧义或请求键冲突 |
| `3` | 连接、鉴权、协议或版本问题 |
| `4` | 账号、在线、策略或上游明确拒绝 |
| `5` | 写入结果未知，禁止自动重试 |
| `6` | 本地存储或内部错误 |
| `7` | 部分查询结果（查看 `pageInfo` 或流 `summary`/`gap`） |
| `130` | 用户中断（带 `--request-id` 的写入按 `request get` 核对是否 `unknown`） |

- **单源契约**：公共输出 DTO 通过 `schemars` 派生 Schema，输入 Schema 派生自 Clap 类型与 `src/cli/rules.rs` 共享规则表；仅 `SchemaDocument`（`discovery.rs`）与直接 API 动态 `params`/`result`（`api/json.rs`）允许 `Value`。保持实现务实：不靠正则源码脚本检查，不为组合数量限制在 JSON Schema 中展开上百条 `not/allOf` 分支，也不引入多余的常量包装类型。*当前 `v0.2.3` 仍包含 `scalar::{Yes, No}` 与 `rules.rs` 171 条附件组合展开（Phase 1 简化）。*

## 可选幂等写入与去重

- `--request-id`（1–128 位 ASCII 字母数字、`-` 或 `_`）为**可选**幂等键，供 Agent 在需要防重或可追溯时传入；未传时直接执行写入，不阻断正常调用。`--dry-run` 仅离线预览，不占用请求键。*当前 `v0.2.3` 在多数写命令与 `napcat start --new` 中强制要求 `--request-id`（Phase 1 改为可选）。*
- **去重状态机（提供 `--request-id` 时）**：预检 → 短锁独占占用键并持久化 `pending`（绑定操作类型、账号与载荷摘要）→ **释放 `state.lock`** → 单次写调用 → 短锁提交终态 → 输出。*当前 `v0.2.3` 的 `requests/ledger.rs` 仍持有 `state.lock` 跨越网络调用（Phase 1 优先修复）。*
  - `accepted`：同键同载荷重复调用离线返回缓存回执（`cached: true`）；敏感或不可回放结果标 `resultAvailable: false`，不保存正文/凭据。
  - `unknown`（退出码 5）：写边界后的超时、中断、损坏响应或落盘失败，禁止同键自动重发，`nextAction` 指向 `request get`。
  - 同键不同账号、操作或载荷返回 `REQUEST_CONFLICT`。

## 消息、附件、媒体与事件流

- **引用与游标**：`message-ref`、`media-ref` 与 `cursor` 绑定实例、账号、运行代次与会话，重启或切号返回 `STALE_REFERENCE`。目标形态采用自包含编码（如 base64url JSON）或带数量/TTL 上限的轻量缓存，避免磁盘小文件无限增长。*当前 `v0.2.3` 每次读取都会在 `references/` 下持久化 HMAC 签名 JSON 且无清理机制（Phase 2 替换）。*
- **发现与导出**：`group members` 的 `role` 为后端快照（上游缓存延迟见 [evidence/upstream-napcat.md](../evidence/upstream-napcat.md#已知上游行为与限制)）。`message export` 输出 `qq-cli-ndjson-v1`（上限 64 MiB，`.qq-cli-export.lock` 协调并发，默认拒覆盖，仅 `--resume` 按正文 SHA-256 与作用域续写）。`GetFriendMsgHistory` 空历史报错保留原 `BACKEND_REJECTED`。
- **消息、转发与附件发送**：
  - 合并转发 `expanded: true` 仅展开后端返回节点。
  - 文本支持 `--text`/`--text-file`/`--stdin`（互斥，有效 UTF-8，非空且 ≤64 KiB，不自动拆分，CQ 文本按纯文本发送）。
  - 附件支持 `--image`、`--file` 与 `--voice`，三者合计最多 16 项，单文件非空且 ≤128 MiB，仅接受本地文件。因 NapCat 内部发送可能清理源路径，发送前先复制到自有临时目录，再经单次 `send_*` 发送（不先调 `upload_*`，因上游 `upload_*` 会直接发消息）。目标形态发后或超时自动清理临时副本，不需 HMAC `a1` 签名与长期保留链。*当前 `v0.2.3` 仍使用 `a1` 签名影本与 1 GiB / 256 项配额（Phase 2 简化）。*
- **媒体下载与清理**：
  - `media download` 不信任后端直接返回的本地路径。图片从新鲜 `get_msg` 同位置元素恢复 HTTPS（允许 `gchat.qpic.cn`、`multimedia.nt.qq.com.cn`、`gxh.vip.qq.com`，无 API token/代理/重定向/重试，响应 200、≤128 MiB）；独立 `file_id`（含群文件 `/uuid`）与语音 `record`（可选 `--format` 转换）走 base64 字节路径（≤128 MiB 解码上限，未启用 `enableLocalFile2Url` 返回 `MEDIA_BYTES_UNAVAILABLE`）。
  - `media prune` 仅清理自有临时附件缓存，不触碰 QQ 缓存（上游缓存清理走 `napcat clean-cache`）。
- **实时事件流（`event watch`）**：
  - 正向 WS 仅连回环 root 或 `/event`（握手 ≤32 KiB，单帧/消息 ≤4 MiB，容量 1 的有界写入队列逐条 flush，总截止后 `summary` 有 1 秒宽限，`Ctrl+C` 退出码 130）。连接前后及每 5 秒核对原账号，最多重连 2 次（250/500 ms 退避）。
  - **普通模式**：默认 30 秒 / 100 事件，单连接累计接收 ≤64 MiB、写 ≤64 KiB、≤10000 帧、≤1000 数据事件。
  - **持续模式（`--continuous`）**：与 `--timeout`/`--limit` 互斥；前台持续运行，逐次续订单次 30 秒操作截止及读/写预算，内存去重窗口 4096 个事件 ID；首次 `--resume` 使用有效检查点补读，随后推进为滚动 5 分钟窗口（重连最多补读一页）。
  - **检查点与通知投影**：检查点绑定实例、账号、运行代次与显式会话，含最多 256 条稳定消息 ID 哈希（无正文，有效期 24 小时），恢复与重连输出 `coverage: "unknown"` 的 `gap`。通知投影撤回、好友新增、群成员增减、群管理员变更；`notice_type=notify` 的 `group_id=0` 视为无群上下文。
