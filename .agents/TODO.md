# 待办事项

记录当前尚未完成的工作、架构减负路线与阻塞项（当前代码基线：`v0.3.0+`）。

## 架构减负与门禁清理（RFC-0010）

背景与决策见 [rfcs/0010-pragmatic-simplification.md](rfcs/0010-pragmatic-simplification.md)，对应目标规范见 [architecture.md](architecture.md)、[specs/cli.md](specs/cli.md)、[specs/runtime.md](specs/runtime.md)、[specs/macos-runtime.md](specs/macos-runtime.md) 与 [specs/release.md](specs/release.md)。

- [x] **Phase 1：解绑官僚门禁、修锁与清理开发脚本**
  - 移除 `COMPATIBILITY_UNKNOWN` 硬拦截、`--verify-compatibility` 强制首启仪式（保留隐藏兼容空参数）与 `k1`/`k2` 本地实证启动门禁；`doctor` 保持只读诊断且不再仅因 `unknown` 将 `canStart` 置为 `false`。
  - `napcat install` 保留推荐版本（`v4.18.41` / `v4.18.38` / `v4.18.37`）SHA-256 校验，同时支持显式指定任意 semver GitHub Release 版本或本地 `--from <zip>`。
  - `--request-id` 改为全量写命令与 `napcat start --new` 的可选幂等键；修复 `src/requests/ledger.rs` 持有全局 `state.lock` 跨越网络调用的违例（写 `pending` 后释放短锁，写完后再短锁提交终态）。
  - 删除 `scripts/check-architecture.ps1` 与 `scripts/check-contracts.ps1`；去掉 `scripts/check.ps1` / `scripts/check-macos.sh` 的全局 `-j1` 与全局 `--test-threads=1`（macOS 仅对并发争抢 `hdiutil`/`sandbox-exec` 的少量单测局部串行，待 Phase 3 移除）。
  - 简化打包与安装器校验（`scripts/macos_release.py`、`scripts/install-macos.sh`），对 `skills/qq-cli/**` 改用目录规则校验而非多处逐文件硬编码（Windows `scripts/release.psm1` 已按目录规则校验）。
  - 清理 `Cargo.toml` 中冗余的 `=x.y.z` 精确小版本死锁；简化 `src/cli/rules.rs` 171 条附件组合 JSON Schema 展开（保留 `core/contracts/scalar.rs` 71 行以维持 `const: true/false` 契约派生）；清理本地未跟踪的 `artifacts/macos-*-validation/` 残留。
- [x] **Phase 2：移除本地状态 HMAC 签名与耐久层、简化凭据与引用**
  - macOS/Unix 凭据改为 `<state_dir>/credentials.json`（`0600` 私有文件），移除 macOS Keychain 适配器、`--authorize-keychain` 与授权自工作进程（`--internal-macos-keychain-authorization-v1`）。
  - 移除 `storage/references.rs` 的 HMAC 签名与 `hmac` 依赖、`reference-signing-key`、`SIGNING_KEY_REQUIRED` 及 26 目录签名检查；删除 `storage/state/durable/`（~1,500 行）、放开 `/tmp` 等祖先路径符号链接限制、移除 Windows `whoami.exe`/`icacls.exe` 外部进程调用。
  - 将公开句柄 `m1`/`f1`/`c1`/`h1`/`e1` 改为自包含 base64url 编码（零磁盘写入，消除 `references/` 无限增长），`w1` 监听检查点改为带 64 条上限/24h TTL 的有界文件缓存。
  - 简化出站附件临时副本：移除 `a1` 签名与 `attachment-removals/` 日志目录，直接在 `.qq-cli-attachment.json` 保存元数据，预检/鉴权失败自动清理临时副本，`media prune` 支持清理无 `--request-id` 过期副本（其余 macOS 运行时内部目录随 Phase 3 一并移除）。
- [x] **Phase 3：macOS 运行时与装配瘦身**
  - 支持从本机 `/Applications/QQ.app`（或 `QQ_CLI_QQ_APP`）与指定/官方 DMG 建立专用副本，以标准 `hdiutil attach/detach`（RAII 自动卸载）+ `cp -cR`/`ditto` 替换 4,700 行 `m2` 挂载、`disk.c` 与 `copy/worker.rs`，解除单一 `QQ 7.0.2-53644` 全树哈希与 43 角色硬编码死锁。
  - 改为按规则动态从内向外直接调用 `codesign`，移除 `bundle/mod.rs` 全树指纹审计与 `signing/supervisor.rs`、`signing/worker.rs`、`signature/worker.rs`、`acl.rs`、`xattr.rs`；将 macOS 启动超时预算回落至默认 120 秒 / 上限 600 秒。
  - 移除已废弃的 `sandbox-exec`、`sandbox/history`、全部剩余 `--internal-macos-*` 隐藏自工作进程与 `tests/probes/macos_assembly.rs`，`scripts/check-macos.sh` 恢复全量并行单测；保留 4 文件原创薄适配（`entry.cjs`/`bridge.cjs`/`main.cjs`/`friend_requests.cjs`）与 `profile-home`/`NAPCAT_WORKDIR` 多实例数据隔离。
- [x] **Phase 4：单栈 HTTP 传输与轻量进程管理**
  - 统一为单栈 `reqwest`（`LoopbackHttp`），移除 `transport/owned_wire.rs`、`transport/ownership.rs` 及 `Cargo.toml` 中的 `hyper`/`hyper-util`/`http-body-util`/`tokio` 依赖。
  - 删除 `build.rs`、`cc` 及剩余 3 个 macOS C 适配文件（`census.c`/`socket.c`/`terminate.c`）；macOS 进程停止简化为校验 PID + 启动时间并通过专用进程组 `SIGTERM` → `SIGKILL` 终止（简化 `src/napcat/runtime/macos/stop/` 与 `src/native/macos/process.rs`）。
  - 同步更新 `README.md`、`CONTRIBUTING.md`、`skills/qq-cli/references/runtime-macos.md` 与 `.agents/` 规范文档，并补充 Semifold changeset。

## Windows 侧后续评估与减负（待 Windows 真机迭代实测）

- [x] **移除 Windows 内核 TCP 表 socket 反查与多余全局凭据锁**：已删除 `src/native/windows/job/tcp.rs`（`GetExtendedTcpTable` / `BoundStream`、`Win32_NetworkManagement_IpHelper`、`Win32_Networking_WinSock`）与 `src/native/windows/credential_lock/`（保留 Windows Credential Manager 本身，移除多余的全局命名互斥锁）；`run_job` 服务绑定改为基于受管 Job 成员与镜像路径匹配。
- [ ] **评估精简 Windows Job 保活与启动层**：在真实 Windows 环境下评估 `src/native/windows/job/retain.rs`（保活子进程 / `DuplicateHandle`）与 `src/napcat/runtime/run_job/` 是否可进一步简化（Windows Credential Manager 因无 macOS Keychain 弹窗痛点，暂按现行实现保留）。
- [ ] **双端生命周期状态机收敛**：评估合并或精简 `src/napcat/runtime/` 与 `src/napcat/runtime/macos/` 中平行的碎片状态机（`start_intent`、`version_intent`、`generation`、`instance_creation`、`runtime_store`、`run_job`）。
- [ ] **Windows 真机全链路实测**：在 Windows x64 真机上实测 `v4.18.42` 在线安装、`napcat start`、`status`、`conversation list`、`contact card`、`contact friend-requests`、`media download`、`napcat restart` 与 `napcat stop`。

## 产品能力与真机验收

参考规范：[specs/api-coverage.md](specs/api-coverage.md)、[specs/cli.md](specs/cli.md)。

- [ ] **非语音消息段与剩余事件/通知类型**：按上游 Schema 补齐视频、普通/收藏表情、结构化 JSON/卡片/markdown 等消息段，以及表情回应、戳一戳、输入状态、文件传输、群管理变动、好友/加群请求等通知事件，减少 `supported: false` 占位。
- [ ] **剩余载荷 Schema 核对**：补齐直接 API 目录中尚未生成派生 `parameterSchema` 的混合消息/合并转发/复合操作载荷；跟踪上游空处理器（`get_guild_list`、`get_guild_service_profile`）与兼容占位（`check_url_safely`、`get_online_clients`、`_get_model_show`）。
- [ ] **真机回归与新能力验收**：在获准范围内实测 RFC-0010 重构后的双平台完整生命周期（含多版本 QQ/macOS 与双账号并行），以及 v0.2.x 新增能力（直接 `api call`/`stream`、扩展领域命令、`contact friend-requests`、语音下载/转写/发送、`event watch --continuous`）和 Codex/OpenCode 宿主闭环。

## 发布与上游审计

参考规范：[specs/release.md](specs/release.md)；已有证据：[evidence/release-ci.md](evidence/release-ci.md)、[evidence/upstream-napcat.md](evidence/upstream-napcat.md)。

- [ ] **线上双平台安装/升级复核与签名策略**：在正式 Release 上实测 `install-macos.sh` 与 `install.ps1` 的安装/升级；评估代码签名/公证策略与 Windows Defender 误报观察。
- [ ] **上游来源与许可审计**：补齐 NapCat 自定义许可与第三方依赖通知的发布审计，以及 Windows 预编译加载器（`napimain.exe`/`napiloader.dll`）的来源与维护依据（属发布审计，不阻断运行）。

## 环境遗留

- [x] **早期测试遗留的本机 Keychain 合成条目与僵尸测试 DMG**：已核实并清理 `login.keychain-db` 中 10 个孤儿临时目录对应的全部 44 条 `qq-cli-*` 测试条目，以及 4 个未卸载的 `.tmp*` 测试 DMG 挂载；Phase 2 已移除 macOS Keychain 依赖，后续测试不再产生此类残留。
