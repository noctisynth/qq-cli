# Apple Silicon macOS 运行适配规范

定义原生 Apple Silicon（`aarch64-apple-darwin`）的 QQ 来源准备、隔离装配、重签名、运行沙箱、Keychain 授权与平台生命周期机制。需求背景见 [rfcs/0008-platform-runtime.md](../rfcs/0008-platform-runtime.md)，实测事实与边界见 [evidence/macos-live.md](../evidence/macos-live.md)。

## 范围与核心路线

- **平台限定**：仅支持原生 Apple Silicon arm64，不支持 Intel/Rosetta。支持版本目录维护在 `napcat/runtime/macos/release`（默认 `v4.18.41`，另纳管已核验的 `v4.18.38`）。
- **不改系统安装**：不要求用户预装系统 QQ，也不修改系统已有 QQ 或关闭 Gatekeeper/SIP。首次准备从固定官方 DMG（QQ `7.0.2-53644`）建立受管私有副本，改写副本 `package.json.main` 指向原创外部薄适配，按角色列表做本地 ad-hoc 重签名，再在外部 `sandbox-exec` 策略下启动并加载原版 NapCat Framework。
- **独立启动预算**：macOS 的 `napcat start`、`update`、`rollback` 默认总截止 900 秒、上限 1800 秒（普通查询与其他命令保持通用范围）。

## 官方 DMG 获取与 `m2` 挂载生命周期

- **镜像获取与缓存**（`install/macos/source/image`）：
  - 在 `qq-image.lock` 下缓存至 `qq-images/<sha256>`（目录 `0700`，文件当前 UID、`0600`、无 ACL/flags、单链接）。支持显式本地文件（写入前原样保留 quarantine 属性）或固定官网 HTTPS（仅跟随有界 `qqdl.gtimg.cn` 同源 443 重定向，无代理/重试），通过固定 `.partial` 槽位校验精确长度与 SHA-256 后 `RENAME_EXCL` 无覆盖发布。
- **只读挂载与媒体身份**（`m2`）：
  - 在 `qq-mount.lock` 下持久化 `m2` 一次意图（v2 绑定原空挂载目录 `dev`/`inode` 与按输入+请求派生的独立 active 父目录），由私有工作进程（`stdin` 一次许可字节 + 存活管道，继承镜像与空目录 FD）执行固定 `hdiutil attach -readonly -nobrowse -noautoopen -mountpoint`。父端取消仅关闭管道，不直接杀监管进程。
  - 挂载后通过安全 Rust `plist` 直接解析 `hdiutil info -plist` 与 `ioreg` IOMedia 原始 plist（忽略无关 `Data`/`Date`，其它系统镜像缺 `image-encrypted` 不阻断解析，目标镜像必须明确 `false`），绑定系统 `bootSession` + 整盘/卷 `IORegistryEntryID` 及挂载根 `fstatfs` 只读身份，防止 `/dev/disk` 编号重用。
  - `image/transition` 校验挂载前后镜像身份：仅允许新增或更新有界 `com.apple.diskimages.recentcksum` 及 `ctime` 变化，其余字节、ACL 与 quarantine 必须原样保留。
- **原始设备 FD 释放与目录清理**：
  - `DiskArbitration` 服务端按 BSD 字符串查找磁盘，不能防设备重用；释放改为在挂载根仍被持有时打开整盘与卷只读字符设备 FD（`native::macos_disk` 校验主/次设备号），先持久保存 `Release` 意图再释放所有挂载根读取句柄，由私有工作进程（清空 stdout/stderr 避免句柄泄漏）执行普通 `diskutil unmount` 并消耗整盘 FD 调用一次 `DKIOCEJECT`（禁止 `force`/`format`）。
  - 独立观察到系统镜像映射与原 IOMedia 对象均消失后记录 `Release(complete=true)`；仅 `m2` v2 已完成释放可进入 `Cleanup`，按 `Mount → Parent → Complete` 三阶段用描述符相对 `rmdir` 清理空目录并同步，完成后才放行同镜像新请求。
- **来源读锁与收尾预算**：`start/source` 使用 `qq-source.lock` 协调并行读者，进入来源阶段后预留剩余预算的 1/4（最多 60 秒）专供释放与清理；操作失败与收尾失败分别保留，不以次要超时覆盖原错误。

## 应用树审计、隔离复制、加固与适配注入

- **官网来源认证与全树清单**（`Inventory v4`）：
  - `macos::source::Source` 核验固定官网 7.0.2-53644 全树指纹（域 `qq-cli-macos-app-tree-v4`）、六项选定载荷（`QQ`、`major.node`、`wrapper.node`、`application.asar`、`package.json`、`Info.plist`）的 arm64 Mach-O 与 ASAR 形状，以及隔离工作进程中的腾讯 Developer ID 静态签名（`SecStaticCodeCheckValidity`，严格资源/嵌套代码/全架构/禁网，`OU=FN2V63AD2J`；区分 App Store 签名，拒绝 ad-hoc）。
  - 遍历通过保留目录描述符与 `NOFOLLOW`（上限 20,000 节点、64 层、单文件 2 GiB、普通文件总量 4 GiB）；记录 POSIX 权限、相对符号链接、`st_flags`，经 `native::macos_xattr`（启用 `XATTR_SHOWCOMPRESSION`）记录普通属性与 64 KiB 分块资源叉摘要，经 `native::macos_acl` 记录扩展 ACL 外部表示摘要。
- **隔离复制与权限加固**：
  - 生产复制使用持久化私有工作进程（`--internal-macos-copy-v1`），经匿名 `UnixStream` + `SCM_RIGHTS` 传递源/目标描述符执行 `fcopyfile`（允许标志：`0`/`UF_COMPRESSED`/`UF_HIDDEN`/`UF_NODUMP`；手动保留原 `quarantine` 字节；允许来源原本缺失时由系统新增 1–4096 字节 `com.apple.provenance`）。全树核验后 `RENAME_EXCL` 发布，返回仅存内存的活跃复制能力。
  - `harden_copy` 消费活跃能力，用保留描述符逐节点清除扩展 ACL 并收紧权限（目录 `0700`，普通文件 `0600` + 原所有者执行位，保留链接权限与全部内容/xattr）。
- **原创外部薄适配与入口部署**：
  - 适配组包含 4 个文件：`main.cjs`、`entry.cjs`、`bridge.cjs` 与普通好友申请查询模块 `friend_requests.cjs`（见 [specs/api-coverage.md](api-coverage.md)），作为内容寻址目录经 `RENAME_EXCL` 原子发布至实例 `adapter/<sha256>/`。
  - `entry.cjs` 用 Electron `original-fs` 审计物理文件状态（避开普通 `fs` 将 `application.asar` 虚拟化为目录），先设置全部受控 Electron 路径，再向原版 `nativeLoader.cjs` 转交原 QQ 创建的 `getNTWrapperSession("nt_1")` 与 `loginService`（通过只读安全转发视图观察真实 `onOpentelemetryInit` 严格布尔 `true` 与匹配代次，空 `getNTUserDataInfoConfig` 回退到受控 `userData`），Framework 初始化完成后挂载 `friend_requests.cjs`。原 QQ 入口返回后经 `setImmediate` 将内存中的 `globalThis.launcher.installPathPkgJson.main` 恢复为 `./application.asar/app_launcher/index.js`（不改磁盘文件）。
  - 副本 `Contents/Resources/app/package.json` 仅将 `main` 改为指向已发布适配器的相对路径；若原文件带 `UF_COMPRESSED`，可写打开触发系统解压并立即核验逻辑内容与其余元数据不变后再写入。

## 嵌套重签名与 `d2` 部署日志

- **显式角色清单与权益策略**：
  - `macos/source/roles.rs` 显式列出官网 7.0.2-53644 的 43 个 bundle（覆盖 `.app`/`.framework`/`.xpc`/`.appex`/`.bundle`，含 `share.appex`）与对应角色，剩余独立 Mach-O 归为 `Native`（共 75 个原生目标），按深度从内向外签署，根应用最后。
  - 权益模板完全替换原签名（禁止保留 App Sandbox、共享组、`get-task-allow`、`disable-executable-page-protection`）：
    - `Main`（主 QQ）：`allow-jit`、`disable-library-validation`、`allow-unsigned-executable-memory`。
    - `Electron`（24 个宿主/helper）与 `PluginHost`（截图插件，独立 worker 角色名）：仅前两项。
    - `Native`（17 个框架/扩展与独立 Mach-O）：无权益。
  - 校验仅接受 `CS_ADHOC | CS_RUNTIME`（`0x10002`）且系统 `SecCodeCopySigningInformation` 返回的权益字典精确匹配。
- **载荷保全、受监管签名与同步**：
  - 签名计划为每个 Mach-O 记录 `qq-cli-macos-resign-payload-v1` 摘要（保全全部 slice 非签名内容，仅规范化 `LC_CODE_SIGNATURE.datasize` 与 `__LINKEDIT.filesize`/`vmsize`）。
  - 生产调用 `sign_copy_supervised`：逐目标由私有写入监管者（继承目标 FD、零链接 `0600` 匿名权益普通文件 `/dev/fd/0` 与存活管道）执行 `/usr/bin/codesign`；每步后用私有增量 `inspect_using` 核对仅允许当前目标映像、其精确 `CodeResources` 及直接父目录时间戳变化，并在隔离只读工作进程（`--internal-macos-policy-v1`）验证角色权益；全部完成后不做缓存全树重核，再对全部签名文件与父目录执行 `F_FULLFSYNC`/`fsync` 与设备刷新。
- **`d2` 部署事务**（`runtime/macos/deploy` & `assembly`）：
  - `assembly::Plan` 汇总完整输入摘要（`qq-cli-macos-deployment-input-v2`），在原生命周期锁下写 `d2 Pending` 后释放短状态锁执行装配；仅完整签名同步后的活跃能力可消费为 `Artifact` 并提交 `Complete`。失败写 `Unknown` 或保留 `Pending` 与现场，恢复只读不重放。

## 实例准备、沙箱、兼容证据与生命周期

- **预约、目录与数据继承（`n2` / `l2` / `r2`）**：
  - `n2` 复用共享预约协议注册实例与三个回环端口。
  - `l2`（v2 / schema 2）创建受控运行目录与四个 NapCat 子目录（`<instance>/napcat-data/{config,logs,cache,plugins}`，与 `XDG_CONFIG_HOME` 的 `<instance>/config` 分离）。首次实例拥有自己的 `profile-home/Library/Containers/com.tencent.qq/Data`；同实例后继从认证 `g2` + 已完成 `p2` 继承最初所有者的签名 `l2` profile 引用（避免递归链），实现 QQ 数据延续，账号与 API/control/JWT 凭据仍每次运行独立。
  - `r2` 将三份默认配置写入 `napcat-data/config`，将整组秘密存 Keychain（`runtime-bundle` 与 `runtime-api`），完成后提升实例为 `prepared`。
- **启动与沙箱（`s1` / `j2`）**：
  - `start` 以清空后的确定环境（`HOME`/`CFFIXED_USER_HOME` 指向认证 `profile-home`，`NAPCAT_WORKDIR` 指向 `napcat-data`，注入 `NAPCAT_WEBUI_JWT_SECRET_KEY`，不使用会被打印的 `NAPCAT_WEBUI_SECRET_KEY`）在 `sandbox-exec` 下一次派发。
  - 沙箱先拒绝读取整个私有状态根，仅开放本次运行目录、所选 Framework、认证 `profile-home`（读写），以及 `start/sandbox/history` 从 `g2`+`p2` 推导的**当前与同实例已停止祖先**出站附件影本前缀（只读，按正则字面量转义，不开放整个 `attachments` 目录）；并施加继承到直接后代的执行限制（仅允许执行本次专用 `QQ.app` 内部代码）。
  - 新 `j2` 绑定 `s1` v3 输入摘要、原根 `audit_token`、固定执行声明、端点与软件组合键 `k2`。
- **诊断与兼容证据（`k2`）**：
  - `doctor` 报告 `managed_qq`（`required` / `prepared` / `unavailable`）及固定 QQ/DMG 摘要。
  - `k2` 绑定 Darwin 内核版本、`SystemVersion.plist` 摘要（不含 hostname）、`aarch64`、Framework 版本/提交/ZIP、官网 QQ 与角色策略、占位路径渲染的适配器/配置/沙箱策略；两版 Framework（v4.18.41 与 v4.18.38）证据独立。仅显式 `start` 复用就绪实例经两次受检在线核验后写入 `k2`（适配组升级为 4 文件后不会继承旧 3 文件组合的 `k2`）。
- **Keychain 与显式授权**：
  - `storage/credentials/macos` 用 `security-framework` 操作本机非云同步 Generic Password（`service` 为状态目录摘要），默认在进程内互斥下禁用交互。
  - CLI 升级或跨 ad-hoc 构建若被系统拒绝访问旧条目，支持 `napcat start --authorize-keychain`（仅 macOS arm64）：派生当前实例/代次的固定 `signer`/`runtime-bundle`/`runtime-api` 键，启动隔离工作进程在剩余 `timeout`（上限 1800 秒）内允许系统弹窗由用户选“始终允许”，成功后父进程立即用默认无交互适配器重读确认。
- **停止、移除与维护（`p2` / `x1` / `g2` / `v2`）**：
  - `stop` 仅在 `j2` 具备原根 `audit_token` 与继承执行声明时工作：先持久化 `p2`（最多 256 成员），仅对原根与前后核对父身份的直接后代按 `audit_token` 发 `SIGSTOP` 冻结、收敛集合后再发 `SIGKILL`；随后在当前 UID 活进程快照与原部署可执行文件集（最多 512 项）上确认无残留匹配进程（或跨 `bootSession` 确认已消亡），先写完成证明再登记 `stopped`。
  - `remove`、`restart`、`update`、`rollback` 复用通用状态协议，分别使用平台独立的 `p2`/`g2`/`v2` 认证记录；状态落盘与锁（`state.lock`/`startup.lock`）使用 `rustix` 描述符相对路径、`F_FULLFSYNC`、无符号链接及当前 UID/无额外写权限/无扩展 ACL 核验。
- **自工作进程与原生观察**：所有自工作进程经 `native::process::current_executable`（本进程内核镜像）拉起，避免受命令符号链接升级切换影响。进程身份使用 `libproc`（`bootSession` + 启动秒/微秒 + 映像）+ kqueue `EVFILT_PROC`（`NOTE_EXIT`/`NOTE_EXEC`）；连接归属由 `native/macos/socket.c` 查指定进程 `PROC_PIDLISTFDS`/`PROC_PIDFDSOCKETINFO` 匹配服务端 `ESTABLISHED` 四元组。
