# RFC-0004：CLI 语义、职责与调用成本

状态：已采纳（Accepted；扩展命令族见 [0009-api-coverage-and-direct-call.md](0009-api-coverage-and-direct-call.md)）。现行规范见 [specs/cli.md](../specs/cli.md)。

## 设计原则

按领域对象和任务职责组织命令，不追求命令总数最少，不为了减少命令而混合查询范围或塞入模式参数。通过默认值、引用推导、紧凑输出与按需帮助降低 Agent 调用成本，同时保留真实作用域、`unknown`、`gap` 与安全重试信息。

## 核心命令职责边界

| 命令族 | 职责取舍 |
| --- | --- |
| `contact list/get` | 好友发现与用户资料，不受最近聊天限制（扩展关系与审批见 [specs/api-coverage.md](../specs/api-coverage.md)） |
| `group list/get/members` | 所属群、群资料与成员（显式群管理任务另由 RFC-0009 纳入独立子命令） |
| `conversation list/get` | 最近会话与元数据；`--query` 始终限定最近会话，不扩大为全量好友/群搜索，不标记已读 |
| `message history/search` | JSON 分页读取与范围检索，不通过 `--output` 兼作文件导出 |
| `message export` | 独立文件导出、续写与覆盖保护；stdout 只输出摘要 |
| `message send/reply` | 新消息与引用回复分开，共享文本/图片/文件/语音载荷校验与防重；`reply` 从 `message-ref` 推导目标 |
| `status/doctor` | 日常状态与按需诊断分离，不强制每次成对调用 |

- 同名返回候选不自动发送；已知目标或引用时可直接操作。
- 满足本次 `--limit` 的分页即视为成功（退出码 0），仅本页未凑齐遇阻时返回部分结果（退出码 7）。
