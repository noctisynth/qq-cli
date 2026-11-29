# Apple Silicon macOS 实测与机制证据

汇总 Apple Silicon macOS（`aarch64-apple-darwin`）的上游机制核对、关键排障发现与 `v0.1.x–v0.2.3`（RFC-0010 减负重构前）的正式 CLI 真机验收结果。适用条件之外的验证与重构后重验由 [TODO.md](../TODO.md) 跟踪。

## 实测基线与固定资产

- **实测组合**：原生 Apple Silicon arm64、实测系统 `macOS 27.0`（单机实测不推导最低系统版本；部分上游 `.node` 的 Mach-O `minos` 为 15.0）。
- **固定官方 QQ**：腾讯官网 DMG `7.0.2-53644`（原生 arm64），SHA-256 `d270b78f0b210532637076532a883dc8659851b6daa92451983985ab9f3216f0`（43 个 bundle，75 个原生 Mach-O 目标，全树约 1.38 GB）。
- **固定 NapCat Framework**：`v4.18.41`（提交 `859eb530`，ZIP SHA-256 `3c526f5789ff6cc56d78381eb10536c8273fe394d227187b27dea94b59965822`）与 `v4.18.38`（见 [upstream-napcat.md](upstream-napcat.md)）。两版的三个 `darwin.arm64.node` 成员逐字节相同：
  - `napi2native.darwin.arm64.node`：`5a48995703afbb2889c73ee4624b1df41dc5fbc563e77d9224aa5f2aec048953`
  - `MoeHoo.darwin.arm64.node`：`72e9c8ca9ba48f5e3e8ffd5182d57e3f567dcd71331b04fd3aacdf1c4b36e7bf`
  - `ffmpegAddon.darwin.arm64.node`：`c578932c04b40e36b32601a86d3833dbd9892df13bd13dbe9355623da0144cbf`

## 决定架构的关键实证

- **为何采用专用副本 + 薄适配 + `nativeLoader.cjs`**：
  - 官网封装应用不接受 `NODE_OPTIONS` 预加载；原版 `napcat.cjs` 假设会话类存在 `create`，在该版 Mac QQ 中不存在；改由原创外部薄适配拦截 `wrapper.node` 将原 QQ 自己的 `session`/`loginService` 转交原版 `nativeLoader.cjs`，且 680 个 Framework 文件零修改。
  - 原版 [NapCat-Mac-Installer](https://github.com/NapNeko/NapCat-Mac-Installer/blob/accafd630b55656035a24486f56b3c08cb0505d1/NapCatInstaller/Utils.swift) 的 Shell 路径不创建官方聊天窗口，且按进程名终止 QQ/QQEXDOC，不满足共享 GUI 与精确所有权要求。
  - 原生 hook 在无 `allow-unsigned-executable-memory` 时触发 `CODESIGNING Invalid Page`，主进程加上三项动态代码权益后正常；原 QQ 安装与系统 Gatekeeper/SIP 全程未改。
- **为何磁盘释放用原始字符设备 FD 而非 `DiskArbitration`**：
  - 核对 Apple 公开源码 `DiskArbitration-535.0.10`（[`DADisk.c`](https://github.com/apple-oss-distributions/DiskArbitration/blob/a542bda934211dc3c301bfdcc7f21349c4164a85/DiskArbitration/DADisk.c) / `DAServer.c`）：`DADiskCreateFromIOMedia` 仅提取 BSD 名称字符串再由服务端按名查找，无法原子绑定原 IOMedia 代次。
  - `IOStorageFamily-337.100.1`（[`IOMediaBSDClient.cpp`](https://github.com/apple-oss-distributions/IOStorageFamily/blob/7edb88fbae296fb7c8ce2f64e115e116e566d51c/IOMediaBSDClient.cpp)）在仍有 open FD 时将 minor 标为 obsolete 延迟回收，且 `DKIOCEJECT` 要求独占打开、失败后进入 open-flux 不可复用。因此采用“持原挂载根时绑定整盘/卷 raw FD → 释放读句柄 → 普通 unmount → 单次 `DKIOCEJECT`”的路线。
- **正式装配与运行中定位的平台细节**：
  - **ASAR 虚拟目录**：Electron 普通 `fs` 将 `application.asar` 视作目录导致物理路径校验失败；`entry.cjs` 改为用 `original-fs` 审计物理文件，正常 `require` 加载归档成员。
  - **HFS 复制新增 `com.apple.provenance`**：从只读 DMG 复制到 APFS 时系统会给源中缺失该属性的 3437 个节点附加 `com.apple.provenance`；复制比对放行源缺失时的新增有界 provenance，同时严格保全已有属性。
  - **`.appex` 封印**：签名 `share.appex` 会更新其 `CodeResources`，因此将 `.appex` 显式纳入 43 个 bundle 角色清单。
  - **沙箱出站附件祖先可读性**：首次图片发送因 QQ 沙箱拒绝读取共享 `attachments/` 而落入 `unknown`（保留原记录不重发）；随后在跨版本切换后发现 QQ 会按发送时原路径重读旧附件，因此 `start/sandbox/history` 从 `g2`+`p2` 派生同实例已停止祖先的只读影本前缀并绑定到沙箱策略。

## 正式 CLI 真机验收结果（2026-10-26 至 2026-10-27）

以下验收基于 3 文件适配组（v0.1.1 主线）；v0.2.1 新增的 4 文件适配组（含 `friend_requests.cjs`）及 v0.2.x 扩展领域命令尚需单独真机验收。

| 范围 | 实测结论 |
| --- | --- |
| 准备、签名与启动 | 固定 DMG 获取/挂载/释放/清理、`n2`/`l2`/`r2`/`d2` 隔离复制/加固/入口部署/受监管签名、`s1`/`j2` 沙箱启动、待登录 `waiting_qrcode` 观察、人工登录后账号确认与 `k2` 正例生成均通过。 |
| 发现与消息读取 | 联系人、群与成员、最近会话列表/详情、私聊与群有界历史及续页、搜索、NDJSON 导出与 `--resume` 续写、48 节点合并转发展开、已有 JPEG 下载校验通过。 |
| 发送、附件与事件 | 授权文本、引用回复、PNG 与 TXT 发送、回查及下载逐字节一致；WS `ready`、检查点、一次恢复 `gap`、4 条真实 `group_recall` 通知、原生 `Ctrl+C`（退出码 130）与旧运行 `STALE_REFERENCE` 均通过。 |
| 数据继承与版本切换 | `v4.18.41 → v4.18.38 → rollback v4.18.41` 三代运行保持同一实例、原 `profile-home`（保留账号便于重新登录）与原账号；旧 `accepted`/`unknown` 请求记录及历史 PNG/TXT 跨三代均可读取下载且字节一致；两版分别生成独立 `k2` 证据。 |
| 跨构建 Keychain 授权 | 不同 ad-hoc 构建间先复现 `CREDENTIAL_UNAVAILABLE`，通过 `napcat start --authorize-keychain --timeout 1800` 在系统弹窗选“始终允许”后，新旧构建无交互读取原条目、状态与账号均正常，无需 Developer ID 证书或重建密钥。 |
| 本地分发与离线门禁 | 本地 `package-macos.sh` → `install-macos.sh` 旧版安装、升级、受管命令链接访问原 Keychain、卸载仅移除命令链接（保留版本槽与 QQ 数据）通过；独立装配宿主与离线门禁通过。 |

## 何时需要重验

- RFC-0010 Phase 2–4 落地后（副本准备、重签名、移除 `sandbox-exec`、凭据存储、单栈传输与轻量进程管理变更），需重新完成双平台真机验收。
- 升级支持的新 QQ / NapCat Framework 版本，或修改 `src/napcat/runtime/macos/adapter/`（4 文件薄适配组）。
- 在其它 macOS 主版本上确认兼容范围，并补齐 [TODO.md](../TODO.md) 中剩余的真实 `remove`、双账号并行、断网重连及 v0.2.x 新命令真机验收。
