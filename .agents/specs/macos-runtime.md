# Apple Silicon macOS 运行适配规范

定义原生 Apple Silicon（`aarch64-apple-darwin`）的 QQ 副本准备、薄适配注入、本地重签名与实例运行机制。决策背景见 [rfcs/0008-platform-runtime.md](../rfcs/0008-platform-runtime.md) 与 [rfcs/0010-pragmatic-simplification.md](../rfcs/0010-pragmatic-simplification.md)，历史真机实测见 [evidence/macos-live.md](../evidence/macos-live.md)。

## 范围与核心路线

- **平台限定**：仅支持原生 Apple Silicon arm64，不支持 Intel/Rosetta。
- **不改系统安装**：不修改 `/Applications/QQ.app`，不关闭 Gatekeeper/SIP，不接管无关 QQ 会话。为受管实例建立独立专用 `QQ.app` 副本，改写副本 `Contents/Resources/app/package.json` 的 `main` 指向原创外部薄适配，按通用规则做本地 ad-hoc 重签名，通过环境变量与 Electron 路径隔离运行并加载原版 NapCat Framework。
- **合理启动超时**：目标形态下 `napcat start`/`update`/`rollback` 使用常规分钟内超时（*当前 `v0.2.3` 因全树指纹审计与 75 次子进程监管重签名，仍设为默认 900 秒、上限 1800 秒，Phase 3 简化后回落*）。

## QQ 副本准备与重签名

- **灵活来源**：优先支持直接从本机已安装的 `/Applications/QQ.app` 复制专用副本，也支持用户指定本地 DMG 或下载官方 DMG（使用标准 `hdiutil attach -readonly -nobrowse -mountpoint` → 复制 → `hdiutil detach`）。不再死锁单一 QQ 版本（`7.0.2-53644`）的全树哈希与 43 个硬编码子 bundle 列表。*当前 `v0.2.3` 仍硬锁 `QQ_7.0.2_260924_01.dmg`、43 角色清单及 4,700 行 `m2` 挂载与 `disk.c` 释放流程（Phase 3 替换）。*
- **快速复制**：直接使用系统 `ditto`（或 `cp -cR` APFS clonefile）建立专用副本，不再使用持久化自工作进程（`--internal-macos-copy-v1`）逐文件经 `SCM_RIGHTS` 传 FD 复制。
- **动态按规则重签名**：
  - 扫描副本内的 `.app`、`.framework`、`.appex`、`.xpc`、`.bundle` 及独立 Mach-O，按深度从内向外直接调用 `/usr/bin/codesign --force --sign - --timestamp=none --options runtime`。
  - 权益规则（替换原签名，移除 App Sandbox）：
    - 主 `QQ.app`：`allow-jit`、`disable-library-validation`、`allow-unsigned-executable-memory`（避免原生 hook 触发 `CODESIGNING Invalid Page`）。
    - 内嵌 Electron Helper 应用：`allow-jit`、`disable-library-validation`。
    - 其余框架、扩展与独立原生库：无额外权益。
  - 不再为每次 `codesign` 派生 `--internal-macos-signer-v1` / `--internal-macos-policy-v1` 子进程或逐目标增量重扫全树 stamp。*当前 `v0.2.3` 仍使用监管重签名与全树 `Inventory v4` 校验（Phase 3 替换）。*

## 原创外部薄适配与多实例隔离

- **4 文件薄适配组**：`main.cjs`、`entry.cjs`、`bridge.cjs` 与 `friend_requests.cjs`（见 [specs/api-coverage.md](api-coverage.md)）。
  - `entry.cjs` 使用 Electron `original-fs` 检查物理路径（避开普通 `fs` 将 `application.asar` 虚拟化为目录），先调用 `app.setPath(...)` 将全部 Electron 路径指向实例隔离目录，再拦截 `wrapper.node` 将原 QQ 的 `getNTWrapperSession("nt_1")` 与 `loginService` 转交原版 `nativeLoader.cjs`，初始化完成后挂载 `friend_requests.cjs`；原 QQ 入口返回后经 `setImmediate` 恢复内存中的 `globalThis.launcher.installPathPkgJson.main`。
  - 副本 `Contents/Resources/app/package.json` 仅修改 `main` 指向已发布的适配器入口。
- **数据隔离与环境变量**：
  - 每个实例拥有独立的 `profile-home` 与 `napcat-data/{config,logs,cache,plugins}`，同实例重启与切版继承同一 `profile-home` 以延续 QQ 数据，API/control/JWT 凭据按次生成。
  - 启动时设置 `HOME`、`CFFIXED_USER_HOME`（指向实例 `profile-home`）、`NAPCAT_WORKDIR`（指向 `napcat-data`）与 `NAPCAT_WEBUI_JWT_SECRET_KEY`（不使用会被上游打印到日志的 `NAPCAT_WEBUI_SECRET_KEY`）。
- **移除 `sandbox-exec`**：不再使用 Apple 已废弃的 `sandbox-exec` 沙箱，也无需维护 `sandbox/history` 祖先附件正则白名单。*当前 `v0.2.3` 仍通过 `sandbox-exec` 启动（Phase 3 移除）。*

## 凭据、传输与进程管理

- **凭据存储（待 Phase 2 启动前拍板）**：本地状态不再使用 Keychain HMAC 签名；目标默认将实例随机生成的 NapCat API/WebUI/JWT token 存于实例私有 `0600` 文件（彻底消除 ad-hoc 二进制升级触发 macOS Keychain 弹窗锁死，并移除 `--authorize-keychain` 与授权子进程），或由维护者在 Phase 2 开始前确认是否保留可选 Keychain。*当前 `v0.2.3` 仍强制使用 Keychain 与 `--authorize-keychain`（Phase 2 迁移）。*
- **传输与进程控制**：统一使用单栈 `reqwest` 与随机 Bearer Token；进程停止改为记录 PID + 启动时间并通过常规进程组 / `SIGTERM` → `SIGKILL` 清理受管进程树，移除 `build.rs`、`cc`、4 个 C 适配文件（`census.c`/`socket.c`/`terminate.c`/`disk.c`）与全部 7 个 `--internal-macos-*` 自工作进程。*当前 `v0.2.3` 仍使用 `audit_token`、`socket.c` 与 7 个自工作进程（Phase 3–4 移除）。*
