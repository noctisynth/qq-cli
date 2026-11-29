# 待办事项

只记录当前尚未完成的工作、剩余验收差距与阻塞项（基线：`v0.2.3`）。已完成的历史整改、v0.1.0–v0.2.3 发布及已验收正常功能见对应规范与证据文档。

## NapCat 能力扩展与剩余契约差距

参考规范：[specs/api-coverage.md](specs/api-coverage.md)、[specs/cli.md](specs/cli.md)；提案：[rfcs/0009-api-coverage-and-direct-call.md](rfcs/0009-api-coverage-and-direct-call.md)。

- [ ] **非语音消息段与剩余事件/通知类型**：按固定上游 Schema 补齐视频、普通/收藏表情、结构化 JSON/卡片/markdown 等消息段，以及表情回应、戳一戳、输入状态、文件传输、群管理变动、好友/加群请求等通知事件，不再仅保留 `supported: false` 占位。
- [ ] **剩余载荷 Schema 与混合格式核对**：补齐直接 API 目录中尚未生成派生 `parameterSchema` 的混合消息/合并转发/复合操作载荷；持续跟踪上游空处理器（`get_guild_list`、`get_guild_service_profile`）与占位接口（`check_url_safely` 固定返回 `level: 1`、`get_online_clients`/`_get_model_show` 兼容占位）。
- [ ] **v0.2.x 新能力真机验收**：在获准范围内实测直接 `api call`/`api stream`、扩展领域命令（账号/联系人/群管理/文件/闪传/在线传输/相册/空间/收藏表情）、`contact friend-requests`、语音下载/转写/发送及 `event watch --continuous` 长期监听（目前均仅有离线合成验证）。
- [ ] **直接 API 故障矩阵**：补齐直接 API 专项跨进程竞争、强制中断与真实生命周期断连恢复测试。

## 通用与 Windows 可靠性验收差距

参考规范：[specs/cli.md](specs/cli.md)、[specs/runtime.md](specs/runtime.md)；已有实测：[evidence/windows-live.md](evidence/windows-live.md)。

- [ ] **故障与崩溃恢复矩阵**：补齐安装/解包/卸载竞争、QQ 发现布局与升级失效、创建/准备/调度/保留/停止/注销/更新/回滚的并发与崩溃路径、凭据全路径与间歇异常排查、PID/端口重用与连接竞态、历史/导出检查点损坏与覆盖保护、发送应答丢失/切号/崩溃恢复、媒体路径与配额故障、真实断网重连及长期稳定性测试。
- [ ] **长时间共用与焦点验证**：在更多 QQ/Windows 版本下验证长期 GUI/API 共用、不抢焦点及 QQ 更新后数据保全。
- [ ] **Agent 宿主闭环验收**：在 Codex 与 OpenCode 中分别端到端验证发现、选择/歧义处理、读取、发送、未知结果处置及 CLI 驱动的 Skill 闭环（见 [rfcs/0002-cli-api-client.md](rfcs/0002-cli-api-client.md)）。
- [ ] **已知上游限制跟踪**：合并转发展开可能遗漏窗口可见节点；群成员 `role` 受上游 `GetGroupMemberList` 缓存延迟影响（见 [evidence/upstream-napcat.md](evidence/upstream-napcat.md#已知上游行为与限制)）。

## Apple Silicon macOS 剩余实现与验收

参考规范：[specs/macos-runtime.md](specs/macos-runtime.md)；已有实测：[evidence/macos-live.md](evidence/macos-live.md)。

- [ ] **父端 I/O 预算与失败现场恢复**：补齐父端阻塞文件系统调用的墙钟预算隔离，以及部署/加固/签名失败现场的受控写权限恢复与清理流程（现行策略仅保留失败现场且只读恢复）。
- [ ] **剩余隔离与故障矩阵**：补齐其它祖先目录权限、全读取路径 ACL/路径变化、多实例并发、丢锁/跨进程中断，以及原进程/输入/账号变化不误签和系统/软件变更的完整兼容负例矩阵。
- [ ] **剩余真实 QQ 场景**：在获准范围内实测真实 macOS `napcat remove`、双账号并行与切号、真实断网重连、群提及/群写入、其余通知，以及 v0.2.x 新增的 4 文件适配器（含 `friend_requests.cjs`）和扩展领域命令真机加载。
- [ ] **跨版本与体验矩阵**：验证长期 GUI 共用、Dock 图标与后台焦点表现，并在其它 macOS / QQ 版本组合上确定最低支持系统版本（当前实测仅限 macOS 27.0 + QQ 7.0.2-53644 + NapCat v4.18.38/v4.18.41）。

## 发布、分发与上游审计

参考规范：[specs/release.md](specs/release.md)；已有证据：[evidence/release-ci.md](evidence/release-ci.md)、[evidence/upstream-napcat.md](evidence/upstream-napcat.md)。

- [ ] **线上双平台安装/升级复核与签名策略**：在已发布的最新 Release 上实测 `install-macos.sh` 线上安装/升级（含旧 9 文件与新 14 文件 Skill 布局）及干净 Windows 升级保留状态；评估正式分发的代码签名/公证策略与 Windows Defender 误报审计。
- [ ] **上游来源与许可审计**：补齐 NapCat 自定义许可与第三方/原生依赖通知的发布审计，以及 Windows 预编译加载器（`napimain.exe`/`napiloader.dll`）的源码生成链与维护依据。此项属于发布审计，不作为运行时阻断。

## 环境遗留

- [ ] **早期测试遗留的两个 Keychain 合成条目**：早期 macOS 集成测试在随机临时状态目录创建了两个仅含合成签名密钥的 Keychain 条目，因跨测试程序清理失败且原临时目录已删，精确 `service` 哈希未知。
  - 已查：条目不含真实账号、聊天或凭据；测试本身已改为预置合成材料，不再产生新残留。
  - 下一步：在获准只读查询本机 Keychain 元数据后定位精确 `service` 再单独删除，不要批量清理既有 Keychain 条目。
