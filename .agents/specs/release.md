# 仓库、版本与发布规范

定义版本管理、变更集规则、CI/CD 门禁和双平台分发边界。具体工作流配置见 `.github/workflows/`，脚本实现见 `scripts/`，本地开发命令见 [CONTRIBUTING.md](../../CONTRIBUTING.md)。相关决策见 [rfcs/0007-automation-delivery.md](../rfcs/0007-automation-delivery.md) 与 [rfcs/0010-pragmatic-simplification.md](../rfcs/0010-pragmatic-simplification.md)，历史发布验证见 [evidence/release-ci.md](../evidence/release-ci.md)。

## 版本、依赖与变更集

- **唯一版本来源**：`Cargo.toml`（Semifold 使用 `rust` resolver，配置见 `.changes/config.toml`）；同步提交 `Cargo.lock` 锁定精确依赖版本，`Cargo.toml` 使用常规 semver 要求，不滥用 `=x.y.z` 死锁小版本（*当前 `v0.2.3` 含多处 `=x.y.z`，Phase 1 清理*）。工具链版本固定在 `rust-toolchain.toml`。
- **何时建 changeset**：影响发布内容、CLI 行为、脚本或用户文档（`README.md`、`CONTRIBUTING.md`、`skills/`）的改动需要建 changeset（纯文档用 `patch:chore`）；纯 Agent 上下文改动（`AGENTS.md`、`.agents/`）不建 changeset。
- **本地禁区**：不在本地手工消费 `.changes/` 或执行 `semifold ci` / `semifold version` / `semifold publish`（含消费型 dry-run）。检查状态用 `semifold config sync --check` 与 `semifold status`。
- **许可证**：仓库原创代码统一采用 `MIT OR Apache-2.0`，双许可证文件随源码包与二进制 ZIP 一同分发。

## 自动化与 CI/CD

| 工作流 | 触发与职责 |
| --- | --- |
| `.github/workflows/quality.yaml` | PR、手动触发及 CD 复用的质量门禁：分别在 Windows x64（`scripts/check.ps1` + `scripts/package-release.ps1`）与原生 Apple Silicon `macos-15`（`scripts/check-macos.sh` + `scripts/package-macos.sh`，校验 `uname -m == arm64`）执行；双平台需 Node.js 22+ 运行原创适配器合成测试（无 npm 依赖，CLI 运行时不依赖 Node）。先 `cargo fetch --locked` 再离线验收并上传按 SHA 命名的平台产物（保留 7 天）。 |
| `.github/workflows/semifold-status.yaml` | 同仓 PR 上报告发布计划；fork PR 只跑无写权限的质量检查，不使用 `pull_request_target` 执行贡献者代码。 |
| `.github/workflows/semifold-ci.yaml` | `main` 推送后先通过全部质量门禁，下载双平台产物并调用 `scripts/release_assets.py` 校验版本与原摘要、生成公共 `SHA256SUMS`，再串行运行 `semifold ci` 编排版本 PR、tag、changelog、GitHub Release 及 `cargo publish --locked`（`CARGO_REGISTRY_TOKEN` 仅注入受信发布步骤，`post-version` 用 `cargo update --workspace --offline` 仅同步 workspace 锁）。 |

- **务实本地与 CI 门禁**：保留 `fmt`、`clippy -D warnings`、单元/集成测试、Node 适配器测试、打包与安装器校验；**移除**脆弱正则脚本 `scripts/check-architecture.ps1` / `scripts/check-contracts.ps1`，取消全局 `cargo -j1` 单核限制（仅确有共享状态的测试局部串行），并清理 Phase 3 移除自工作进程后不再需要的 `tests/probes/macos_assembly.rs` 手工 `rustc` 编译步骤。*当前 `v0.2.3` 仍保留上述脚本与 `-j1`（Phase 1 & 3 清理）。*
- 工作流在调用 Semifold 前需清理 `setup-semifold` 可能留在根目录的未跟踪临时 `install.ps1` 并确保工作区干净。

## 分发边界与安装器

- **允许分发**：仅原创 CLI 二进制、`README.md`、`LICENSE-MIT`、`LICENSE-APACHE`、`skills/` 下的常规文件，以及源码包允许清单（见 `Cargo.toml` 的 `include` 与 `scripts/check-package.ps1`）。
- **禁止分发**：`.agents/` 内部上下文、QQ 或 NapCat 上游产物、凭据、运行状态及私人实验材料。
- **目录规则校验（非逐文件硬编码）**：打包脚本（`release.psm1`、`macos_release.py`）与安装器（`install.ps1`、`install-macos.sh`）校验目标架构、版本号、SHA-256、拒绝符号链接与路径穿越，并对 `skills/**` 采用目录白名单规则而非多处逐一硬编码每个 Markdown 文件名。*当前 `v0.2.3` 仍在 `macos_release.py` 与 `install-macos.sh` 中硬编码了具体 Skill 文件清单（Phase 1 简化）。*
- **一键安装器**：终端用户无需安装 Git、Rust、Node.js 或 Python：
  - Windows：`scripts/install.ps1`（兼容 PS 5.1 与 PS 7），校验 `SHA256SUMS` 并安装到 `%LOCALAPPDATA%\Programs\qq-cli`。
  - macOS：`scripts/install-macos.sh`（使用系统 Bash/curl/JXA/ditto），校验摘要、架构与条目安全规则，安装至 `~/.local/lib/qq-cli/versions/<sha256>` 并原子更新 `~/.local/bin/qq-cli`；`--uninstall` 仅移除命令链接，保留运行数据。
