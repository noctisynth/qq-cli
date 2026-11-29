# NapCat 安装、生命周期与 Windows 运行规范

定义 NapCat 安装管理、兼容证据、共享状态机与 Windows x64 运行机制。Apple Silicon macOS 的专用来源、装配签名与平台运行协议见 [specs/macos-runtime.md](macos-runtime.md)。需求背景见 [rfcs/0003-managed-runtime.md](../rfcs/0003-managed-runtime.md)。

## 资源模型与 Framework 接入原则

- **三类独立身份**：**安装**（`installationId`，固定版本与摘要的磁盘产物）、**实例**（`instanceId`，稳定选择句柄，跨停止/重启不变，具体运行代次由内部 `runId` 区分）、**QQ 账号**（仅来自运行时受检 OneBot 观察，不预设）。同一安装可被多实例引用。
- **官方 GUI 共享会话**：官方 QQ 保留窗口并拥有真实会话，将 `session` 与 `loginService` 转交原版 NapCat Framework；不依赖 LiteLoader，不 fork NapCat，不调用 `NCoreInitShell`，不接管或终止无关的现有 QQ 进程。CLI 退出不关闭 QQ。
- **状态分层**：进程创建、管理控制面监听、QQ 登录完成、会话就绪与 OneBot 身份/API 可用是独立阶段，不互相替代。

## 安装、校验与卸载

- **固定审核目录**：`src/napcat/install/catalog.rs` 显式列出允许版本（`v4.18.37`、`v4.18.38`、`v4.18.41`；Windows 默认 `v4.18.38`，macOS 默认 `v4.18.41`），不自动跟随 `latest` 或接受用户自定义清单。包内 `package.json` 的 `0.0.1` 不作为版本号。
- **显式获取**：`napcat install --version <ver>` 下载或 `--from <archive>` 导入，先核对固定版本目录与既有缓存（命中已验证安装不重复联网/读输入）。`start`/`update` 不隐式联网新增 NapCat 安装。
- **下载与解包约束**：
  - 仅允许固定 GitHub HTTPS 默认端口，最多 3 次跳转至 `github.com` 或 `release-assets.githubusercontent.com`；禁用凭据、片段、代理与自动重试。
  - 先复制到私有临时文件核对整包长度与 SHA-256，再有界解包：压缩包 ≤64 MiB、展开总量 ≤512 MiB、单成员 ≤128 MiB、≤4096 成员、路径 ≤512 字节 / 32 层；拒绝路径穿越、Windows 设备名/ADS/尾点空格、大小写冲突、链接和特殊文件，不执行包内脚本。
- **登记、路径别名与卸载**：
  - 安装发布写入签名清单 `i1`（绑定安装目录与全文件摘要）。
  - Windows 安装复用、核验与卸载遇到路径别名（如 8.3 短名或挂载别名）时，统一同时持有两个目录句柄比较父目录卷序列号与文件 ID、要求相同安装叶名称（叶目录存在时亦核对叶目录身份），保留原 `i1` 路径不重签，不接受符号链接/reparse point 或不同目录的同内容副本；叶目录均不存在时父目录比较兼容 `u1` 卸载恢复。
  - `napcat uninstall` 在跨进程锁内检查所有实例引用（含已停止实例、待维护目标及回滚目标，无 `--force` 绕过），持久化移除日志并隔离目录后仅删除匹配清单的成员；未知新增/修改文件保留并报错，不递归清空，不触碰原始导入文件或 QQ 数据。

## 兼容性判定与本地实证

- **兼容键**：绑定 NapCat release/commit/产物与加载器摘要、QQ 版本/构建/安装选择、OS/架构、启动模式及完整启动输入（Windows 用 `k1`，macOS 用 `k2`）。QQ 更新或任一关键摘要变化使旧结论失效。
- **只读 `doctor`**：按精确兼容证据返回 `supported` / `unsupported` / `unknown`；许可状态按 [evidence/upstream-napcat.md](../evidence/upstream-napcat.md#许可与工程策略) 仅作诊断信息，不阻断 `canStart` 或安装/启动。
- **首次试验与实证收集**：
  - 未知组合默认阻止自动启动；首次试验需显式 `napcat start --new --request-id <key> --verify-compatibility`（或 `update --verify-compatibility`），仅放行输入完整且缺少历史记录的组合（不跳过已知不支持、冲突或完整性门禁），且试验本身不写入 `supported`。
  - 仅当显式生命周期操作（如复用已就绪实例的 `start`）通过原签名记录与两次受检在线身份/版本核对、且重建的完整启动输入与原派发摘要一致时，才发布本地签名实证（`k1`/`k2`，索引上限 64 条）。`status`/`doctor`/普通读取不生成兼容证据。

## 签名日志与状态协议总览

所有持久运行权威均经由 `storage/references` 的用户级签名密钥认证；密钥缺失时若存在对应索引残留，拒绝静默重建替代密钥。

| 前缀 | 适用平台 | 用途 |
| --- | --- | --- |
| `i1` / `u1` | 通用 | NapCat 安装目录所有权清单（`i1`）与卸载移除日志（`u1`） |
| `d1` | 通用 | 普通 `start` 零实例自动创建时保存的默认内部请求键 |
| `n1` / `n2` | Win / macOS | 实例创建预约（绑定实例 ID、代次、三个回环端口与安装） |
| `r1` / `r2` | Win / macOS | 首次运行配置发布与凭据摘要准备（提升至 `prepared`；Win v2 含普通好友申请适配器） |
| `s1` | 通用 | 启动派发一次性意图与回执（`Pending`/`Dispatched`/`Unknown`） |
| `j1` / `j2` | Win / macOS | 签名运行服务记录（绑定原进程/Job 或 audit token、端点与启动输入） |
| `t1` | Win | 已验证后代进程上的 `DuplicateHandle` Job 句柄保留事务 |
| `p1` / `p2` | Win / macOS | 停止意图与完成证明（`stopped` 确认与 `remove`/后继前提） |
| `g1` / `g2` | Win / macOS | 运行代次链（schema1 同安装；schema2 含跨安装源/目标与回滚引用） |
| `v1` / `v2` | Win / macOS | 跨安装 `update`/`rollback` 维护意图（早于停止持久绑定目标） |
| `x1` | 通用 | 已停止实例的逻辑注销事务（防复活旧 `Reserved` 或后继记录） |
| `k1` / `k2` | Win / macOS | 本地已验证兼容组合实证索引（最多 64 条） |
| `l2` / `d2` / `m2` | macOS | 运行目录与 profile 继承（`l2`）、专用副本部署（`d2`）、DMG 挂载释放清理（`m2`） |
| `a1` / `w1` | 通用 | 出站附件影本/目录快照所有权（`a1`）、事件流恢复检查点（`w1`） |

## 共享生命周期编排

- **锁顺序**：生命周期命令统一先取 `startup.lock` 再取短 `state.lock`；网络请求、进程等待和长 I/O 不持有状态事务，调用前后复核原锁身份与完整实例/安装快照。
- **配置与端口**：预登录模板生成通用 `napcat.json`、`onebot11.json`、`webui.json`（不生成预设账号文件），分配三个不同非特权 IPv4 回环端口（HTTP、WS、WebUI 管理面）。业务 API 与事件共用随机密钥，管理 token 与 JWT 密钥各自独立存于系统凭据，不写入普通注册表或日志。模板开启 `array` 消息、自发事件上报与 `enableLocalFile2Url`，禁用反向上报/插件/CORS/调试与文件日志。
- **预登录控制观察**：`napcat/control` 复用 `transport/owned_wire` 仅访问固定 WebUI 路由 `auth/login` 与 `CheckLoginStatus`（响应上限 64 KiB，单次观察最多各一次，2FA/拒绝不重试）。当 `status` 面对 `starting`/`login_required` 实例且 OneBot 尚未监听（`BACKEND_NOT_LISTENING`）或尚无账号（`AUTH_REQUIRED`）时，仅基于已有签名控制绑定返回 `loginObservation`（固定 `phase` 与 `isLogin`/`isOffline`/`qrLoginAccepted`/`coreReady`），丢弃二维码 URL 与原始错误正文；不提升 `ready`，不设置账号作用域。
- **登录确认与复用**：`status` 对有签名绑定的实例先核对固定版本，再取身份与在线态；在线且快照未并发变化时登记 `ready`。`napcat start` 复用已就绪实例时同样重核签名记录、版本与实际在线账号；版本不符报 `INSTANCE_VERSION_CONFLICT`，账号变化报 `ACCOUNT_CHANGED`。
- **停止、注销、重启与版本维护**：
  - `stop`：持久化停止意图（`p1`/`p2`）→ 登记 `stopping` → 至多一次受控终止与等待 → 保存完成证明 → 复核完整快照后登记 `stopped`；重复调用复用完成证明。未派发的 `preparing`/`prepared` 实例在确认无 `s1`/`j1`/`j2` 痕迹时可直接无信号停止。
  - `remove`：仅接受具备完整停止证明的 `stopped` 实例；保存 `x1` → 退役精确匹配的 `d1` 活动指针 → 原子移除登记；保留原运行目录、QQ 数据、凭据、安装与发送防重记录。`x1` 存在时禁止复活同实例。
  - `restart` / 停止后 `start`：同一生命周期锁内先预检输入、停止活运行、凭完整停止证明通过 `g1`/`g2` 认领新 `runId`（保留 `instanceId`、清空账号与旧进程、分配新端点与凭据键），再续接准备与派发。
  - `update` / `rollback`：停止前验证目标安装与兼容条件，先写维护意图（`v1`/`v2`）与注册表标记以保护目标免被卸载；停止后通过 `g1`/`g2` schema2 认领目标后继并记录最近不同安装为 `rollbackInstallation`。普通 `start`/`restart` 遇到未完成维护返回原维护指引，不误按旧版本恢复。回滚绑定原操作动作，防止重复调用反复切换。

## Windows 原生机制

- **QQ 发现与启动输入**：检查 Windows QQ 安装候选（最多 16 个，多安装或任一不可核对均拒绝）；支持 `application.asar` 内入口只读有界校验。向上游三参数与环境白名单输出规范本地盘符路径（不传 UNC），原生子进程 `CWD` 必须为当前 run 的私有运行目录（禁止落到安装包或 QQ 目录）。打包宿主目录虚拟化兼容通过逻辑根原父目录别名读取既有凭据命名空间，双签名权威冲突直接拒绝。
- **准备模板与普通好友申请适配器**：新准备使用 `r1 templateVersion = 2`，将原创 `friend_loader.cjs` 与 `friend_requests.cjs` 作为核验材料计入启动摘要；历史 `templateVersion = 1` 恢复时保留原三配置与原入口，不原地注入改写。暂存目录仅允许追加中断文件的缺失后缀，通过 `MoveFileW` 不覆盖发布后再提交 `prepared`。
- **命名 Job 与原子创建**：按 run 生成 256 位随机 `Local\` 命名 Job（显式 owner/SYSTEM DACL，禁止 kill-on-close 与 breakaway，单次成员枚举上限 256）。在 `CreateProcessW` 通过 `PROC_THREAD_ATTRIBUTE_JOB_LIST` 原子入 Job，仅经 `HANDLE_LIST` 继承一枚 `QUERY` 权限的 Job 副本与 NUL 句柄（不经 shell，不先 spawn 再 assign）。
- **跨 CLI 保留、首次发现与跨开机旧运行收尾**：
  - 首次 `status` 发现服务时仅向 `j1` 签名的固定端点做一次 ≤2 秒的零字节连接，验证精确 PID/`FILETIME` 创建时间/映像路径与同 Job 后，通过 `t1` 一次性事务调用 `DuplicateHandle` 向已验证后代复制非继承 `QUERY` 权限的 Job 句柄并登记绑定。
  - `stop` 在原 Job 存在时取 `QUERY|TERMINATE` 句柄终止进程树并确认空组。若原 Job 名称已不存在，仅当原签名 `j1` 中全部已记录进程均早于当前开机边界（当前 `FILETIME` 减系统 uptime）至少 1 分钟、且原 PID 不存在或已被不同创建时间的进程复用时，允许无终止调用完成原 `p1`；缺原进程身份、同次开机失联或访问失败仍拒绝。
- **受检 HTTP/WS 与连接归属**：`transport/owned_wire` 使用 hyper HTTP/1 直接绑定单个已建立的 `TcpStream`（无连接池/代理/重定向），WS 复用同一归属守卫；在写入认证字节前及响应/握手后，通过 `GetExtendedTcpTable`（上限 2 MiB / 8192 行，最多 3 次扩容）按精确四元组反向匹配服务端 `ESTABLISHED` 行与可信 Job/`Pinned` 身份。
- **凭据互斥**：`native::credential_lock` 提供 1000 ms 上限的非继承跨进程互斥，序列化当前 Windows 会话内的凭据访问；超时或异常直接报凭据不可用，不绕过互斥或自动重写丢失密钥。
