# RFC-0010：务实化威胁模型、架构减负与门禁清理

状态：已采纳（Accepted，分阶段实施中；当前代码基线为 `v0.2.3`）。生效目标契约已同步至 [architecture.md](../architecture.md)、[specs/cli.md](../specs/cli.md)、[specs/runtime.md](../specs/runtime.md)、[specs/macos-runtime.md](../specs/macos-runtime.md) 与 [specs/release.md](../specs/release.md)，分阶段实施任务见 [TODO.md](../TODO.md)。

## 问题诊断

`v0.2.3` 虽已完成核心功能覆盖，但工程复杂度已严重失衡（`src/` 392 文件 / ~70.2k 行，`tests/` 102 文件 / ~30.6k 行）。根因是**威胁模型错配**：将单用户本机运行的 CLI 按“防同 UID 敌对进程实时 TOCTOU 攻防”的标准设计，造成大量低收益安全剧场与高维护成本：

- **macOS 运行时过度复杂（~21.5k 行）**：为复制、挂载、卸载和重签名 `QQ.app` 引入 7 个 `--internal-macos-*` 隐藏自工作进程、4 个 C 适配文件（`census.c`/`socket.c`/`terminate.c`/`disk.c`）、硬编码单一 QQ 7.0.2-53644 全树哈希与 43 个子 bundle 角色、以及 Apple 已废弃的 `sandbox-exec`，将首启默认超时拖至 900 秒。
- **本地状态全盘 HMAC 签名与 Keychain 连锁故障**：`storage/references.rs` 维护 30 种签名记录前缀与 26 个状态目录，将 `reference-signing-key` 放入 Keychain 导致 ad-hoc 升级即锁死状态，被迫叠加 `--authorize-keychain` 与多版本保留槽；且 `references/` 只写不删，长期使用无限膨胀。
- **双 HTTP 栈与内核反查**：为在已有随机 Bearer Token 的 `127.0.0.1` 请求前反查内核 socket 四元组，同时引入 `reqwest` 与 `hyper`+`tokio` 两套 HTTP 栈，并配套 Win32 命名 Job / `DuplicateHandle` 与 macOS `audit_token` 信号栈。
- **官僚式交互与开发门禁**：强锁 3 个 NapCat 版本、强制首次 `--verify-compatibility` 试验、强制所有写操作传 `--request-id`（且 `requests/ledger.rs` 实际持全局 `state.lock` 跨越网络调用，违背锁顺序约定）、脆弱正则检查脚本、`-j1` 单核串行检查、以及多处硬编码 Skill 文件白名单。

## 决策与务实边界

确立**单用户本机可信运行边界**：CLI 重点防**误操作、凭据泄露到参数/日志、用户文件被上游删除、并发状态损坏与端口冲突**；不再为防同 UID 恶意进程引入自工作进程、C/FFI 内核反查、本地 JSON 的 HMAC 自签账本或已废弃的 Seatbelt 沙箱。

### 保留的核心设计

- Agent 友好的紧凑 JSON / NDJSON 输出、`skill` / `schema` 自省与 `api call` / `api stream` 直接调用入口。
- 原创薄适配层（`entry.cjs`、`bridge.cjs`、`friend_requests.cjs`）与不依赖 LiteLoader、不修改上游 NapCat 的接入方式。
- 发送附件前创建临时副本保护用户原文件（规避 NapCat `createValidSendPicElement` 清理源路径），不先调 `upload_*`。
- 仅连接本机回环地址（`127.0.0.1` / `[::1]`）、禁用代理/重定向/自动重试、随机 Bearer Token 鉴权、凭据不进 CLI 参数与 stdout。
- 可选的 `--request-id` 写去重与未知结果离线查证能力。

### 采纳的简化方案

1. **放开门禁与修锁（Phase 1）**：移除 `COMPATIBILITY_UNKNOWN` 硬拦截与 `k1`/`k2` 实证门禁；`napcat install` 保留推荐版本校验同时支持显式版本与 `--from`；`--request-id` 改为可选并修复 `ledger.rs` 持锁跨网络调用；删除正则架构/契约脚本，取消全局 `-j1`，改为目录规则校验打包清单，移除 `Cargo.toml` 冗余 `=x.y.z` 锁与 171 条展开的 Schema 规则。
2. **状态与凭据轻量化（Phase 2）**：取消本地状态 HMAC 签名与 26 目录体系，收敛为 `registry.json` + `instances/<id>/` + 常规原子写（允许系统路径符号链接如 `/tmp`）；`message-ref`/`media-ref`/`cursor` 改为自包含编码或有界缓存；附件临时副本改为发后/定时清理；macOS 凭据默认采用 `0600` 私有文件（待 Phase 2 启动前与维护者最终确认是否保留可选 Keychain），移除 `--authorize-keychain`。
3. **macOS 运行时瘦身（Phase 3）**：支持从本机 `/Applications/QQ.app` 或指定/官方 DMG 复制专用副本，使用 `hdiutil attach/detach` + `ditto`/`cp -cR` + 运行时按规则从内到外直接 `codesign`；移除 `sandbox-exec`、全部 7 个 `--internal-macos-*` 隐藏自工作进程及独立 `tests/probes/macos_assembly.rs`。
4. **单栈传输与轻量进程管理（Phase 4）**：统一为单栈 `reqwest`，移除 `hyper`/`hyper-util`/`http-body-util`/`tokio` 与 `owned_wire`；删除 `build.rs`、`cc` 与 4 个 macOS C 适配文件；双平台进程管理简化为记录 PID + 启动时间与常规进程树终止。

## 与历史 RFC 的关系

- 修订 [0003-managed-runtime.md](0003-managed-runtime.md)：取消强制版本硬锁、兼容实证硬门禁与复杂签名日志体系。
- 修订 [0005-maintainable-architecture.md](0005-maintainable-architecture.md) 与 [0006-single-source-contracts.md](0006-single-source-contracts.md)：保留模块化与单源派生原则，废止正则脚本门禁与过度 DTO/Schema 体操。
- 修订 [0008-platform-runtime.md](0008-platform-runtime.md)：保留专用副本、薄适配与多实例数据隔离，废止固定单一 DMG 全树哈希、43 角色硬编码、自工作进程、C 内核适配、`sandbox-exec` 与强制 Keychain 授权。
