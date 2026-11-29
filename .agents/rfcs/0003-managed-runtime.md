# RFC-0003：自动管理 NapCat 安装与实例

状态：已采纳（Accepted；生命周期存储、版本策略与兼容门禁已由 [0010-pragmatic-simplification.md](0010-pragmatic-simplification.md) 修订）。现行规范见 [specs/runtime.md](../specs/runtime.md) 与 [specs/macos-runtime.md](../specs/macos-runtime.md)，剩余任务见 [TODO.md](../TODO.md)。

## 目标与资源边界

Agent 应在授权范围内完成环境运维，不要求用户手工维护 profile、理解托管模式或预填账号。三类身份保持独立：

- **安装**：经来源/版本/摘要核对的固定磁盘产物（`installationId`）。
- **实例**：使用某份安装的运行资源（`instanceId` 为稳定选择句柄，跨重启保留；具体运行代次由内部 `runId` 区分）。
- **QQ 账号**：仅来自运行时受检 API 观察。

同一安装可被多实例共享；重启后运行代次与实际账号须重新核对。

## 关键取舍

- `install`/`installations`/`uninstall` 管安装；`start`/`instances`/`stop`/`restart`/`remove` 管实例；`update`/`rollback` 显式维护版本。
- `install` 显式下载或导入 NapCat；`start`/`update` 不隐式联网新增 NapCat 安装（macOS 首次准备可自动获取固定官方 QQ DMG，见 [specs/macos-runtime.md](../specs/macos-runtime.md)）。
- 单候选自动选择，多候选必须要求 `--instance`；禁止按焦点、最近活跃或“唯一就绪”偷选。
- `start` 默认复用，`--new` 须带稳定 `--request-id` 防重；未知创建结果先查询记录，不重开。
- 登录由用户在官方 QQ 完成，切号不得沿用旧消息引用、游标或请求键。
- `stop` 精确结束所选实例及共用窗口；`remove` 凭停止证明注销并保留聊天/防重记录；`uninstall` 受实例引用保护且不提供 `--force`。
- CLI 退出不关闭 QQ，不接管无关会话，不按全局进程名终止 QQ；多版本不原地覆盖共享安装。
