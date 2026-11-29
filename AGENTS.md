# qq-cli 协作指引

## 上下文导航

按当前任务的主题读取对应文档；想知道现行实现看代码与测试，想知道目标契约看规范，想知道当初为什么这样选看提案或证据。

| 主题 | 文档 |
| --- | --- |
| Rust 模块边界、依赖方向与原生代码约定 | [architecture.md](.agents/architecture.md) |
| CLI 命令、参数预算、JSON/Schema、消息/媒体与事件流 | [specs/cli.md](.agents/specs/cli.md) |
| NapCat 能力覆盖矩阵、直接 `api` 调用、语音与扩展领域任务 | [specs/api-coverage.md](.agents/specs/api-coverage.md) |
| NapCat 安装、实例生命周期与 Windows 运行机制 | [specs/runtime.md](.agents/specs/runtime.md) |
| Apple Silicon macOS 运行适配、副本部署与重签名 | [specs/macos-runtime.md](.agents/specs/macos-runtime.md) |
| 仓库版本、Semifold 变更集与双平台 CI/发布 | [specs/release.md](.agents/specs/release.md) |
| 重构路线、未完成事项、剩余验收与环境遗留 | [TODO.md](.agents/TODO.md) |
| 需求背景与方案取舍（含减负重构方案 RFC-0010） | [.agents/rfcs/](.agents/rfcs/) |
| 上游核对与实测记录 | [upstream-napcat](.agents/evidence/upstream-napcat.md) · [windows-live](.agents/evidence/windows-live.md) · [macos-live](.agents/evidence/macos-live.md) · [release-ci](.agents/evidence/release-ci.md) |

本地构建与检查命令见 [CONTRIBUTING.md](CONTRIBUTING.md)（Windows 跑 `scripts/check.ps1`，Apple Silicon macOS 跑 `scripts/check-macos.sh`）。

## 协作与安全规则

- **务实的威胁模型边界**：本项目是单用户本机运行的 CLI，重点防误操作、防凭据泄露到参数/日志、防用户文件被上游删除与防并发状态损坏；不为防同 UID 本地恶意进程引入自工作进程、C 内核反查、本地 JSON 的 HMAC 账本或已废弃的沙箱（详见 [RFC-0010](.agents/rfcs/0010-pragmatic-simplification.md)）。
- **真实 QQ 操作须有当前会话授权**：启动、登录、停止、读取和发送必须限定在当前对话明确批准的目标与范围内；历史实验不延续授权。不得接管、挤掉或终止无关 QQ 会话。
- **未知写入结果禁止自动重试**：消息发送、直接 API 写入与生命周期写入进入未知结果后，保留原记录并查询核对，不自动重发或重建。
- **隐私与原创边界**：公开文档、上下文与测试夹具不得包含本机路径、账号、聊天内容、凭据或设备标识。私人实验材料和上游产物留在忽略目录，仓库仅提交原创内容。
- **上游许可按发布审计处理**：NapCat 许可与原生来源缺口记为发布审计事项（见 [upstream-napcat.md](.agents/evidence/upstream-napcat.md)），不在运行时设硬阻断。
- **上下文维护**：同一约定只在一个规范里写清，其他地方用链接指向；决定变化时原地更新对应规范，并如实注明规范与当前代码的差异。
- **变更集与提交**：纯 Agent 上下文改动（`AGENTS.md`、`.agents/`）不建 changeset；产品代码或用户文档变更按 [specs/release.md](.agents/specs/release.md) 处理。不手工消费 changeset，不在本地执行 `semifold ci/version/publish`。可独立验收的改动可直接本地提交，推送与发布另行确认。
