# Apple Silicon macOS 运行适配规范

定义原生 Apple Silicon（`aarch64-apple-darwin`）的 QQ 副本准备、薄适配注入、本地重签名与实例运行机制。决策背景见 [rfcs/0008-platform-runtime.md](../rfcs/0008-platform-runtime.md) 与 [rfcs/0010-pragmatic-simplification.md](../rfcs/0010-pragmatic-simplification.md)，历史真机实测见 [evidence/macos-live.md](../evidence/macos-live.md)。

## 范围与核心路线

- **平台限定**：仅支持原生 Apple Silicon arm64，不支持 Intel/Rosetta。
- **不改系统安装**：不修改 `/Applications/QQ.app`，不关闭 Gatekeeper/SIP，不接管无关 QQ 会话。为受管实例建立独立专用 `QQ.app` 副本，改写副本 `Contents/Resources/app/package.json` 的 `main` 指向原创外部薄适配，按通用规则做本地 ad-hoc 重签名，通过环境变量与 Electron 路径隔离运行并加载原版 NapCat Framework。
- **合理启动超时**：`napcat start`/`restart`/`update`/`rollback` 默认超时 120 秒、上限 600 秒（本地 `/Applications/QQ.app` 经 APFS 克隆只需秒级，预留上限兼顾首次官方 DMG 下载场景）。

## QQ 副本准备与重签名

- **灵活来源**：优先直接从本机已安装的 `/Applications/QQ.app`（或 `QQ_CLI_QQ_APP` 指定路径）复制专用副本；未安装时支持本地 DMG 或自动下载官方 DMG（经标准 `hdiutil attach -readonly -nobrowse -noverify -noautoopen -mountpoint` 挂载，并在 `Drop` 时自动 `hdiutil detach`）。不再死锁单一 QQ 版本（`7.0.2-53644`）的全树哈希与 43 个硬编码子 bundle 列表。
- **快速复制**：优先使用 `/bin/cp -cR`（APFS clonefile 零拷贝），跨卷时自动回退 `/usr/bin/ditto`，并补齐用户写权限与清理 `com.apple.quarantine`；已移除持久化复制自工作进程（`--internal-macos-copy-v1`）。
- **动态按规则重签名**：
  - 遍历副本内的 `.app`、`.framework`、`.appex`、`.xpc`、`.bundle` 及独立 Mach-O，按深度从内向外直接调用 `/usr/bin/codesign --force --sign - --timestamp=none --options runtime`，完成后执行 `codesign --verify --strict`。
  - 权益规则（替换原签名，移除 App Sandbox）：
    - 主 `QQ.app`：`allow-jit`、`disable-library-validation`、`allow-unsigned-executable-memory`（避免原生 hook 触发 `CODESIGNING Invalid Page`）。
    - 内嵌 `.app`（如 Electron Helper / Plugin 应用）：`allow-jit`、`disable-library-validation`。
    - 其余框架、扩展与独立原生库：无额外权益。
  - 已移除全树 `Inventory v4` 审计、`--internal-macos-signer-v1` / `--internal-macos-policy-v1` / `--internal-macos-signature-v1` / `--internal-macos-mount-v1` / `--internal-macos-release-v1` 全部自工作进程以及 `tests/probes/macos_assembly.rs`。

## 原创外部薄适配与多实例隔离

- **4 文件薄适配组**：`main.cjs`、`entry.cjs`、`bridge.cjs` 与 `friend_requests.cjs`（见 [specs/api-coverage.md](api-coverage.md)）。
  - `entry.cjs` 使用 Electron `original-fs` 检查物理路径（避开普通 `fs` 将 `application.asar` 虚拟化为目录），先调用 `app.setPath(...)` 将全部 Electron 路径指向实例隔离目录，再拦截 `wrapper.node` 将原 QQ 的 `getNTWrapperSession("nt_1")` 与 `loginService` 转交原版 `nativeLoader.cjs`，初始化完成后挂载 `friend_requests.cjs`；原 QQ 入口返回后经 `setImmediate` 恢复内存中的 `globalThis.launcher.installPathPkgJson.main`。
  - 副本 `Contents/Resources/app/package.json` 仅修改 `main` 指向已发布的适配器入口。
- **数据隔离与环境变量**：
  - 每个实例拥有独立的 `profile-home` 与 `napcat-data/{config,logs,cache,plugins}`，同实例重启与切版继承同一 `profile-home` 以延续 QQ 数据，API/control/JWT 凭据按次生成。
  - 启动时直接启动副本 `Contents/MacOS/QQ`（已移除 Apple 废弃的 `sandbox-exec` 包装与 `sandbox/history`），设置 `HOME`、`CFFIXED_USER_HOME`（指向实例 `profile-home`）、`NAPCAT_WORKDIR`（指向 `napcat-data`）与 `NAPCAT_WEBUI_JWT_SECRET_KEY`（不使用会被上游打印到日志的 `NAPCAT_WEBUI_SECRET_KEY`）。

## 凭据、传输与进程管理

- **凭据存储**：本地状态不再使用 Keychain HMAC 签名；实例随机生成的 NapCat API/WebUI/JWT token 保存在状态目录的 `0600` 私有文件（`credentials.json`）中，已移除 macOS Keychain 适配器、`--authorize-keychain` 及授权自工作进程，避免 ad-hoc 二进制升级触发系统 Keychain 弹窗。
- **传输与进程控制**：目标形态下统一使用单栈 `reqwest` 与随机 Bearer Token；进程停止改为记录 PID + 启动时间并通过常规进程组 / `SIGTERM` → `SIGKILL` 清理受管进程树，移除 `build.rs`、`cc` 与剩余 3 个 C 适配文件（`census.c`/`socket.c`/`terminate.c`；`disk.c` 已在 Phase 3 移除）。*当前代码仍使用 `audit_token` 与 `census.c`/`socket.c`/`terminate.c`（Phase 4 移除）。*
