# RFC-0006：CLI 数据契约单一来源

状态：已采纳（Accepted；正则守卫与 Schema 组合展开策略已由 [0010-pragmatic-simplification.md](0010-pragmatic-simplification.md) 修订）。现行契约见 [specs/cli.md](../specs/cli.md#输出信封退出码与单源契约)。

## 问题与决策

手写 JSON Schema 与实际序列化响应分离维护容易漂移，导致 Agent 无法可靠依赖字段、默认值与错误结构。决定采用 `schemars` 从实际 `Serialize` 输出 DTO 派生响应 Schema，输入 Schema 直接复用 Clap 命令定义与共享语义规则表。

## 取舍

- 不维护仅供 Schema 使用的 DTO 副本，不自研宏框架，移除所有手写输出 Schema 与全局 `Value` 透传桥。
- 公共领域字段严格类型化；仅 `SchemaDocument`（`discovery.rs`）与 [0009-api-coverage-and-direct-call.md](0009-api-coverage-and-direct-call.md) 的直接 API 动态 `params`/`result`（`api/json.rs`）作为具名协议边界允许 `Value`。
- 静态 Schema 负责结构与语法约束；权限、在线身份、签名、整数范围与时间先后仍由运行时校验。
