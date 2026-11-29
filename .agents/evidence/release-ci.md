# 发布与双平台原生 CI 验证记录

汇总已完成的正式发布与双平台托管原生 CI 的排障结论。相关工作流规范见 [specs/release.md](../specs/release.md)，各版本详细变更见 [CHANGELOG.md](../../CHANGELOG.md)。

## 已发布版本基线

- **`v0.1.0`（2026-10-22，[PR #1](https://github.com/noctisynth/qq-cli/pull/1) / `7ea26b9`）**：首次 Windows 稳定发布，端到端打通 Semifold 版本 PR、tag、GitHub Release（`windows-x86_64.zip` + `SHA256SUMS`）、`crates.io`（`MIT OR Apache-2.0`）以及 PowerShell 5.1 / 7 隔离目录在线安装复核。
- **`v0.1.1` → `v0.2.3`（`da7eef8` 至 `a4aff6a`）**：陆续完成 Apple Silicon macOS 双平台打包与发布（`v0.1.1`）、全量 NapCat API 覆盖与直接调用（`v0.2.0`）、普通好友申请适配与持续事件监听（`v0.2.1`）、语音发送与 CLI 驱动 Skill（`v0.2.2`）以及 Windows 路径别名与跨开机旧运行收尾（`v0.2.3`）。

## 托管双平台 CI 暴露并修复的跨环境差异

- **`setup-semifold` 根目录残留**：Windows action 会在仓库根留下未跟踪的临时 `install.ps1` 并被 Semifold 带入版本提交；已通过 `feffbda` 在工作流中定向清理该未跟踪文件并检查工作区干净。
- **macOS 15 系统报告与工具差异**（[run #40567972559](https://github.com/noctisynth/qq-cli/actions/runs/40567972559)）：
  - 无关预挂载系统镜像缺少 `image-encrypted`：改为可选字段，目标受管镜像仍严格要求 `Some(false)`。
  - `plutil` 无法将 plist `Data` 转为 JSON：改用锁定 MIT 许可的 `plist 1.8.0` 直接解析 `hdiutil`/`ioreg` 原始 plist，忽略无关 `Data`/`Date`。
  - macOS 15 的 `ditto` 会丢失零长度 xattr（macOS 27 未复现）：对应合成测试改用受控 `copy_to_new` 校验空属性保留与删除拒绝。
- **Windows Schannel TLS 与路径/时序夹具差异**：
  - Schannel 拒绝 CA 与叶证书同名 DN（`0x80096004`）：测试夹具分离 CA/叶证书 CN 并补充 Authority Key Identifier，生产 TLS 校验未放宽。
  - Windows 临时目录 8.3 短名与规范长名不一致（[run #41075148958](https://github.com/noctisynth/qq-cli/actions/runs/41075148958)）：启动夹具统一复用 canonicalize 期望助手；macOS 适配发布夹具同步升级为 4 文件校验（含 `friend_requests.cjs`）。
  - 测试时序假设：Windows CLI 合成服务补显式就绪信号再算 5 秒请求截止；macOS 释放正例在确认 `unmount`/`eject` 成功后于 60 秒预算内用同一签名日志只读恢复至 `Released`（禁止重派回调）。
- **macOS 安装器 Skill 布局兼容**：`v0.2.0` 扩展至 14 文件 Skill 后，更新 `scripts/install-macos.sh` 同时接受完整 9 文件旧布局与 14 文件新布局，确保 `main` 安装器兼容既有与新版 Release。

## 何时需要重验

- 修改 `.github/workflows/`、`scripts/`、`.changes/config.toml`、`Cargo.toml` 的 `include` 或新增发布目标平台。
- 在公开 GitHub Release 上补齐 `install-macos.sh` 线上安装/升级与干净 Windows 升级复核（见 [TODO.md](../TODO.md)）。
