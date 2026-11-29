# 上游 NapCat Framework 核对与行为依据

汇总对上游 [NapCatQQ](https://github.com/NapNeko/NapCatQQ) 固定发布产物的静态审计、许可核对、原生加载器来源追溯及直接影响 CLI 设计的内部行为观察。变更上游版本或新增目录版本时，需要对照本页重新核对摘要、许可与行为假设。

## 固定审核产物基线

| 版本 | 固定提交 | `NapCat.Framework.zip` SHA-256 | 大小 / 文件数 | `napcat.mjs` SHA-256 |
| --- | --- | --- | --- | --- |
| `v4.18.38` | [`bbd0d2ac`](https://github.com/NapNeko/NapCatQQ/tree/bbd0d2aca3d470c20b33b1d4f95123335633bf26) | `45ef7f46aa78588c636044b6226b4b1847e31287ab6ec36b2d48adaa9785097b` | 36,728,573 B / 680 普通文件（含目录 806 项，展开 118,912,323 B） | `f79260cb7e6c4b579a4346ffd39a91a33ea73f9b7cd44d9ce204ab471096601a` |
| `v4.18.41` | [`859eb530`](https://github.com/NapNeko/NapCatQQ/tree/859eb530c5801577633c2c3ae871d23586edf281) | `3c526f5789ff6cc56d78381eb10536c8273fe394d227187b27dea94b59965822` | 680 普通文件 | 与 v4.18.38 不同 |

- 两版的 `nativeLoader.cjs`、`napcat.cjs` 及三个 `darwin.arm64.node` 原生模块（`napi2native`、`MoeHoo`、`ffmpegAddon`）逐字节一致；完整目录哈希定义见 `src/napcat/install/catalog/`。
- 包内 `package.json` 的 `version` 为 `0.0.1`，不能当作发布版本；GitHub Release 标记为非 immutable，必须同时校验提交与 SHA-256。

## 许可与工程策略

对应源码 `src/napcat/install/catalog.rs` 中的 `FACT-002` 注记，核对自固定提交 `bbd0d2ac` 的 [LICENSE](https://github.com/NapNeko/NapCatQQ/blob/bbd0d2aca3d470c20b33b1d4f95123335633bf26/LICENSE) 与 [README](https://github.com/NapNeko/NapCatQQ/blob/bbd0d2aca3d470c20b33b1d4f95123335633bf26/README.md#license)（检索日期 2026-10-19）：

- 上游根许可为自定义 **Limited Redistribution License for NapCat**（非 MIT/Apache）：第 1 节限制未经主作者明确许可的使用/复制/修改/分发；第 2 节规定附完整许可与署名的再分发条件并禁止公开修改代码；第 3 节禁止商业用途；README 亦要求未经授权不得“基于 NapCat 代码开发”衍生项目。Framework ZIP 根目录不含 LICENSE/README，第三方依赖通知审计尚未完成。
- **本项目定位**：`qq-cli` 是独立原创 Rust CLI（`MIT OR Apache-2.0`），仅通过外部本地 HTTP/WS 协议交互、不 fork 或捆绑分发 NapCat 产物。
- **已确认工程决策**：上游许可适用边界记为**发布审计事项**（见 [TODO.md](../TODO.md)），不在运行时作为 `canStart`、安装或启动的硬阻断，也不新增 `--accept-license` 类参数；`catalog.rs` 中的 `authorization_evidence` 仅作信息注记。若未来涉及捆绑、镜像托管、修改或商业分发，须先完成法律与许可确认。

## Windows 原生加载器来源与账号风险

- **预编译二进制追溯**（核对至 2026-10-16 主线）：Framework ZIP 内 `napimain.exe`（SHA-256 `116a7da5a0887244a4946472062a0cb0b866e353924808b659ff7d109b5ffe69`）与 `napiloader.dll`（SHA-256 `f7dba30fc165ac013e4b9114df851d4c7dbb7853d05175df5050c7886e9d5311`）均为 x64 PE、无嵌入式 Authenticode 证书。两者自 2025-11-09 提交 [`080e4d19`](https://github.com/NapNeko/NapCatQQ/commit/080e4d198fb331fc05e0c5ad79ccd7bf42e451e6) 作为预编译文件引入后 Git blob 未变，由 Vite 与 release workflow 原样复制打包，仓库及相邻项目（`NapCat-Windows-Boot`、`NapCat-Native`）中未找到可重建它们的对应源码。
- **维护者定位**：官方 Framework 文档现行页面只写 LiteLoader，但仓库 Member 在 [NapCatQQ#1375](https://github.com/NapNeko/NapCatQQ/issues/1375) 与 [NapCatQQ#1398](https://github.com/NapNeko/NapCatQQ/issues/1398) 明确回复放弃旧 Once/OneKey、推荐使用 `Framework.zip` 的 `napiLoader` 实现有头加载；BAT/CJS 在 2026-10 仍有路径修复。
- **Bypass 与账号风险**：Framework 与 Shell 在初始化时均会在 `NAPCAT_DISABLE_BYPASS` 未设时调用 `enableAllBypasses`（`napi2native` 组件，见提交 [`5c72f771`](https://github.com/NapNeko/NapCatQQ/commit/5c72f771c37273c5c3e91a655b777ae991818a7f)）。不依赖 LiteLoader 只消除旧加载器依赖，不消除非官方进程内 Hook 与 QQ 服务端风控/下线/封号风险（上游安全页 [napneko.github.io/other/security](https://napneko.github.io/other/security) 亦明确提示）；本地 API 鉴权和只读操作不保证免封。

## 已知上游行为与限制

以下静态源码与实测观察直接决定了 [specs/cli.md](../specs/cli.md)、[specs/api-coverage.md](../specs/api-coverage.md) 与 [specs/runtime.md](../specs/runtime.md) 中的防御规则：

- **初始化与配置路径**：Framework 先执行 `InitWebUi`（读 `NAPCAT_WORKDIR/config/webui.json`，端口冲突时自动递增，监听回调与 `NAPCAT_WEBUI_SECRET_KEY` 分支会向日志打印 token），再等待登录，登录后创建 OneBot 适配器（读 `onebot11_<uin>.json`，缺省回退 `onebot11.json`）。`NAPCAT_WORKDIR` 决定 `config`/`logs`/`cache`/`plugins`（未设置时 macOS 回退 `~/Library/Application Support/QQ/NapCat`），但不控制 QQ 自身用户数据目录；`NAPCAT_WEBUI_JWT_SECRET_KEY` 不会被日志直接打印。
- **`upload_*` 会直接发消息**：`GoCQHTTPUploadPrivateFile`/`GoCQHTTPUploadGroupFile` 内部直接构造文件消息并调用 `sendMsgWithOb11UniqueId`，`createValidSendPicElement`/`FileElement` 内部亦调用 `FileApi.uploadFile` 且会将源路径加入发送后清理列表。因此 CLI 必须先建自有不可变影本再通过单次 `send_*` 发送，禁止先调 `upload_*` 再调 `send_*`。
- **媒体路径与句柄碰撞**：`NapCatPathWrapper.cachePath` 与 QQ 内核下载路径不是同一根目录；`FileUUIDManager` 对图片以输入文件名注册 `TimeBasedCache`，同名并发可能覆盖；`GetImage`/`GetFileBase`/`GetRecord` 仅在 `enableLocalFile2Url=true` 时返回 base64。图片直链固定生成于 `https://gchat.qpic.cn`、`https://multimedia.nt.qq.com.cn` 与 `https://gxh.vip.qq.com`（表情）。因此 `media download` 图片从新鲜 `get_msg` 恢复受检 HTTPS，文件与语音走受限 base64 路径。
- **空私聊历史抛错**：固定产物中 `GetFriendMsgHistory` 在 `msgList` 为空时直接抛错，CLI 保留 `BACKEND_REJECTED`，不猜测为空列表。
- **合并转发展开可能缺项**：真实样本对比（Windows `v4.18.38`）中，QQ 窗口显示 4 条消息的合并转发，经 `get_msg` 与 `get_forward_msg` 均仅返回 1 条（与上游 [NapCatQQ#1174](https://github.com/NapNeko/NapCatQQ/issues/1174) 症状相似；源代码中 `multiForwardMsgElement` 仅在列表为空时触发协议兜底）。另一 5 节点样本及 macOS 48 节点样本则完整返回。因此 `expanded: true` 只表示后端返回的节点，不伪造完整性。
- **群成员 `role` 缓存延迟**：`v4.18.38` 的 `GetGroupMemberList` 在 `no_cache=true` 时触发后台刷新但优先返回已有 `memberCache` Map，可能导致刚变更管理员后短时间内仍返回旧角色，后续读取可恢复一致。CLI 保持按快照输出并在帮助与 Skill 中注明。
- **`input_status` 携带 `group_id = 0`**：`OB11InputStatusEvent` 以 `notice_type=notify`、`group_id=0` 表示无群上下文。CLI 仅对 `notify` 放行零值哨兵为无会话事件，已知群通知仍严格拒绝零值。
- **普通好友申请与上游占位接口**：
  - `FriendApi.getBuddyReq` 使用 `getBuddyReq`/`onBuddyReqChange`，`SetFriendAddRequest` 按 `reqTime` 定位申请（`BuddyReqType` 入站为 `1`），读取可能触发上游监听器清除未读计数。
  - `set_doubt_friends_add_request` 处理器未分支处理 `approve=false`；`check_url_safely` 固定返回 `level: 1`；`get_guild_list`/`get_guild_service_profile` 在固定版本中为空处理器；`clean_cache` 非递归逐项 unlink 且忽略部分失败返回 `null`。
- **平台能力差异**：WebUI 终端在 Darwin 明确拒绝；OCR action 为 Windows 专属。两者均不在 `qq-cli` 必需接口范围内。
