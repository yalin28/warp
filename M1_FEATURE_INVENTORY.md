# Warp Lite M1 功能清单

状态：入口盘点完成，第一批低风险入口已裁剪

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

### 分类入口审计结果

| 范围 | 已确认入口与旁路 | 当前取舍 | 后续检查 |
| --- | --- | --- | --- |
| AI / Agents | Settings 的 Agents umbrella（Warp Agent、Profiles、MCP、Knowledge、第三方 CLI agents）；`workspace:show_ai_settings_page`；终端 Agent/AI action；Cloud Agent capacity、conversation 和 onboarding modal | 待定，保留本地或 BYO 能力，暂不按“云端功能”整体隐藏 | 区分本地/BYO、第三方 CLI、托管 Agent、云端历史和用量请求；检查 `app/src/ai/` 的启动模型与订阅 |
| Drive / 共享对象 | `SettingsSection::WarpDrive`、`SharedBlocks`、Cloud platform umbrella；左侧面板；`OpenWarpDrive`、`ViewInWarpDrive`、分享/导入/导出 action；环境变量和 workflow 的 Drive 链接 | 暂时隐藏 | 继续追踪 action、deeplink、恢复会话和 `app/src/drive/` 的后台同步依赖 |
| 团队 / 账户 / Billing | `Workspace::user_menu_items`；Settings 的 Account、Teams、Billing and usage；`workspace:show_settings_account_page`、Teams、Billing bindings；`RootView` 的 Auth/Account-first 状态机 | Teams、Billing、Referral 暂时隐藏；Account、登录/登出待 M2 确认 | 不把隐藏账户入口误当成停止认证初始化；验证匿名终端、退出登录和后续登录状态迁移 |
| Feedback / 社区 | 用户菜单 Feedback、Slack、Invite a friend；Resource Center footer 的 Docs、Slack、Feedback；`workspace:send_feedback`、`workspace:link_to_slack`、`workspace:show_invite_modal` | Feedback、Slack、Referral 暂时隐藏；Documentation 是否保留待定 | 同时移除菜单、Resource Center 和命令面板旁路，保留本地日志查看能力 |
| Onboarding | `RootView` 的 pre-login Agent onboarding、account-first/post-auth onboarding；`Workspace::start_agent_onboarding_tutorial`；HOA one-time modal；`settings/onboarding.rs` 对 AI、Drive、Tab 和 Agent 设置的写入 | 待定，保留必要的本地首次启动流程 | 先确认匿名本地终端的首次启动路径，再决定关闭 Agent/HOA/account-first 哪些分支；不能只隐藏按钮 |

已确认的深链接边界还包括 `SettingsSection::from_slug`、`settings_widget_deeplink_target` 和 `RootView` 的认证状态转换。后续设置页裁剪必须保证：被隐藏页面不会出现在导航、搜索、命令面板或 deeplink 可达路径中；保留页面仍能从会话恢复和合法设置链接打开。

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

## 第一批入口裁剪实现

`WarpLite` 当前只在 `warp-oss` channel 默认启用，其他 channel 不受影响。第一批实现集中在可逆的入口层：

- 隐藏 Warp Drive 的左侧面板、设置页、相关快捷键和导出命令。
- 隐藏 Teams、Billing、Referrals、Shared Blocks、Cloud platform 的设置导航、直接打开 binding 和设置页 deeplink 的入口回退。
- 隐藏 Feedback、Slack、Invite a friend 的用户菜单、Resource Center footer 和命令面板 binding。
- 保留 Account、Appearance、Features、Keybindings、Privacy、About、Documentation，以及 Agents/Code 设置入口，避免把本地或 BYO 能力与云端功能一并裁剪。

这批改动只处理用户可达入口，没有停止 Drive、Auth、AI 或同步模型的启动初始化，也没有删除云对象恢复、分享/导入等底层 action。Drive、Team 的 URI 和 RootView action 也会在 Warp Lite 边界直接忽略，避免通过外部链接绕过 UI；其余云对象旁路属于下一步的后台行为审计范围。

### M1 启动与订阅审计结论

第一轮代码审计确认，被隐藏的入口仍共享以下全局依赖，M1 暂不贸然跳过注册：

| 依赖 | 当前行为 | M1 取舍 |
| --- | --- | --- |
| `AuthStateProvider`、`ServerApiProvider`、`AuthManager` | 启动时建立认证和 API 客户端；匿名终端及后续登录仍依赖它们 | 保留，M2 再拆分认证与请求策略 |
| `UserWorkspaces`、`TeamUpdateManager` | 团队元数据同时提供 AI policy、workspace context 和部分本地 UI 判断；登录后由 `TeamTesterStatus` 触发轮询 | 保留 singleton，先不停止轮询，避免影响 Agent/BYO 和恢复路径 |
| `CloudModel`、`UpdateManager`、`SyncQueue` | 云对象缓存、未同步 action、notebook/workflow、设置同步和退出保护共享这些 handle | 保留注册；Drive UI 隐藏不等于可以删除本地缓存和同步状态 |
| `CloudViewModel`、`AIDocumentModel`、`AgentConversationsModel` | 订阅 `UpdateManager`，分别服务云对象视图、notebook 和 Agent 会话更新 | 保留，需在 AI/云端会话边界明确后再按能力拆分 |
| `Listener`、`CloudPreferencesSyncer` | 分别监听云对象 websocket 和云端偏好同步；Listener 只有在团队或非 welcome 对象出现后才启动 websocket | M1 记录为网络旁路，M2 统一进入 LocalOnly/网络策略改造 |

结论是：本批入口裁剪已验证“隐藏 UI 不会自动停止后台行为”，但还没有把它误报为离线完成。M1 剩余工作是补齐可观察的启动/订阅验证；停止网络和服务初始化属于 M2 的服务边界。

## 后续执行顺序

1. 以本清单为基线，补齐 AI、Drive、团队、账户、Billing、Feedback 和 onboarding 的所有入口。（已完成）
2. 选择一组明确的“暂时隐藏”入口，统一处理菜单、设置页、快捷命令、命令面板和 deeplink。（第一批已完成）
3. 对被隐藏功能建立初始化/订阅检查，必要时再给启动模型增加条件。
4. 在 macOS 上验证匿名、断网、首次启动以及终端/标签页/分屏/搜索/会话恢复。
5. 只有在上述验证通过后，才考虑清理状态或删除实现。
