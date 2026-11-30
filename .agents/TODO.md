# 待办事项

记录当前尚未完成的工作、架构减负路线与阻塞项（当前代码基线：`v0.2.3`）。

## 架构减负与门禁清理（RFC-0010）

背景与决策见 [rfcs/0010-pragmatic-simplification.md](rfcs/0010-pragmatic-simplification.md)，对应目标规范见 [architecture.md](architecture.md)、[specs/cli.md](specs/cli.md)、[specs/runtime.md](specs/runtime.md)、[specs/macos-runtime.md](specs/macos-runtime.md) 与 [specs/release.md](specs/release.md)。

- [x] **Phase 1：解绑官僚门禁、修锁与清理开发脚本**
  - 移除 `COMPATIBILITY_UNKNOWN` 硬拦截、`--verify-compatibility` 强制首启仪式（保留隐藏兼容空参数）与 `k1`/`k2` 本地实证启动门禁；`doctor` 保持只读诊断且不再仅因 `unknown` 将 `canStart` 置为 `false`。
  - `napcat install` 保留推荐版本（`v4.18.41` / `v4.18.38` / `v4.18.37`）SHA-256 校验，同时支持显式指定任意 semver GitHub Release 版本或本地 `--from <zip>`。
  - `--request-id` 改为全量写命令与 `napcat start --new` 的可选幂等键；修复 `src/requests/ledger.rs` 持有全局 `state.lock` 跨越网络调用的违例（写 `pending` 后释放短锁，写完后再短锁提交终态）。
  - 删除 `scripts/check-architecture.ps1` 与 `scripts/check-contracts.ps1`；去掉 `scripts/check.ps1` / `scripts/check-macos.sh` 的全局 `-j1` 与全局 `--test-threads=1`（macOS 仅对并发争抢 `hdiutil`/`sandbox-exec` 的少量单测局部串行，待 Phase 3 移除）。
  - 简化打包与安装器校验（`scripts/macos_release.py`、`scripts/install-macos.sh`），对 `skills/qq-cli/**` 改用目录规则校验而非多处逐文件硬编码（Windows `scripts/release.psm1` 已按目录规则校验）。
  - 清理 `Cargo.toml` 中冗余的 `=x.y.z` 精确小版本死锁；简化 `src/cli/rules.rs` 171 条附件组合 JSON Schema 展开（保留 `core/contracts/scalar.rs` 71 行以维持 `const: true/false` 契约派生）；清理本地未跟踪的 `artifacts/macos-*-validation/` 残留。
- [ ] **Phase 2：移除本地状态 HMAC 签名与 26 目录状态机**
  - **待确认**：Phase 2 启动前与维护者最终确认 macOS 实例 token 存储——默认 `0600` 私有文件（彻底消除 ad-hoc 升级触发 Keychain 弹窗）还是保留可选 Keychain。
  - 取消 `storage/references.rs` 的 30 种 HMAC 前缀与 26 个状态目录，收敛为 `registry.json` + `instances/<id>/` + 常规 `tempfile` 原子替换；移除 `storage/state/durable.rs` 与拒绝系统路径符号链接（如 `/tmp`）的限制，移除 Windows `whoami.exe`/`icacls.exe` 外部进程调用。
  - 将 `message-ref`/`media-ref`/`cursor` 改为自包含编码或带上限/TTL 的轻量缓存，消除 `references/` 无限增长；移除 `--authorize-keychain` 与授权自工作进程。
  - 简化出站附件临时副本（保留发前复制以防 NapCat 删用户原文件，改为发后/过期自动清理，移除 `a1` 签名与复杂保留链）。
- [ ] **Phase 3：macOS 运行时与装配瘦身**
  - 支持从本机 `/Applications/QQ.app` 或指定/官方 DMG 建立专用副本，以标准 `hdiutil attach/detach` + `ditto`/`cp -cR` 替换 4,700 行 `m2` 挂载与 `copy/worker.rs`，解除单一 `QQ 7.0.2-53644` 全树哈希与 43 角色硬编码死锁。
  - 改为按规则动态从内向外直接调用 `codesign`，移除 `bundle/mod.rs` 全树指纹审计与 `signing/supervisor.rs`、`signing/worker.rs`、`signature/worker.rs`；将 macOS 启动超时预算回落至常规范围。
  - 移除已废弃的 `sandbox-exec`、`sandbox/history`、全部 7 个 `--internal-macos-*` 隐藏自工作进程与 `tests/probes/macos_assembly.rs`；保留 4 文件原创薄适配（`entry.cjs`/`bridge.cjs`/`main.cjs`/`friend_requests.cjs`）与 `profile-home`/`NAPCAT_WORKDIR` 多实例数据隔离。
- [ ] **Phase 4：单栈 HTTP 传输与轻量进程管理**
  - 统一为单栈 `reqwest`，移除 `transport/owned_wire.rs`、`transport/ownership.rs` 及 `Cargo.toml` 中的 `hyper`/`hyper-util`/`http-body-util`/`tokio` 依赖。
  - 删除 `build.rs`、`cc` 及 4 个 macOS C 适配文件（`census.c`/`socket.c`/`terminate.c`/`disk.c`）；双平台进程管理简化为记录 PID + 启动时间与常规进程树终止（简化 `src/native/windows/job/` 与 `src/napcat/runtime/macos/stop/`）。
  - 同步更新 `README.md`、`CONTRIBUTING.md` 与 `skills/`（产品文档改动按 [specs/release.md](specs/release.md) 建 changeset）。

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

- [ ] **早期测试遗留的两个本机 Keychain 合成条目**：早期 macOS 集成测试在随机临时状态目录创建了两个仅含合成签名密钥的 Keychain 条目，因跨测试清理失败且原临时目录已删，精确 `service` 哈希未知。
  - 已查：条目不含真实账号、聊天或凭据；测试本身已不再产生新残留。
  - 下一步：在获准只读查询本机 Keychain 元数据后定位精确 `service` 再单独删除，不批量清理既有 Keychain 条目。
