# Rust 工程架构

模块边界、反向依赖和 `unsafe` 白名单由 [scripts/check-architecture.ps1](../scripts/check-architecture.ps1) 与 [scripts/check-contracts.ps1](../scripts/check-contracts.ps1) 强制检查。`src/` 根目录只保留 `lib.rs` 和 `main.rs`；内部模块路径不是稳定 SDK，对外契约由 [specs/cli.md](specs/cli.md)、[specs/api-coverage.md](specs/api-coverage.md) 与 `qq-cli schema` 界定。

## 子系统划分

| 子系统 | 职责与核心入口 | 禁止依赖 |
| --- | --- | --- |
| `app` | 用例编排：管理命令（`administration`）、实例/引用解析（`selection`）、状态与登录观察（`status`）、启动检查点（`runtime`）、消息读写（`messages`/`reads`）、事件流（`watch`）、受管客户端组合（`backend`）、诊断适配器（`diagnostics`）、扩展领域任务（`tasks`/`message_ops`/`backend_cache`/`online`/`flash`）与直接流式 API（`api`/`api_stream`） | `app/mod.rs` 超过 200 行时应下沉用例 |
| `cli` | Clap 参数定义（`args`）、无 I/O 语义校验（`validation`/`rules`）、机器契约与派生 Schema（`registry`/`schema`/`input_schema`）、内嵌指引（`skill`）、有界流输出（`stream_output`） | — |
| `core` | 作用域/会话标识（`domain`）、错误（`error`）、截止时间（`deadline`）、输入标量（`input`）、封闭输出信封（`output`）及类型化 DTO（`contracts/`） | 不依赖 `app`/`cli`；不创建进程、凭据或客户端 |
| `storage` | 配置（`config`）、本地状态锁与原子落盘（`state`）、系统凭据（`credentials`）、签名引用权威（`references`） | 不依赖 `app`/`cli` |
| `requests` | 消息、直接 API 与创建请求的去重 ledger、跨类请求键互斥（`keys`）、离线查询（`query`） | — |
| `messaging` | 联系人/群/会话（`collection`）、消息读取/历史/导出（`read`/`history`/`export`/`content`）、发送与回执（`write`/`receipts`）、事件与检查点恢复（`events`/`watch`）、出站附件影本/目录快照与配额（`attachments`/`attachments/tree`）、媒体下载（`media`） | — |
| `napcat` | 安装目录与校验（`install`）、QQ 发现与审计（`qq`）、兼容证据与诊断（`compatibility`/`doctor`）、受限 WebUI 登录观察（`control`）、生命周期与状态机（`runtime`） | 不依赖 `app`/`cli` |
| `native` | 平台只读进程/宿主能力、Windows Job 与凭据互斥、macOS 进程/socket/信号/签名/ACL/xattr/复制/磁盘适配 | 不依赖 `app`/`cli` |
| `transport` | OneBot HTTP/WS 客户端（`client`/`websocket`）、受检传输共享层（`owned_wire`/`owned_http`/`ownership`）、原生流式分帧（`stream`）、离线 178 项 API 目录元数据（`catalog`）、媒体字节传输（`media`） | 不依赖 `app`/`cli`/`messaging` |

## 平台隔离与 `unsafe` 边界

项目在 `Cargo.toml` 启用 `unsafe_code = "deny"`，仅允许在 `src/native/mod.rs` 的 10 个受审原生模块声明处放行（与 `scripts/check-architecture.ps1` 保持一致，不得按目录整体放行）：

- **Windows（`src/native/windows/`）**：`job`（命名 Job 对象、原子创建与成员枚举）、`credential_lock`（跨进程凭据互斥）。
- **Apple Silicon macOS（`src/native/macos/`）**：`macos_process`（`libproc`/kqueue 身份与可执行文件枚举）、`macos_socket`（C 适配 `socket.c` 查询已连接 TCP 归属）、`macos_terminate`（C 适配 `terminate.c` 通过 audit token 发信号）、`macos_signing_info`（`SecCodeCopySigningInformation` 与 CFPropertyList 只读解析）、`macos_acl`（描述符扩展 ACL 摘要与清除）、`macos_xattr`（`flistxattr`/`fgetxattr` 含压缩属性）、`macos_copy`（`fcopyfile` 同步复制）、`macos_disk`（C 适配 `disk.c` 原始字符设备核对与 `DKIOCEJECT`）。

macOS C 适配仅在 `aarch64-apple-darwin` 下由 `build.rs` 编译；其余平台模块按单入口收口，不在通用目录平铺 `macos_*` 文件：

- `src/napcat/install/macos/`：`source`（固定官网 DMG/来源/43 个 bundle 角色）、`bundle`（应用树清单、复制、加固、入口部署与受监管签名）、`signing`（固定角色权益策略与隔离校验）、`worker_entry`（私有工作进程统一分派入口）。
- `src/napcat/runtime/macos/`：`adapter`（原创 `bridge.cjs`/`entry.cjs`/`friend_requests.cjs` 与入口发布）、`creation`（`n2` 预约）、`layout`（`l2` 运行目录与同实例 profile 继承）、`config` & `material`（`r2` 配置与凭据）、`assembly` & `deploy`（`d2` 装配与部署日志）、`start`（正式启动、来源挂载与沙箱）、`run`（`j2` 服务恢复）、`compatibility`（`k2` 证据）、`stop`（`p2` 停止）、`restart` & `maintenance`（`g2`/`v2` 重启、更新与回滚）、`release`（平台支持版本目录）。
- `src/app/runtime/macos.rs` 与 `src/app/diagnostics/macos.rs`：保留 CLI 参数组合与 `managed_qq` 诊断适配器；平台模块不反向依赖 CLI 参数类型。
- `src/native/process/current.rs`：macOS 自工作进程（复制、签名校验、签名监管、Keychain 授权、磁盘 attach/release）统一从本进程内核镜像定位可执行文件，不依赖可被升级切换的符号链接。

## 核心调用顺序与不变量

- **入口校验与选择**：`app` 先做参数语义校验，`skill`/`schema`/`api list`/`api describe` 不读配置或凭据；`install` 先核对固定版本目录再访问来源。聊天与 API 调用由 `selection` 先拒绝多实例歧义或参数冲突，再读取目标实例凭据。
- **状态事务与锁顺序**：生命周期锁（`startup.lock`）先于短状态锁（`state.lock`）；网络调用、进程等待和长文件 I/O 不持有状态事务，调用前后复核原锁身份与实例/安装快照。不要为缩短函数而把锁顺序、落盘先后或未知结果边界藏进通用容器。
- **带消息引用的写操作**：`app/message_ops` 通过私有 `Guard` 将来源目标和带密钥绑定纳入同一意图，顺序固定为：权限检查 → 持久 `pending` → 实际身份 → 只读来源核对 → 单次业务请求 → 后置身份与终态（缓存回执不重读来源）。
- **传输、流式与控制分离**：`transport/owned_wire` 私有复用 hyper HTTP/1、逐帧流回调（`transport/stream`）与同 socket 归属守卫；`transport/owned_http` 封装 OneBot，`napcat/control/owned` 封装受限 WebUI 路由。控制鉴权不读取账号 API token，登录观察不提升 `ready` 或修改账号；消息用例不能绕过 `status` 自动承认切号。
- **启动内核与 CLI 解耦**：启动内核返回运行结果，由 `app/runtime` 映射为 `AUTH_REQUIRED` 或就绪输出；`napcat/doctor` 只依赖 `Probe` trait，具体系统/凭据/API 探测由 `app/diagnostics` 注入；上游缓存清理位于 `app/backend_cache`（走业务 Session 与共享 API 意图），本地 `administration` 不删 QQ 缓存。
- **附件与媒体分层**：`transport/media` 封装有界字节传输，`messaging/media` 负责引用与账号守卫，`messaging/attachments`（含 `tree` 目录快照）管理出站影本、配额与 `a1` 所有权；macOS `start/sandbox/history` 从 `g2`+`p2` 派生只读祖先影本前缀，底层不导入消息用例。无原消息定位的网页/精华快照可复用无签名来源的段归一化，不签发 `m1`/`f1`。
- **单源数据契约**：普通 JSON 和 NDJSON 输出全部由实际 `Serialize + JsonSchema` DTO 生成，禁止 `Envelope::success(Value)`、`LegacyWire`、手写输出 Schema 或公共无约束 `Value` 字段——仅两处具名协议边界例外（见 `scripts/check-contracts.ps1`）：`core/contracts/discovery.rs`（`SchemaDocument`）与 `core/contracts/api/json.rs`（直接 API 的动态 `params`/`result`）。输入语法取自 Clap 类型，跨字段规则集中在 `src/cli/rules.rs`。

## 修改与测试位置

- 单元测试放所属模块的 `tests.rs` 或 `#[cfg(test)]`，集成与 CLI 测试放 `tests/`；测试辅助的高层组合依赖不渗入生产路径。
- 修改模块路径或嵌入资源时，同步检查 `include_str!` 相对路径及独立进程测试过滤名（如 `tests/probes/macos_assembly.rs`）。
- 本地检查入口：Windows 运行 `./scripts/check.ps1`，Apple Silicon macOS 运行 `./scripts/check-macos.sh`（详见 [CONTRIBUTING.md](../CONTRIBUTING.md)）。
