# NapCat 安装、生命周期与 Windows 运行规范

定义 NapCat 安装管理、实例生命周期与 Windows x64 运行机制。Apple Silicon macOS 专用适配见 [specs/macos-runtime.md](macos-runtime.md)。决策背景见 [rfcs/0003-managed-runtime.md](../rfcs/0003-managed-runtime.md) 与 [rfcs/0010-pragmatic-simplification.md](../rfcs/0010-pragmatic-simplification.md)。

## 资源模型与 Framework 接入原则

- **三类独立身份**：**安装**（`installationId`，固定版本的本地 NapCat 目录）、**实例**（`instanceId`，稳定选择句柄，跨停止/重启不变，具体运行代次由内部 `runId` 区分）、**QQ 账号**（仅来自运行时 OneBot 观察，不预设）。同一安装可被多实例共享。
- **官方 GUI 共享会话**：官方 QQ 保留窗口并拥有真实会话，将 `session` 与 `loginService` 转交原版 NapCat Framework；不依赖 LiteLoader，不 fork NapCat，不接管或终止无关 QQ 进程。CLI 退出不关闭 QQ。
- **状态分层**：进程创建、管理控制面监听、QQ 登录完成、会话就绪与 OneBot 身份/API 可用为独立阶段。

## 安装、校验与卸载

- **推荐版本与自由扩展**：内置推荐版本目录（记录默认版本及已核验 SHA-256，用于一键安装与强校验）；同时支持用户通过 `napcat install --version <ver>` 显式下载任意 GitHub Release 版本，或通过 `--from <archive>` 导入本地压缩包。*当前 `v0.2.3` 的 `napcat/install/catalog.rs` 仍硬锁 3 个版本并拒绝其他版本（Phase 1 放开）。*
- **显式获取与解包保护**：`start`/`update` 不隐式联网新增 NapCat 安装。在线下载仅允许 GitHub HTTPS，禁用代理与自动重试；解包时校验路径穿越、符号链接与体积上限（压缩包 ≤64 MiB、展开 ≤512 MiB、单成员 ≤128 MiB、≤4096 成员），不执行包内脚本。
- **卸载**：`napcat uninstall` 在锁内检查是否有实例仍引用该安装（含已停止实例与回滚目标），确认无引用后清理该安装目录，不触碰原始导入文件或 QQ 数据。

## 诊断与兼容策略

- **不设兼容实证硬门禁**：不再在 `start` / `update` 时因缺少本地实证而返回 `COMPATIBILITY_UNKNOWN` 拦截启动，也不再要求 `--verify-compatibility` 试验仪式或持久化 `k1`/`k2` 签名实证表。*当前 `v0.2.3` 仍存在 `COMPATIBILITY_UNKNOWN` 与 `k1`/`k2` 门禁（Phase 1 移除）。*
- **只读 `doctor`**：报告本机 QQ 发现、已安装 NapCat、当前实例连接与版本一致性；许可状态按 [evidence/upstream-napcat.md](../evidence/upstream-napcat.md#许可与工程策略) 仅作诊断信息。

## 本地状态与凭据存储

- **简洁状态结构**：使用单一 `registry.json`（记录 `installations` 与 `instances`）配合 `instances/<id>/` 运行目录与常规 `tempfile` 原子替换（`0600`/`0700` 私有权限，允许 `/tmp` 等系统符号链接路径，不再做本地 JSON 的 HMAC 签名）。*当前 `v0.2.3` 仍使用 `storage/references.rs` 的 30 种 HMAC 签名记录前缀（`i1/u1/d1/n1/n2/r1/r2/s1/j1/j2/t1/p1/p2/g1/g2/v1/v2/x1/k1/k2/l2/d2/m2/a1/w1`）与 26 个状态目录（Phase 2 迁移清理）。*
- **锁顺序**：生命周期命令先取 `startup.lock`，短状态读写取 `state.lock`；网络调用、进程等待与长文件 I/O 不持有 `state.lock`。
- **配置与端口**：预登录模板生成通用 `napcat.json`、`onebot11.json`、`webui.json`，分配三个非特权 IPv4 回环端口（HTTP、WS、WebUI 管理面）。随机生成业务 API token、WebUI 管理 token 与 JWT 密钥并存于私有凭据存储，不写入普通日志或 CLI 参数。模板开启 `array` 消息、自发事件上报与 `enableLocalFile2Url`，禁用反向上报/插件/CORS/调试与文件日志。

## 生命周期编排

- **预登录控制观察**：`napcat/control` 仅访问固定 WebUI 路由 `auth/login` 与 `CheckLoginStatus`（响应上限 64 KiB，不重试）。当 `status` 面对 `starting`/`login_required` 实例且 OneBot 尚未就绪时返回 `loginObservation`（丢弃二维码 URL 与原始错误正文），不提升 `ready` 或设置账号。
- **登录确认与复用**：`status` 与复用 `start` 核对实例版本、在线态与实际账号；在线且未并发变更时登记 `ready`，账号变化报 `ACCOUNT_CHANGED`。
- **停止、注销、重启与切版**：
  - `stop`：根据实例记录的进程身份终止受管进程树并确认退出后登记 `stopped`。
  - `remove`：仅注销已停止实例，保留 QQ 数据与 NapCat 安装。
  - `restart` / 停止后 `start`：停止旧进程后为同一 `instanceId` 分配新 `runId`、新端口与新凭据并重新启动。
  - `update` / `rollback`：核对目标安装已存在，停止旧运行后切换 `installationId` 并记录上一安装供 `rollback` 恢复。

## 传输与 Windows 运行机制

- **统一回环传输**：OneBot HTTP 与 WebUI 控制面统一使用单栈 `reqwest`，仅连 `127.0.0.1` / `[::1]`，禁用代理、重定向与自动重试，使用随机 Bearer Token 鉴权。*当前 `v0.2.3` 仍通过 `transport/owned_wire`（`hyper`+`tokio`）结合 `GetExtendedTcpTable` 做内核四元组归属反查（Phase 4 移除并统一至 `reqwest`）。*
- **QQ 发现与运行目录**：发现本机官方 QQ 安装（多安装冲突时拒绝猜选）；子进程 `CWD` 设为当前实例私有运行目录，避免 QQ 向安装目录写日志破坏完整性；附带原创 `friend_loader.cjs` 与 `friend_requests.cjs` 适配器。
- **进程生命周期**：记录受管进程 PID 与创建时间（`FILETIME`）防止 PID 复用误杀；`stop` 终止该受管进程树，不干扰无关 QQ 进程。*当前 `v0.2.3` 的 `src/native/windows/` 仍包含 256 位随机命名 Job、`PROC_THREAD_ATTRIBUTE_JOB_LIST`、`DuplicateHandle`（`t1`）及 `whoami.exe`/`icacls.exe` 权限调用（Phase 2 & 4 简化）。*
