# RFC-0007：自动检查、持续交付与分发边界

状态：已采纳（Accepted）。现行规范见 [specs/release.md](../specs/release.md)，发布与 CI 记录见 [evidence/release-ci.md](../evidence/release-ci.md)。

## 决策与取舍

- **单一发布编排**：由 Semifold 统一管理版本（以 `Cargo.toml` 为唯一来源）、发布 PR、tag、changelog、GitHub Release 与 `crates.io` 发布，避免双套版本真值；首次稳定版直接以 `0.1.0` 发布。
- **门禁先行**：PR 与 `main` 复用同一套原生质量检查，全部平台质量 job 通过后再进入发布阶段。
- **分发边界**：原创代码采用 `MIT OR Apache-2.0`，仅分发 CLI、README、双许可证、Skill 与校验清单；内部上下文统一收敛至 `.agents/` 并从源码包和二进制包排除，不分发 QQ/NapCat、凭据或私人实验材料。
- **免开发工具安装**：Windows 与 macOS 一键安装脚本不要求终端用户预装 Git、Rust、Node.js 或 Python，便于 Agent 直接按仓库说明完成配置。
