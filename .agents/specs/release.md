# 仓库、版本与发布规范

定义版本管理、变更集规则、CI/CD 门禁和双平台分发边界。具体工作流配置见 `.github/workflows/`，脚本实现见 `scripts/`，本地开发命令见 [CONTRIBUTING.md](../../CONTRIBUTING.md)。

## 版本与变更集

- **唯一版本来源**：`Cargo.toml`（Semifold 使用 `rust` resolver，配置见 `.changes/config.toml`）；同步提交 `Cargo.lock`，工具链版本固定在 `rust-toolchain.toml` 并与 `rust-version` 一致。
- **何时建 changeset**：影响发布内容、CLI 行为、脚本或用户文档（`README.md`、`CONTRIBUTING.md`、`skills/`）的改动需要建 changeset（纯文档用 `patch:chore`）；纯 Agent 上下文改动（`AGENTS.md`、`.agents/`）不建 changeset。
- **本地禁区**：不在本地手工消费 `.changes/` 或执行 `semifold ci` / `semifold version` / `semifold publish`（含消费型 dry-run）。检查状态用 `semifold config sync --check` 与 `semifold status`。
- **许可证**：仓库原创代码统一采用 `MIT OR Apache-2.0`，双许可证文件随源码包与二进制 ZIP 一同分发。

## 自动化与 CI/CD

| 工作流 | 触发与职责 |
| --- | --- |
| `.github/workflows/quality.yaml` | PR、手动触发及 CD 复用的质量门禁：分别在 Windows x64（`scripts/check.ps1` + `scripts/package-release.ps1`）与原生 Apple Silicon `macos-15`（`scripts/check-macos.sh` + `scripts/package-macos.sh`，显式校验 `uname -m == arm64`）执行；双平台均需 Node.js 22+ 运行原创适配器合成测试（无 npm 依赖，CLI 运行时不依赖 Node）。先 `cargo fetch --locked` 再离线验收并上传按 SHA 命名的平台产物（保留 7 天）。 |
| `.github/workflows/semifold-status.yaml` | 同仓 PR 上报告发布计划；fork PR 只跑无写权限的质量检查，不使用 `pull_request_target` 执行贡献者代码。 |
| `.github/workflows/semifold-ci.yaml` | `main` 推送后先通过全部质量门禁，下载双平台产物并调用 `scripts/release_assets.py` 校验版本与原摘要、生成公共 `SHA256SUMS`，再串行运行 `semifold ci` 编排版本 PR、tag、changelog、GitHub Release 及 `cargo publish --locked`（`CARGO_REGISTRY_TOKEN` 仅注入受信发布步骤，`post-version` 用 `cargo update --workspace --offline` 仅同步 workspace 锁）。 |

工作流在调用 Semifold 前需清理 `setup-semifold` 可能留在根目录的未跟踪临时 `install.ps1` 并确保工作区干净，避免被版本提交打包。

## 分发边界与安装器

- **允许分发**：仅原创 CLI 二进制、`README.md`、`LICENSE-MIT`、`LICENSE-APACHE`、白名单内的 `skills/`，以及源码包允许清单（见 `Cargo.toml` 的 `include` 与 `scripts/check-package.ps1`）。
- **禁止分发**：`.agents/` 内部上下文、QQ 或 NapCat 上游产物、凭据、运行状态及私人实验材料。
- **打包校验**：Windows（`scripts/package-release.ps1` / `release.psm1`）与 macOS（`scripts/package-macos.sh` / `macos_release.py`）均校验目标架构（macOS 为 thin arm64 Mach-O）、版本号、白名单文件、禁止符号链接，且独占创建输出、不覆盖已有归档。Python 仅用于开发与 CI 打包/汇总，不是终端用户运行依赖。
- **一键安装器**：最终用户无需安装 Git、Rust、Node.js 或 Python：
  - Windows：`scripts/install.ps1`（兼容 PS 5.1 与 PS 7），校验 `SHA256SUMS` 并安装到 `%LOCALAPPDATA%\Programs\qq-cli`。
  - macOS：`scripts/install-macos.sh`（仅用系统 Bash/curl/JXA/ditto），校验摘要、白名单条目（同时接受原 9 文件与扩展 14 文件 Skill 完整布局，拒绝缺页或混合子集）与 thin arm64 架构，按归档摘要保存在 `~/.local/lib/qq-cli/versions/<sha256>` 并原子切换 `~/.local/bin/qq-cli` 符号链接；保留旧版本槽，`--uninstall` 仅移除受管命令链接，不删除版本槽、QQ 数据或 Keychain 条目，不清除 quarantine。

相关决策见 [rfcs/0007-automation-delivery.md](../rfcs/0007-automation-delivery.md)，已验证结果见 [evidence/release-ci.md](../evidence/release-ci.md)。
