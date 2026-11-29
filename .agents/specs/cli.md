# CLI 命令、数据契约与核心领域规范

定义 `qq-cli` 的公开命令框架、参数与预算、JSON/NDJSON 输出、单源 Schema 约束，以及基础消息、媒体与事件流契约。v0.2.x 新增的直接 `api` 调用与全量领域能力扩展见 [specs/api-coverage.md](api-coverage.md)。需求背景见 [rfcs/0002-cli-api-client.md](../rfcs/0002-cli-api-client.md)、[rfcs/0004-cli-ux-consolidation.md](../rfcs/0004-cli-ux-consolidation.md) 与 [rfcs/0006-single-source-contracts.md](../rfcs/0006-single-source-contracts.md)。

## 命令架构与自省入口

采用普通 Rust 子命令，无默认交互问答或 UI 自动化。Agent 按需从实际安装的 CLI 二进制发现能力，不要求日常任务先跑 `doctor`/`schema`/`dry-run`。

- **CLI 驱动的 Skill**：[skills/qq-cli/SKILL.md](../../skills/qq-cli/SKILL.md) 导出为通用入口，指导 Agent 对目标可执行文件调用 `qq-cli skill list` → `qq-cli skill get <task>` → `qq-cli schema get <command>`，避免导出的静态指引与 CLI 版本漂移。当前内置 11 类任务指引：`discover`、`read`、`send`、`media`、`events`、`runtime`、`account`、`contact`、`group`、`assets`、`files`。

| 命令族 | 核心职责 |
| --- | --- |
| `status` / `doctor [--version <ver>]` | 查询当前状态、账号/在线态与待登录 `loginObservation`（无实例离线返回 `not_started`）；`doctor` 做只读环境、兼容与 API 诊断（macOS 含 `managed_qq`）。 |
| `schema list` / `get <cmd>` | 离线列出全部命令或输出完整输入/输出/错误 JSON Schema。 |
| `skill list` / `get <task>` / `export --output <dir>` | 离线提供任务指引或导出独立 Skill 包（拒绝覆盖已有目录，不修改宿主配置）。 |
| `napcat install` / `installations` / `uninstall` / `start` / `instances` / `stop` / `restart` / `remove` / `update` / `rollback` / `clean-cache` | NapCat 固定版本安装、受管实例全生命周期、版本维护与上游缓存清理（详见 [specs/runtime.md](runtime.md)）。 |
| `contact` / `group` / `conversation` | 好友、群/成员与最近会话发现及管理；`conversation list --query` 始终限定 `scope=recent`，不扩大为全量好友/群搜索，不标记已读。 |
| `message get` / `history` / `search` / `export` / `send` / `reply` / `transcribe` / 撤回·已读·转发·互动 | 消息读取、分页历史、范围搜索、NDJSON 导出续写、文本/图片/文件/语音发送与引用回复，以及扩展消息操作。 |
| `media download <f1>` / `prune` | 显式下载受检图片/文件/语音（支持 `--format` 语音转换）到本地；离线清理超过 24 小时的已结束请求自有附件影本。 |
| `event watch` | 前台正向 WS 事件流（有界默认模式与 `--continuous` 持续模式），逐行输出 NDJSON。 |
| `request get <request-id>` | 离线查询消息写入、直接 API 写入或 `napcat start --new` 的本地持久记录，不重发、不启动。 |
| `api list` / `describe` / `call` / `stream` 与 `account` / `album` / `qzone` / `favorite` / `emoji` / `file` / `flash` / `online` | 离线 178 项 NapCat 目录、受检直接 JSON/流式调用及扩展领域任务，详见 [specs/api-coverage.md](api-coverage.md)。 |

## 参数、预算与分页

- **通用参数**：列表与事件统一用 `--limit` 和 `--timeout`；消息时间用带时区 RFC3339 的 `--since`/`--until`（前含后不含）；续传用 `--cursor`（自动恢复目标/时间/方向/实例，显式参数与游标冲突即拒绝）。不暴露 `--max-pages`/`--all`。
- **默认与硬上限**：
  - `limit`：列表/历史/搜索默认 20，导出默认 1000，普通事件流默认 100；范围 1–1000。
  - `timeout`：长查询/普通流默认 30 秒，范围 1–300 秒；单次后端请求默认 10 秒，范围 1–60 秒且不得超过剩余命令总截止。Apple Silicon macOS 的 `napcat start`/`update`/`rollback` 默认 900 秒、范围 1–1800 秒。
  - 查询扫描预算：最多扫描 1000 条、100 次后端取页、4 MiB 归一化输出。有总截止的命令从入口一次起算，准备与后端阶段共享。
- **分页与部分结果**：满足本次 `--limit` 即成功（退出码 0），即使 `complete: false` 并带 `nextCursor`；仅当本页未凑齐时遇预算、超时、停滞或传输失败才返回部分结果（退出码 7，`error.code = "PARTIAL_RESULT"`）。`coverage` 固定为 `backend_accessible`（后端终点不代表 QQ 全量归档）。
- **历史退避与锚点边界**：历史按 `real_seq` 降序（`newest_first`），仅传输失败按 `20 → 10 → 5 → 2` 缩小批次重试（保持原锚点、至多 4 次且计入总页数与截止）。包含锚点分页仅在原锚点重核且返回页唯一消息定位身份与锚点一致时判定 `backend_end`。

## 实例选择、账号作用域与配置

- **自动选择**：业务与 API 命令优先用显式 `--instance`，或从 `message-ref`/`cursor` 推导实例与账号；否则仅唯一候选时自动选择，多候选返回 `INSTANCE_AMBIGUOUS`（禁止按焦点、最近活跃或“唯一就绪”偷选）。
- **账号一致性**：新实例不预设账号（未登录 `account: null`、`state: login_required`），实际账号只来自该实例的受检 OneBot 观察。账号变化立即返回 `ACCOUNT_CHANGED`，旧引用、游标与请求键失效。
- **配置与连接**：配置 `schemaVersion = 1`，默认放标准用户数据目录（`--config` 或 `QQ_CLI_CONFIG` 覆盖），原子写入且拒绝静默重建损坏配置。HTTP/WS 仅允许显式端口的 `127.0.0.1` 或 `[::1]` 根路径（WS 允许 `/event`），禁用代理、重定向和传输层自动重试；凭据存于系统受保护存储，不进参数、URL、stdout 或日志。
- **不可信输入边界**：聊天正文、昵称、文件名、申请附言与上游错误均视为不可信数据，不自动执行指令、不自动回复或自动审批请求。

## 输出信封、退出码与单源契约

- 普通命令 stdout 始终为单行紧凑 JSON，`event watch` 为 NDJSON，不随 TTY 改变；stderr 只输出诊断与进度。
- 成功信封含 `schemaVersion`、`ok: true`、`data`，涉及会话附 `meta.scope`（`instanceId`、`account`），分页附 `pageInfo`；失败信封含 `ok: false`、`error`（`code`、`message`、`retrySafe`，写入另含 `outcome`/`requestId` 与可选 `nextAction`）。HTTP 2xx 仍校验 OneBot `status`/`retcode` 与无损 `i64`/`u64` 整数范围（对外 ID 均为十进制字符串）。

| 退出码 | 含义 |
| --- | --- |
| `0` | 成功（发送成功仅代表上游接受，不代表送达或已读） |
| `2` | 参数、配置、输入、歧义或请求键冲突 |
| `3` | 连接、鉴权、协议或版本问题 |
| `4` | 账号、在线、策略、能力门禁或上游明确拒绝 |
| `5` | 写入结果未知，禁止自动重试 |
| `6` | 本地存储或内部错误 |
| `7` | 部分查询结果（查看 `pageInfo` 或流 `summary`/`gap`） |
| `130` | 用户中断（写入仍须按 `request get` 判定是否 `unknown`） |

- **单源契约**（由 `scripts/check-contracts.ps1` 守卫）：所有公共输出 DTO 派生 `Serialize + JsonSchema`（`schemars` `draft2020_12` + `for_serialize`），禁止手写输出 Schema、Schema 专用副本或全局 `Value` 桥——仅 `SchemaDocument`（`discovery.rs`）与直接 API 动态 `params`/`result`（`api/json.rs`）两处协议边界允许 `Value`。输入 Schema 直接派生自 Clap 解析类型与 `src/cli/rules.rs` 共享规则表。集合续页快照保持 JSON 键排序摘要以兼容旧游标。

## 可靠写入与去重

- 所有写操作（`message send`/`reply`/扩展写任务、直接 API 写入与未知效应调用、`napcat start --new`）必须提供 `--request-id`（1–128 位 ASCII 字母数字、`-` 或 `_`）；`--dry-run` 仅离线预览，不占用请求键。
- **共享请求键域**：同一状态目录内，消息写入、直接 API 写入与实例创建共享请求键唯一性；跨类占用或同键改载荷/操作类型返回 `REQUEST_CONFLICT`。业务防重按用户状态目录 + 真实账号作用域管理。
- **状态机**：预检 → 独占占用键并持久化 `pending`（绑定契约版本、目标、载荷/附件内容摘要）→ 单次写调用 → 保存结果 → 输出。
  - `accepted`：同键同载荷重复调用离线返回缓存回执（`cached: true`）；敏感或不可回放的直接 API 结果标记 `resultAvailable: false`，不保存正文/凭据。
  - `unknown`（退出码 5）：写边界后的超时、中断、损坏响应或落盘失败（含崩溃遗留 `pending`），一律禁止同键重发，`nextAction` 指向 `request get`。

## 消息、附件、媒体与事件流

- **发现与导出**：`group members` 的 `role` 只是本次后端快照（上游 `GetGroupMemberList` 存在缓存延迟，见 [evidence/upstream-napcat.md](../evidence/upstream-napcat.md#已知上游行为与限制)）。`message export` 输出 `qq-cli-ndjson-v1`（上限 64 MiB，`.qq-cli-export.lock` 协调并发，默认拒覆盖，仅 `--resume` 按正文 SHA-256 与作用域续写）。`GetFriendMsgHistory` 空历史报错保留原 `BACKEND_REJECTED`。
- **消息、转发与附件发送**：
  - `message-ref` 绑定实例、账号、运行代次与会话，重启或切号返回 `STALE_REFERENCE`。合并转发 `expanded: true` 仅说明展开了后端返回节点，不伪造上游遗漏项。
  - 文本支持 `--text`/`--text-file`/`--stdin`（互斥，有效 UTF-8，非空且 ≤64 KiB，不自动拆分，CQ 文本按纯文本发送）。
  - 附件支持 `--image`、`--file` 与 `--voice`（本地音频发送为 QQ 语音消息），三者合计最多 16 项，单文件非空且 ≤128 MiB，仅接受本地文件（拒绝对外 URL）。发送前先固定为本工具拥有的不可变影本（签名 `a1` 所有权，全局硬配额 1 GiB / 256 项），以内容指纹进入 `pending`，经单次 `send_*` 发送（不先调 `upload_*`，因上游 `upload_*` 会直接发消息）。
- **媒体下载与清理**：
  - `media download` 不信任后端直接返回的本地路径。图片从新鲜 `get_msg` 同位置元素恢复受检 HTTPS（仅允许 `gchat.qpic.cn`、`multimedia.nt.qq.com.cn`、`gxh.vip.qq.com`，独立 TLS 校验、无 API token/代理/重定向/重试，响应须 200、≤128 MiB）；独立 `file_id`（含群文件 `/uuid`）与语音 `record`（可选 `--format` 转换）走受限 base64 字节路径（≤128 MiB 解码上限，未启用 `enableLocalFile2Url` 返回 `MEDIA_BYTES_UNAVAILABLE`）。
  - `media prune` 仅清理自有 `a1` 影本中对应 `accepted`/`rejected` 且超过 24 小时的记录，保留 `pending`/`unknown` 与不可信目录，不触碰 QQ 缓存（上游缓存清理另走 `napcat clean-cache`）。
- **实时事件流（`event watch`）**：
  - 正向 WS 仅连回环 root 或 `/event`（握手接收 ≤32 KiB，单帧/完整消息 ≤4 MiB，容量 1 的有界写入队列逐条 flush，总截止后 `summary` 有 1 秒宽限，原生 `Ctrl+C` 退出码 130）。连接前后及每 5 秒核对原账号，最多重连 2 次（250/500 ms 退避）。
  - **普通模式**：默认 30 秒 / 100 事件，单连接累计接收 ≤64 MiB、写 ≤64 KiB、≤10000 帧、≤1000 数据事件。
  - **持续模式（`--continuous`）**：与 `--timeout`/`--limit` 互斥；前台持续运行不因总时长、总事件数或总帧数退出，通过 `SocketSource` 逐次续订单次 30 秒操作截止及 64 MiB 读 / 64 KiB 写预算（不重建连接，仍保留 5 秒账号校验、4 MiB 单帧、输出背压与最多 2 次重连）。内存去重窗口固定 4096 个事件 ID；首次 `--resume` 使用原有效 `w1` 检查点补读，随后推进为滚动 5 分钟窗口（重连仍最多补读一页）。
  - **检查点与通知投影**：`w1` 绑定实例、账号、运行代次与显式会话，含最多 256 条稳定消息 ID 哈希（无正文，有效期 24 小时），恢复与重连始终输出 `coverage: "unknown"` 的 `gap`。通知白名单投影撤回、好友新增、群成员增减、群管理员变更（群事件零哨兵转 `null`）；`notice_type=notify` 的 `group_id=0` 视为无群上下文，不构造 `group:0`。
