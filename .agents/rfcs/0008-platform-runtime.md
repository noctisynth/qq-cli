# RFC-0008：Apple Silicon macOS 支持需求

状态：已采纳（Accepted；DMG 锁定、重签名机制、沙箱、C 适配与 Keychain 策略已由 [0010-pragmatic-simplification.md](0010-pragmatic-simplification.md) 修订）。现行规范见 [specs/macos-runtime.md](../specs/macos-runtime.md)，真机证据见 [evidence/macos-live.md](../evidence/macos-live.md)，剩余任务见 [TODO.md](../TODO.md)。

## 目标

在原生 Apple Silicon（`aarch64-apple-darwin`）上提供与 Windows 一致的 QQ CLI 命令语义，保留官方 QQ 窗口并共享真实会话。复用协议与领域逻辑、隔离平台原生能力；不支持 Intel/Rosetta，不将本轮范围扩大到 Linux。

## 核心取舍

- 不依赖 LiteLoader，不 fork 或修改 NapCat；上游 `napcat.cjs` 不适配该版 Mac QQ 时，允许最小原创外部适配负责装配、原生对象转交、真实就绪观察与路径兼容。
- 基于固定官方 DMG 建立专用 QQ 副本并本地 ad-hoc 重签名，再配合外部沙箱运行；不修改系统原安装，不关闭 Gatekeeper/SIP，不接管或终止无关会话。
- Shell 独立会话不满足共享官方 GUI 要求；不承诺 Windows 专属扩展（如 OCR、WebUI 终端）在 macOS 对等。
- CLI 跨构建/升级触发 Keychain 访问拒绝时，由用户通过显式 `--authorize-keychain` 完成系统授权，日常调用保持无交互，不要求 Developer ID 证书，不复制或替换既有密钥。
- 进程与连接归属、凭据保护及精确停止边界不得因平台移植而降级。
