# Rust 工程架构

`src/` 根目录只保留 `lib.rs` 和 `main.rs`；内部模块路径不是稳定 SDK，对外契约由 [specs/cli.md](specs/cli.md)、[specs/api-coverage.md](specs/api-coverage.md) 与 `qq-cli schema` 界定。依赖方向与可见性优先通过 Rust 模块系统（`pub(crate)`）与 `cargo clippy` 约束，不依赖脆弱的正则源码扫描脚本（背景见 [rfcs/0010-pragmatic-simplification.md](rfcs/0010-pragmatic-simplification.md)）。

## 子系统划分

| 子系统 | 职责与核心入口 | 禁止依赖 |
| --- | --- | --- |
| `app` | 用例编排：管理命令（`administration`）、实例/引用解析（`selection`）、状态与登录观察（`status`）、生命周期（`runtime`）、消息读写（`messages`/`reads`）、事件流（`watch`）、客户端组合（`backend`）、诊断（`diagnostics`）、扩展领域任务与直接 API（`api`/`api_stream`） | — |
| `cli` | Clap 参数定义（`args`）、无 I/O 语义校验（`validation`/`rules`）、机器契约与派生 Schema（`registry`/`schema`/`input_schema`）、内嵌指引（`skill`）、有界流输出（`stream_output`） | — |
| `core` | 作用域/会话标识（`domain`）、错误（`error`）、截止时间（`deadline`）、输入标量（`input`）、输出信封（`output`）及类型化 DTO（`contracts/`） | 不依赖 `app`/`cli`；不创建进程、凭据或客户端 |
| `storage` | 配置（`config`）、本地状态锁与原子落盘（`state`）、凭据存储（`credentials`） | 不依赖 `app`/`cli` |
| `requests` | 可选 `--request-id` 去重 ledger 与离线查询（`ledger`/`query`） | — |
| `messaging` | 联系人/群/会话（`collection`）、消息读取/历史/导出（`read`/`history`/`export`/`content`）、发送与回执（`write`/`receipts`）、事件与检查点恢复（`events`/`watch`）、发送前临时附件副本与清理（`attachments`）、媒体下载（`media`） | — |
| `napcat` | 安装管理与校验（`install`）、QQ 发现（`qq`）、只读诊断（`doctor`）、受限 WebUI 登录观察（`control`）、实例生命周期（`runtime`） | 不依赖 `app`/`cli` |
| `native` | 最小平台进程能力（PID/启动时间观察、进程树终止） | 不依赖 `app`/`cli` |
| `transport` | OneBot HTTP/WS 客户端（`client`/`websocket`）、原生流式分帧（`stream`）、离线 178 项 API 目录元数据（`catalog`）、媒体字节传输（`media`） | 不依赖 `app`/`cli`/`messaging` |

## 目标工程约束与当前实现差异（`v0.2.3`）

RFC-0010 采纳后的目标架构与当前 `v0.2.3` 代码存在阶段性差异，具体拆解任务见 [TODO.md](TODO.md)：

- **纯 Rust 与 `unsafe` 边界**：目标形态为纯 Rust（无 `build.rs`、`cc` 与 C 适配文件），`Cargo.toml` 保持 `unsafe_code = "deny"`，仅在必要时于 `src/native/` 的极少数平台进程 FFI 边界按模块放行。*当前 `v0.2.3` 仍包含 4 个 macOS C 适配文件与 10 个 `unsafe` 放行模块（Phase 3–4 移除）。*
- **无隐藏自工作进程**：目标形态下 `src/main.rs` 仅作为普通 CLI 入口，不拦截 `--internal-*` 自工作进程标志。*当前 `v0.2.3` 仍包含 7 个 `--internal-macos-*` 自工作进程模式及独立探针 `tests/probes/macos_assembly.rs`（Phase 2–3 移除）。*
- **单栈 HTTP 传输**：目标形态统一使用 `reqwest`（本地回环、禁用代理/重定向/自动重试、随机 Bearer Token 鉴权），移除 `hyper`/`hyper-util`/`http-body-util`/`tokio` 及 `transport/owned_wire`。*当前 `v0.2.3` 仍双栈并存（Phase 4 统一）。*
- **轻量状态与锁顺序**：目标形态使用单一 `registry.json` + `instances/<id>/` + 常规 `tempfile` 原子替换（允许 `/tmp` 等系统符号链接路径）；状态事务仅保护短磁盘读写，**网络调用、进程等待与长文件 I/O 绝不持有 `state.lock`**。*当前 `v0.2.3` 仍使用 `storage/references.rs` 的 30 种 HMAC 前缀与 `storage/state/durable.rs`，且 `requests/ledger.rs` 存在持 `state.lock` 跨越网络写的违例（Phase 1 修复锁违例，Phase 2 简化状态层）。*
- **无正则源码门禁**：目标形态不再维护 `scripts/check-architecture.ps1` 与 `scripts/check-contracts.ps1`。*当前 `v0.2.3` 仍在 `scripts/check.ps1` 中调用（Phase 1 移除）。*

## 核心调用顺序与不变量

- **入口校验与选择**：`app` 先做参数语义校验，`skill`/`schema`/`api list`/`api describe` 不读配置或凭据；聊天与 API 调用由 `selection` 先拒绝多实例歧义或参数冲突，再读取目标实例凭据。
- **控制与业务分离**：预登录观察仅调用固定 WebUI 路由，不读取业务 API token、不提升 `ready` 或修改账号；消息用例不绕过 `status` 自动承认切号。
- **启动内核与 CLI 解耦**：启动内核返回运行结果，由 `app/runtime` 映射为 `AUTH_REQUIRED` 或就绪输出；`napcat/doctor` 仅依赖 `Probe` trait 保持只读诊断。
- **单源数据契约**：普通 JSON 和 NDJSON 输出由实际 `Serialize + JsonSchema` DTO 通过 `schemars` 派生，输入语法取自 Clap 类型；`SchemaDocument`（`discovery.rs`）与直接 API 动态 `params`/`result`（`api/json.rs`）允许 `Value`。

## 修改与测试位置

- 单元测试放所属模块的 `tests.rs` 或 `#[cfg(test)]`，集成与 CLI 测试放 `tests/`。
- 本地检查入口：Windows 运行 `./scripts/check.ps1`，Apple Silicon macOS 运行 `./scripts/check-macos.sh`（详见 [CONTRIBUTING.md](../CONTRIBUTING.md)）。
