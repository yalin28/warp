# Warp Lite M1 功能清单

状态：盘点基线

日期：2026-08-26

分支：`personal/main`

## 目的与边界

这份清单记录 Warp Lite 在 M1 阶段的功能入口、初步取舍和后台初始化线索。当前目标是保留稳定的本地终端能力，并为后续的入口隐藏、后台行为停止、状态清理和实现删除提供依据。

本阶段只做盘点和可审阅的初步分类，不因为某个功能暂时隐藏就删除实现。分类规则如下：

- 必须保留：个人版本的核心使用路径，默认不裁剪。
- 暂时隐藏：当前不需要的入口，先验证隐藏后不会破坏核心流程。
- 完全删除：确认不再需要、且完成迁移和验证后才执行；M1 暂不安排。
- 待定：需要结合离线、匿名和本地优先行为继续验证。

## 初步分类

### 必须保留

| 功能 | 说明 | 主要依据 |
| --- | --- | --- |
| 本地终端 | 创建终端、标签页、分屏、关闭/恢复会话、shell 交互 | `app/src/workspace/`、`app/src/pane_group/`、`app/src/terminal/` |
| 本地搜索 | 全局搜索、终端内搜索和文件搜索 | `app/src/workspace/view/global_search/`、`app/src/search/` |
| 外观与键盘 | 主题、字体、快捷键、输入和窗口相关设置 | `app/src/settings_view/`、`app/src/settings/` |
| 本地编辑能力 | 编辑器、代码查看和本地项目相关能力，具体云端边界待定 | `app/src/editor/`、`app/src/code/`、`app/src/projects.rs` |

### 暂时隐藏

以下项目与 Warp Lite 当前“减少团队、云端、商业化和反馈入口”的目标一致。隐藏前仍需完成 M1 后续的入口覆盖检查。

| 功能 | 需要覆盖的入口 | 主要依据 |
| --- | --- | --- |
| Warp Drive 与共享对象 | 左侧面板、设置页、命令面板、分享/导入/导出入口 | `app/src/drive/`、`app/src/workspace/view/left_panel.rs`、`app/src/settings_view/mod.rs` |
| 团队 | 用户菜单、团队设置页、团队切换和团队意图链接 | `app/src/workspace/view.rs`、`app/src/workspace/mod.rs`、`app/src/root_view.rs` |
| Cloud platform | Environments、API keys 以及 cloud agent 相关设置 | `app/src/settings_view/mod.rs`、`app/src/ai/cloud_environments/` |
| Billing 与升级 | Billing and usage、Upgrade、邀请/推荐入口 | `app/src/workspace/view.rs`、`app/src/settings_view/` |
| Feedback 与社区 | Feedback、Slack、Referral 等入口 | `app/src/resource_center/view.rs`、`app/src/workspace/view.rs` |

### 完全删除

M1 暂无项目进入此类。删除前必须先完成：入口隐藏、启动行为审计、匿名/断网验证、数据迁移和针对性测试。

### 待定

| 功能 | 当前原因 |
| --- | --- |
| Account、登录和登出 | 核心终端可以匿名运行，但云端功能、历史状态和数据目录仍依赖认证边界，需要在 M2 一并确认 |
| Onboarding | 同时存在普通 onboarding、Agent onboarding 和 account-first 流程，不能只按单个按钮判断是否可删除 |
| AI / Agents | 需要区分本地或 BYO 能力、托管 Agent、云端历史和相关设置 |
| MCP、Knowledge、Code indexing、Code Review | 可能有本地可用部分，也可能初始化云端或后台索引服务 |
| Documentation、What's new、Autoupdate | 文档可能保留为本地版本帮助入口，更新和 changelog 的网络行为需在 M2 审查 |
| Warpify、Shared blocks、Scripting | 需要确认个人使用场景以及是否依赖团队或云端对象 |

## 入口盘点

### 用户菜单与资源中心

- 用户菜单集中在 `app/src/workspace/view.rs` 的 `user_menu_items`：What's new、Settings、Keyboard shortcuts、Documentation、Feedback、Slack、Sign up、Billing/Upgrade、Invite a friend、Log out。
- Resource Center 的底部入口集中在 `app/src/resource_center/view.rs`：Docs、Join our Slack community、Feedback。
- 这些入口目前由统一的 `WorkspaceAction` 或资源中心 action 分发；后续隐藏时需要同时检查 action、快捷命令和 deeplink，而不只是删除渲染节点。

### 设置页

`app/src/settings_view/mod.rs` 统一声明侧边栏页面。目前的导航包括：Account、Agents、Billing and usage、Code、Cloud platform、Teams、Appearance、Features、Keyboard shortcuts、Warpify、Referrals、Shared blocks、Warp Drive、Privacy 和 About。

其中 Agents、Code 和 Cloud platform 是分组入口，隐藏时要同时处理分组标题、子页面、搜索结果和通过 `SettingsSection` 直接打开的路径。

### 快捷命令与命令面板

设置页和团队/云端功能通过 `app/src/workspace/mod.rs` 注册为 editable bindings，并使用 `CustomAction` 暴露给命令面板或 macOS 菜单。当前已确认的相关入口包括：

- Open Settings: Teams
- Open Settings: Billing and usage
- Open Settings: Referrals
- Open Settings: Environments
- Open Settings: MCP Servers
- Open Settings: Code
- Open Settings: AI
- View Shared Blocks
- Open Team Settings

隐藏入口时必须以 action/binding 名称为索引继续追踪，避免留下“菜单已隐藏、快捷命令仍可打开”的旁路。

## 启动阶段的后台初始化审计线索

以下模型当前在 `app/src/lib.rs::initialize_app` 中注册，尚未因为本清单中的初步分类而改变：

| 初始化内容 | 位置 | 影响 |
| --- | --- | --- |
| AuthState、ServerApiProvider、AuthManager | `app/src/lib.rs:1508-1574` | 认证状态和 Server API 客户端在启动阶段建立 |
| ServerExperiments、AIRequestUsageModel、UserWorkspaces | `app/src/lib.rs:1720-1735` | 实验、AI 用量和工作区/团队数据会进入启动链路 |
| CloudModel、SyncQueue | `app/src/lib.rs:2167-2197` | 云对象缓存、待同步对象和云端同步队列会初始化 |
| TeamUpdateManager、UpdateManager、CloudPreferencesSyncer | `app/src/lib.rs:2275-2300` | 团队更新、云对象更新和云端偏好同步会注册订阅或后台逻辑 |
| CloudViewModel、AIDocumentModel、AgentConversationsModel、Listener | `app/src/lib.rs:2332-2357` | Drive 对象、云端文档、Agent 会话和云对象事件监听会初始化 |

结论：M1 目前只完成“识别并记录”，没有把上述服务误判为可随 UI 一起删除。M1 的入口隐藏完成后，需要逐项回到这里确认：功能隐藏时是否仍初始化、是否订阅事件、是否触发网络请求，以及哪些依赖必须保留给匿名本地终端。

## 后续执行顺序

1. 以本清单为基线，补齐 AI、Drive、团队、账户、Billing、Feedback 和 onboarding 的所有入口。
2. 选择一组明确的“暂时隐藏”入口，统一处理菜单、设置页、快捷命令、命令面板和 deeplink。
3. 对被隐藏功能建立初始化/订阅检查，必要时再给启动模型增加条件。
4. 在 macOS 上验证匿名、断网、首次启动以及终端/标签页/分屏/搜索/会话恢复。
5. 只有在上述验证通过后，才考虑清理状态或删除实现。
