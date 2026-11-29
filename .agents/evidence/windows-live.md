# Windows 实测验证记录

汇总 Windows x64 真实 QQ 会话在 `v0.1.x–v0.2.3`（RFC-0010 减负重构前）的功能实测范围、关键异常观察及重验条件。完整历史实验细节保留在 Git 历史中。

## 实测基线与条件

- **固定组合**：Windows x64、官方 QQ `9.9.36-53644`、原版 NapCat Framework `v4.18.38` 与 `v4.18.37`（见 [upstream-napcat.md](upstream-napcat.md)）。
- **测试边界**：所有操作均在当次对话授权的专用实验实例与实验账号/群范围内执行，保留用户既有官方 QQ 进程不干扰，私人数据与原始响应仅留在忽略目录。

## 已实测通过的正常路径

| 范围 | 实测结论 |
| --- | --- |
| 安装与卸载 | 固定包在线下载、本地 `--from` 导入、缓存复用、在用引用保护（`INSTALLATION_IN_USE`）、卸载与重装通过。 |
| 首次启动与生命周期 | 首次启动（含 `application.asar` 入口与私有 run `CWD`）、预登录观察、账号确认、本地 `k1` 实证采集、同实例 `stop` / 停止后 `start` / `restart`、`remove` 注销与重复查证通过；无关 QQ 进程 PID 与创建时间保持不变。 |
| 路径别名与跨开机收尾（v0.2.3） | 2026-11-04 在真实旧状态上验收：`v4.18.37`/`v4.18.38` 经卷序列号+文件 ID 路径别名复核恢复 `doctor artifact ok`；6 条跨开机失联实例经 `stop → remove` 安全收尾并卸载无引用 `v4.18.37`；2 条不安全记录（缺原进程身份的 `unknown` 与同次开机失联）按规保留，10 个无关 QQ 进程未受影响。 |
| 版本切换与回滚 | `v4.18.38 → v4.18.37`（经 `--verify-compatibility` 导入试验）与签名 `rollback → v4.18.38` 通过，保持原实例与原账号。 |
| 双账号并行 | 两个不同实验账号同时在线，共用同一 `v4.18.38` 安装、各自独立 run/端口/凭据/Job；无 `--instance` 时正确返回 `INSTANCE_AMBIGUOUS`。 |
| 发现与消息读取 | `contact`/`group`/`conversation` 列表/详情/成员分页、私聊与群有界历史（含包含锚点 `backend_end` 判定）、搜索、NDJSON 导出与 `--resume` 续写、单条查询通过。 |
| 发送与附件 | 授权文本、私聊/群回复、群内自我提及、PNG/JPEG/GIF 图片与中文名二进制文件发送、下载字节与 SHA-256 一致、`media prune` 清理 24 小时前自有影本通过。 |
| 事件与恢复 | 正向 WS 实时消息、自发消息、私聊/群撤回、群管理员变更通知、原生 `Ctrl+C`（退出码 130）与 `w1` 检查点停机后补读/去重、跨实例拒绝（`EVENT_CHECKPOINT_STALE`）通过。 |

## 实测中暴露并处理的问题

- **群文件斜杠前缀 `file_id`**：实测群文件返回 `/xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx` 形态，已支持精确签名透传给 `get_file`，回归通过。
- **安装目录残留日志**：早期将子进程 CWD 留在安装目录导致 QQ 写入 `.log` 破坏安装完整性；已强制子进程 CWD 为当前 run 私有目录并纳入输入摘要校验。
- **事件零群哨兵与成员角色延迟**：实测中捕获 `input_status`（`group_id=0`）导致解析失败及 `group members` 返回旧角色；分别完成定向修复与文档边界说明（见 [upstream-napcat.md](upstream-napcat.md#已知上游行为与限制)）。
- **合并转发缺项**：真实 4 条私聊合并转发后端仅返回 1 条，另一 5 条样本完整返回；按上游限制保留现状并在帮助与 Skill 中明确说明。
- **安全软件观察**：某次本地调试期间，一个旧 `release` 构建曾被 Windows Defender 标记为 `Trojan:Win32/Bearfoos.B!ml` 隔离（原因未定，后续修复构建运行正常）；纳入发布分发审计关注项。

## 何时需要重验

- RFC-0010 Phase 1–4 落地后（放开版本与兼容门禁、简化状态层、单栈 `reqwest` 与轻量进程管理），需重新完成真机生命周期与消息回归。
- 升级或新增 Windows NapCat Framework / QQ 版本，或修改 `src/messaging/`、`src/app/` 协议适配。
- 推进 [TODO.md](../TODO.md) 中尚未真机验收的 v0.2.x 新能力（直接 `api call`/`stream`、扩展领域任务、普通好友申请适配器、语音与持续监听）及 Agent 宿主闭环验收。
