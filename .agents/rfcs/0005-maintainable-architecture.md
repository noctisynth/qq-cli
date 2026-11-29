# RFC-0005：Rust 模块职责与可维护性

状态：已采纳（Accepted；正则门禁脚本与原生 `unsafe` 范围已由 [0010-pragmatic-simplification.md](0010-pragmatic-simplification.md) 修订）。现行模块边界见 [architecture.md](../architecture.md)。

## 问题与决策

早期根模块平铺、应用入口混杂编排与展示、启动内核直接构造 CLI 响应，影响定位与演进。决定按职责收敛为 9 个子系统（`app`/`cli`/`core`/`storage`/`requests`/`messaging`/`napcat`/`native`/`transport`），应用层负责用例编排，领域与启动内核不构造 CLI 响应，`unsafe` 仅放行在明确受审的平台原生边界模块上。

## 取舍

- 不在 `src/lib.rs` 保留旧路径兼容别名，不引入掩盖耦合的通用服务容器或无必要多 crate 拆分。
- 重构保持既有命令、字段、授权顺序、离线行为与防重语义不变。
- 用 [scripts/check-architecture.ps1](../../scripts/check-architecture.ps1) 守卫模块边界、反向依赖和 `unsafe` 清单，持续约束后续新增代码（包括 macOS 平台实现与扩展任务）。
