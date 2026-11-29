# RFC-0001：无 LiteLoader 的桌面会话接入

状态：已替代（Superseded）。产品范围见 [0002-cli-api-client.md](0002-cli-api-client.md)，环境管理见 [0003-managed-runtime.md](0003-managed-runtime.md)，Apple Silicon 扩展见 [0008-platform-runtime.md](0008-platform-runtime.md)。

## 背景与结论

本提案最初用于调研保留官方 QQ 窗口、共享个人会话且不依赖 LiteLoader 的技术路径：优先评估原版 NapCat Framework 接入，缺少入口时再论证最小外部适配，不预设 fork NapCat，也不以 Shell 独立会话冒充共享官方 GUI。

该目标已分别落地为现行规范与证据：

- 通用接入与 Windows 运行机制：[specs/runtime.md](../specs/runtime.md)
- Apple Silicon macOS 运行适配：[specs/macos-runtime.md](../specs/macos-runtime.md)
- 上游加载器追溯与账号风险：[evidence/upstream-napcat.md](../evidence/upstream-napcat.md)
