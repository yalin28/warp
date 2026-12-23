# Warp Lite 自用版剩余开发计划

**基线**　2026-12-12 · `cursor/warp-lite-0582` · `31aa01f82` · macOS Apple Silicon · `warp-oss`

目标是打开应用就能在本地工作。窗口布局参考 Rex 的 Mac 客户端，输入、补全、命令块和历史沿用 Warp。断网、没有账户、只有本机 Shell 时，这些功能都要完整可用。

**当前进度（2026-12-23）**　P0 已有可复测的本地样本，P1 已接通纯 Shell 输入路径。已归档 P0.3 五张基准图，P1.1 已限制外部候选命令。P2.1–P2.3 已完成主要实现，P2.4 已完成两种尺寸的截图和自动回归。P3.1–P3.3 已清理本地入口和设置搜索。P3.4 已验证启动与重启时的外观偏好。P3.5 已补齐主要本地界面的双语文案并验证设置搜索。P4.1 已核对本地数据读写关系，P4.2 已兼容旧窗口布局。P4.3 已实现数据库迁移、备份和回退保护。P4.4 已通过四组双启动和备份回退验证。P5.1 已移除 GUI 更新与邀请入口，Lite 不再初始化遥测和实验。P5.2 已移除 Lite 的 Agent 会话和 MCP 后台服务。P5.3 已移除 Lite 的 Drive 同步与共享会话服务。P5.4 已停用 Lite 的认证、团队服务和生产服务配置。P6 已清理首批编辑器残留、macOS 分类器特性和技能资源。P6.2 已拆出多 Agent 请求、AWS 凭据、云端追踪和 MCP 运行库，并将旧消息读取与 MCP SDK、托管密钥管理器及部分凭据刷新逻辑分离。Lite 已移除 Agent 事件订阅和消息队列，并拆出 Firebase 登录和账户持久化，当前依赖为 823 个包。服务端客户端已解除对云对象和 AI 实现的依赖。云对象模型仅引用共享 AI 类型，云对象更新器不再读写 AI 历史。P2.4 的参考图复核和人工验收项保留在下方。P7.3 已完成正式包、DMG 和安装副本启动，P7.4 已更新 README。

### 第二十九轮 · 本机切换与正式包

- **切换**　退出旧应用后，用导入脚本把真实 WarpOss 数据复制到 Warp Lite。13 条历史、配置和偏好一致，旧文件保持不动。随后用调试包完成输入、历史、补全、拼音和设置验收。
- **正式包**　`./script/macos/bundle --channel oss --artifact app --arch aarch64 --selfsign` 生成 `Warp Lite.app` 和 DMG。本机临时签名校验通过，标识、名称和 `warplite` 协议正确。技能目录为空。安装到 `/Applications` 后恢复了调试阶段留下的窗口和命令块，并与旧 WarpOss 同时运行。
- **范围**　未公证、未公开发布。Linux 和 Windows 打包脚本仍用 WarpOss。TUI 打包仍启用已删除的 `voice_input`。

### 第二十八轮 · 独立应用身份

- **标识**　显示名改为 Warp Lite，应用标识为 `dev.warp.WarpLite`，链接协议为 `warplite://`。数据库在 `~/Library/Application Support/dev.warp.WarpLite`，配置在 `~/.warp-lite`，日志为 `warp-lite.log`。内部仍用 `Channel::Oss` 和程序名 `warp-oss`，便于合并上游。TUI 沿用 `~/.warp_cli-oss`。
- **旧数据**　退出 WarpOss 后，在首次启动 Warp Lite 前运行[导入脚本](script/macos/import_warposs_data)。脚本复制数据库、配置和系统偏好，不含 `.mcp.json`、日志和钥匙串凭据。旧应用占用数据库或新数据已存在时拒绝执行。回退时直接打开 WarpOss。
- **验证**　用现有数据副本导入，13 条历史、命令块、迁移记录和偏好逐项一致，原文件校验值不变。新旧应用同时运行时各用自己的数据库和日志。11 项 Lite 窗口用例通过，Debug 包签名校验通过。
- **范围**　当时未构建正式包和 DMG。Linux、Windows 打包脚本及桌面文件仍用 WarpOss，与新标识不一致，在这些平台打包前需先同步。正式包见第二十九轮。

### 第二十七轮 · 合并两端依赖清理并实测

- **依赖对比**　合并另一台机器的 7 个提交后，沿用第二十一轮口径，Lite 开发和打包特性组合均从 844 降至 823 个包，完整版 GUI 从 946 降至 938 个包。[依赖检查](script/test_warp_lite_dependencies)的禁用清单取两端并集。
- **修复**　补上 `input_classifier` 特性定义，完整版恢复自然语言识别。`warp_multi_agent_client` 自行声明 `tracing-futures` 的 `futures-03` 特性。Lite 编译警告清零，斜杠命令单测改为断言输入保持 Shell 模式。
- **真实窗口**　11 项 Lite 用例全部通过，覆盖布局、标签关闭、会话选择、菜单、本地入口、设置搜索、外观和旧窗口恢复。用例程序以完整特性加 `warp_lite` 编译，不等同于 Lite 构建。
- **Lite 应用包**　签名校验通过，Debug 包 567 MiB。隔离配置启动后 RSS 约 243 MiB，单次采样未见网络连接。旧混合布局连续启动两次，原终端 UUID 不变，迁移前备份只生成一份。该包未做界面交互，拼音选词、全屏程序内拖动分隔线和外部编辑器仍待手工复核。

### 第二十六轮 · 云对象与 AI 历史分离

- **依赖对比**　沿用第二十五轮的独立编译统计口径，`cloud_object_models` 从 639 降至 527 个包，`cloud_object_client` 从 640 降至 529 个包。[依赖检查](script/test_warp_lite_dependencies)覆盖云对象客户端到 `ai`、`computer_use`、`warp_terminal` 和 `warp_editor` 的传递依赖。Lite 开发和打包特性组合仍为 844 个包，完整版 GUI 为 946 个包。Lite 中 `cargo tree -i ai` 仅剩 `warp` 直接引用，应用层仍需继续拆分。
- **旧数据**　[共享类型](crates/ai_types/src/lib.rs)提供 `AIDocumentId` 和 `LLMId`，原有 `ai` 导入路径继续可用。笔记本沿用 UUID 文本，执行配置沿用模型 ID 字符串。未更改 SQLite 表或同步队列格式。
- **会话权限**　[云对象更新器](app/src/server/cloud_objects/update_manager.rs)处理网络请求、重试和用户资料更新。[分享对话框](app/src/drive/sharing/dialog/mod.rs)在成功回调中更新已加载或历史会话的权限。链接请求只返回成功状态，回调读取最新元数据并仅修改链接字段。

### 第二十五轮 · 服务端客户端与云对象分离

- **依赖对比**　macOS Apple Silicon 下单独运行 `cargo tree -p warp_server_client --no-default-features -e normal,build`，按包名和版本去重并计入根包，从 641 降至 472 个包。Lite 开发和打包特性组合仍为 844 个包，完整版 GUI 为 946 个包。应用仍直接依赖云对象和 AI 历史模型。
- **依赖边界**　文件夹和通用字符串对象的 ID 直接取自 `cloud_objects`。API Key 失效请求使用字符串切片。[服务端客户端](crates/warp_server_client/Cargo.toml)不再转发 Drive 模块、对象 ID、宏或云对象测试特性。[依赖检查](script/test_warp_lite_dependencies)单独验证该客户端不引入 `ai`、云对象客户端、模型及持久化层。共享 GraphQL 和 `warp_multi_agent_api` 仍在依赖图中。

### 第二十四轮 · Firebase 认证和本地状态

- **依赖对比**　按第二十一轮的统计口径，macOS Apple Silicon 的 Lite 开发和打包特性组合均从 845 降至 844 个包。完整版 GUI 仍为 946 个包。[依赖检查](script/test_warp_lite_dependencies)同时检查 `firebase` 包和服务端客户端、认证库启用的特性。
- **认证与账户读写**　完整版和 TUI 启用 `firebase_auth`。Lite 不编译 Firebase 令牌交换、代理重试、匿名账户创建、`WARP_USER_SECRET` 恢复和账户安全存储读写。[认证会话](crates/warp_server_client/src/auth/session.rs)在关闭该特性时拒绝 Firebase 登录及缓存令牌，保留 API Key、Bearer 和会话 Cookie 的独立路径。应用自身的本地历史和 SQLite 恢复逻辑未改动。
- **共享边界**　`warp_server_auth` 仍提供用户标识、登录状态和凭据数据类型。仅在启用托管密钥时编译身份接口适配器。应用表单仍直接使用 `warp_managed_secrets` 类型。云对象客户端、AI 历史协议及服务端共享客户端仍需继续拆分。

### 第二十三轮 · Agent 事件流与 HTTP 依赖

- **依赖对比**　沿用第二十一轮的 macOS Apple Silicon 统计口径，Lite 从 848 降至 845 个包。增加 `release_bundle,extern_plist` 后仍为 845，完整版 GUI 为 946。新增[回归检查项](script/test_warp_lite_dependencies)覆盖 `oauth2`、`aha-reqwest-eventsource` 和 `eventsource-stream`。
- **Agent 事件**　`agent_mode`、`agent_shared_sessions` 和 `tui` 启用 `agent_events`，按需编译事件订阅、重连、子任务状态跟踪、待处理队列、消息回执和游标同步。共享终端的子任务监听随该特性启用。[本地窗格恢复](app/src/pane_group/child_agent/restoration.rs)直接从任务数据读取执行器类型，无需引入事件流。
- **HTTP**　[服务客户端](crates/warp_server_client/Cargo.toml)按需启用 HTTP 事件流及其 IAP 检测。删除工作区中无调用方的通用 HTTP OAuth 适配器，MCP 继续直接使用 OAuth。完整版和其他工作区成员仍需要这些包，因此锁文件保留对应版本。
- **范围**　共享网络客户端、认证状态、云对象和 AI 历史协议仍在 Lite 依赖树中。本轮未测量安装包大小与启动耗时。

### 第二十二轮 · 历史消息与服务实现分离

- **依赖对比**　沿用第二十一轮的 macOS Apple Silicon 统计口径，Lite 从 894 降至 848 个包，增加 `release_bundle,extern_plist` 后仍为 848。完整版 GUI 保持 946 个包。[依赖检查](script/test_warp_lite_dependencies)增加了对 `rmcp`、Grok OAuth、托管密钥管理器、Tink 和 HPKE 的检查。
- **MCP 历史**　[共享结果类型](crates/ai/src/agent/action_result/mcp.rs)在 Lite 直接保留协议中的工具输出与资源内容。[回归测试](crates/ai/src/agent/action_result/convert_tests.rs)验证 JSON 展示、图片和二进制资源往返。仅启用 `agent_mode` 不再引入 `rmcp`，`mcp_server` 负责启用 SDK 和服务。
- **AI 和云端凭据**　Lite 不编译 Grok OAuth、Gemini Enterprise 凭据刷新、托管密钥上传及 GCP 凭据准备。[托管密钥共享层](crates/managed_secrets/src/lib.rs)保留客户端接口、密钥值和身份接口，管理器由 `manager` 特性引入。完整版、TUI 和密钥 WASM 包显式保留所需能力。
- **仍需拆分**　`ai` 与 `warp_multi_agent_api` 仍用于输入、历史和持久化。云对象、本地存储和共享窗口仍引用 `cloud_object_*`、`warp_server_auth`、`warp_server_client`，认证和表单仍引用 `warp_managed_secrets` 的接口及数据类型。包数量不代表应用包体积或启动耗时。

### 第二十一轮 · Lite 编译依赖

- **构建入口**　单独编译 Lite 请用 `cargo build -p warp --bin warp-oss --no-default-features --features gui,warp_lite`。Cargo 特性会叠加，省略 `--no-default-features` 或与完整应用、TUI 一起构建会重新引入服务。开发脚本和 OSS GUI 打包入口已选用精简特性。其他渠道保留默认特性。
- **依赖对比**　macOS Apple Silicon 下用 `cargo tree -p warp -e normal,build` 比较改动前后的 GUI，按包名与版本去重并计入根包，从 946 降至 894。增加 `release_bundle,extern_plist` 后仍为 894。完整版 GUI 保留原有 946 个包。[回归检查](script/test_warp_lite_dependencies)验证 Lite 特性和实际依赖，不以锁文件中是否有包名为准。
- **AI 与云服务**　`agent_mode` 控制多 Agent 请求转换、`warp_multi_agent_client` 和 AWS SDK。关闭时共享调用入口直接返回不可用错误。`cloud_mode` 控制 OpenTelemetry 导出、凭据刷新及 HTTP 追踪头。Lite 调试构建不再自动注入 Agent 调试特性。
- **MCP**　`mcp_server` 控制原生服务、OAuth、重连、配置监听和工具执行。Lite 不编译 `mcp`，`rmcp` 仅启用 `base64`，用于共享请求与历史消息的内容类型。保留配置路径识别，供文件写入权限检查使用。
- **仍需拆分**　输入、历史与持久化仍使用 `ai`、`warp_multi_agent_api` 和云对象类型。共享启动和窗口模型仍引用 `warp_server_auth`、`warp_server_client`、`cloud_object_client` 与 `warp_managed_secrets`。运行时跳过注册的服务不计为已移出依赖树。

### 第二十轮 · 编辑器残留与 macOS Lite 打包

- **源码**　移除旧 Markdown 视图切换使用的滚动比例入口、未使用的焦点滚轮模式、重复的评论模型构造函数，以及笔记命令下拉框焦点查询和表格计数转发。保留差异查看器的滚轮开关、富文本编辑器和底层视口测试。
- **依赖**　[macOS 打包脚本](script/macos/bundle) 的 OSS GUI 使用 `release_bundle,extern_plist,gui,warp_lite`。Lite 不注册输入分类模型，打包时不再启用 V3 模型和 V2 启发式特性。核对正常与构建依赖树后，仍有输入类型等引用的 `input_classifier`，无 Candle 和 tokenizers。其他 GUI 渠道沿用原特性。
- **资源**　[开发运行](script/macos/run)和正式包均跳过 Agent、MCP 及按渠道分发的技能。其他 OSS 二进制仍可打包技能。在新临时目录对比，关闭许可证和设置生成后，技能资源减少 134 个文件，共 1,869,742 字节。[脚本测试](script/test_prepare_bundled_resources)覆盖复用旧目录、版本元数据和设置 schema。完整应用包大小、启动和交互仍待实测。

### 第十九轮 · 认证、团队与服务端

- Lite 使用无账户状态和不可用的安全存储，不加载登录凭据或环境变量中的 Warp API 密钥，不启动认证、密钥刷新、托管密钥、团队轮询和用户资料服务。跳过旧库中的团队、成员、策略和选中组织，保留原表供回退。
- [OSS 入口](app/src/bin/oss.rs) 不再配置生产地址或 Firebase 密钥。共享窗口模型仍依赖 `ServerApi` 类型，启动仅保留空句柄。若共享代码要求发送请求，[离线客户端](crates/http_client/src/lib.rs) 在建立连接前拒绝 HTTP 请求，并关闭事件流入口。P6 继续追踪编译依赖。
- 停用本地 HTTP 服务，保留终端 PTY、进程间通信和本地控制命令入口。控制服务仍受 `WarpControlCli` 和用户设置双重限制，OSS 默认不开启。
- 32 项定向测试和 12 项窗口测试通过。覆盖跳过凭据、阻止普通请求和预构造请求连接本机、模拟断网重连、终端补全与窗口恢复。重连后未注册认证、密钥、团队轮询和本地 HTTP 服务，服务端传输层未创建。
- 在 macOS 临时目录两次启动 `warp-oss`，第二次带模拟 API 密钥和旧团队、组织、待同步工作流数据。终端标识和目录恢复，旧表与重试次数不变，SQLite 完整性快检通过。每次对主进程及两个子进程采样三次，均未观察到 IP 套接字。抽样不覆盖短时请求，完整 DNS、HTTP、WebSocket、空闲 10 分钟及睡眠唤醒验收仍待执行。

### 第十八轮 · Drive 与共享

- [启动流程](app/src/lib.rs)在 Lite 跳过云对象、操作记录、同步队列、更新管理器、监听器、笔记与云工作流管理器、共享会话和权限管理器。[本地终端](app/src/terminal/local_tty/terminal_view_adaptor.rs)不注册共享广播及重连回调。命令面板、窗格标题和输入框不创建 Drive 搜索、分享弹窗或云提示菜单。
- [命令历史](app/src/terminal/history.rs)忽略旧云工作流 ID，保留本地命令模板。项目工作流仍从本地文件加载，回填参数时跳过云枚举和环境变量。退出时仍检查本地运行中的命令和未保存的代码，等待本地数据库写入结束。
- 31 项定向单测与 10 项窗口用例通过，覆盖本地项目工作流、历史搜索与回填、补全、分屏、标签关闭、上下文菜单和旧窗口恢复。[重连回归](crates/integration/src/test/workspace.rs)通过应用网络状态模型模拟离线再上线，检查 10 个 Drive、同步及共享服务均未注册，并触发旧导出和共享动作。隔离配置开启退出警告，首次正常退出后插入待同步工作流、重试计数和操作记录。再次启动并退出后，三个表的记录、终端 UUID 和目录保持一致，SQLite 快速检查通过。
- 保留旧数据和其他构建使用的共用实现。认证、团队和服务端客户端归 P5.4，编译依赖与包体清理归 P6。

### 第十七轮 · Agent 和 MCP

- [启动流程](app/src/lib.rs)跳过对话历史、恢复队列、活动会话、AI 文档、云环境、编排服务和 MCP 管理器。Lite 不创建 Agent 操作执行器、输入工具栏和会话列表。共享输入状态、设置类型及其他构建使用的实现仍保留，依赖树和包体清理归 P6。
- [本地终端](app/src/terminal/view.rs)不再为长命令调度 CLI Agent 检测。标题、搜索、项目树、关闭和撤销关闭路径不要求会话模型存在。[持久化](app/src/persistence/sqlite.rs)跳过 AI 查询、对话元数据与 MCP 安装和运行记录的加载，保存窗口时保留旧 MCP 运行记录。
- [真实窗口用例](crates/integration/src/test/workspace.rs)在隔离配置中放置一个仅创建标记文件的 MCP 服务。启动后执行 `git --version`，检查服务未运行、MCP 监听路径未启用，并[检查模型注册](app/src/integration_testing/workspace/step.rs)。
- 30 项定向单测和 11 项真实窗口用例通过，覆盖命令补全、分屏关闭、切换标签、项目树键盘导航和旧窗口恢复。macOS 调试包签名校验通过，隔离配置下两次启动和正常退出，终端 UUID 与目录保持一致。第二次启动前加入旧 MCP 运行记录，退出后该记录仍在，配置未被重写，测试服务未启动。

### 第十六轮 · 更新、推广和上报

- 删除 GUI 更新模型、公告命令、邀请奖励弹窗和相关请求。保留旧奖励主题的标识和本地资源，已有主题偏好仍可读取。TUI 独立更新机制不变。
- Lite 跳过遥测上下文、采集器、上传客户端、远端崩溃上报和实验分组。退出仍写入本地状态，保留本地错误日志和崩溃恢复回调。共享遥测实现仍供其他构建使用。
- macOS 调试包签名校验通过。对空白配置和旧混合布局分别执行两次启动、正常退出、数据库校验和旧库回退。在仅禁止测试进程及其子进程外发 IP 连接时重复同一组，共 8 次。终端 UUID、目录、历史与配置保持稳定，备份能恢复原有 3 个窗格。
- 19 项定向单测、7 项 GUI 集成测试和 TUI 编译检查通过。覆盖遥测开关、模型缺席、原生菜单、终端右键菜单、分屏、会话切换和两种旧布局恢复。
- 允许联网的一组通过回环代理观察，4 次均未收到代理请求，发出退出指令到进程结束用时 0.13–0.20 秒。代理无法覆盖直接连接和 DNS。完整网络验收仍需覆盖空闲、睡眠唤醒、断网重连及长周期任务，见 P5 末尾。

### 第十五轮 · 无账户双启动和备份回退

- Lite 图形端直接创建无凭据会话，不读取旧 Warp 用户凭据，不用传入的 API Key 登录。用户刷新、保存和删除凭据均跳过，保留钥匙串原值。
- [四组样本](docs/warp-lite/p4-4.md)共 8 次启动和正常退出。命令、目录、布局和迁移记录稳定，语言与快捷键文件未被重写。旧混合布局仅生成一份备份，独立回退后可读到 3 个原窗格、2 条历史和 1 条笔记。
- 18 项目标单测、4 项真实窗口用例和调试包签名校验通过。使用隔离目录和测试数据，未读取真实账户或监测系统钥匙串调用。

### 第十四轮 · 数据库迁移与回退

- [新增迁移](crates/persistence/migrations/2026-12-13-000000_drop_retired_panel_widths/)移除不再使用的 AI 和 Drive 面板宽度，同步清理 Diesel schema、模型、窗口快照和尺寸句柄。保留完整版仍在使用的 Voltron 宽度，未删除笔记、工作流、对象元数据或待同步操作。
- [启动逻辑](app/src/persistence/sqlite.rs)在已有库需要升级时先生成包含已提交 WAL 数据的完整备份，校验后用同一事务执行待处理迁移。Lite 首次跨目录导入保留原库，目标存在时不覆盖。Lite 跳过云对象及待同步操作加载。初始化或整体读取失败时停用数据库写入，macOS 显示本地提示。
- [SQLite 与启动配置测试](app/src/persistence/sqlite_tests.rs)共 37 项通过，覆盖迁移失败回滚、备份权限、未同步内容、独立恢复、重复打开和保留原目录。另在临时库执行[导出与回退命令](docs/warp-lite/p4-3.md)，核对 5 张表的 JSON、恢复后的笔记及正反向 SQL。未使用个人库，未实际触发 macOS 故障弹窗。

### 第十三轮 · 旧窗口布局兼容

- Lite 在[读取窗口快照](app/src/persistence/sqlite.rs)时只恢复终端和设置窗格。跳过已移除、未知类型及缺少记录的节点。移除空分支，单一子节点继承外层比例。保留终端 UUID、有效目录、Shell、焦点和标签顺序，忽略旧 Agent 会话、模型和输入模式。
- 跳过空标签后重新计算选中位置，原选中项失效时优先选右侧，末尾回退到左侧。清除没有成员的标签组。窗口没有可用标签时沿用[工作区](app/src/workspace/view.rs)的单终端兜底。恢复历史输出不重跑命令，也不恢复已退出的进程。
- 8 项[目标单测](app/src/persistence/sqlite_tests.rs)和 8 项[真实窗口用例](crates/integration/src/test/session_restoration.rs)通过。嵌套分屏样本保留 3∶7 比例和焦点。两个新增 Lite 窗口用例分别核对混合 Notebook 布局中的原终端 UUID，以及纯工作流窗口只创建一个本地终端。
- 本轮只使用隔离测试库，未迁移个人数据库。正常保存仍会重建布局快照，使用旧个人库前应先完成 P4.3 备份与回退。

### 第十二轮 · 本地数据读写关系

- [P4.1 数据清单](docs/warp-lite/p4-1.md)覆盖 50 张表、Shell 历史文件、配置文件、平台偏好和钥匙串。旧库样本传入测试用户 ID 和空 ID 时均读出 16 条命令，逐条比较 12 个字段及顺序一致。历史搜索还依赖 Shell 文件和主机信息。
- 7 项单测和 3 项真实窗口用例通过。旧设置页恢复到外观页。本轮未修改正式读写逻辑。迁移前仍需处理云对象读取失败阻断历史加载、首次保存覆盖旧快照等风险。

### 第十一轮 · 双语界面和设置搜索

- [本地化](app/src/localization.rs)保留英文原文回退。清理已移除设置和账户入口的翻译，补齐本地菜单、标签栏、设置、下拉框、正则弹窗、无结果提示、设置文件错误及关闭确认。会话标题、目录路径和用户命名的标签配置按原文显示。配置错误保留具体键名，关闭提示保留进程数和文件名。
- [设置搜索回归](crates/integration/src/test/settings_navigation.rs)按页和匹配行数断言。保留查询切换语言，标题、列表、选中值和页脚随之更新。搜索“分屏”或 `split pane` 仅显示调暗非活动窗格和焦点跟随鼠标两项，见[简中](docs/warp-lite/p3-5/split-zh.png)和[英文](docs/warp-lite/p3-5/split-en.png)。搜索“补全”或 `completion` 仅显示符号补全、输入时显示补全菜单和 Tab 键操作三项，见[简中](docs/warp-lite/p3-5/completion-zh.png)和[英文](docs/warp-lite/p3-5/completion-en.png)。[无匹配时](docs/warp-lite/p3-5/empty.png)提供搜索提示，[清空后](docs/warp-lite/p3-5/restored.png)恢复分类。
- 62 项单测和 8 项真实窗口用例通过，覆盖设置、菜单、旧入口、会话选择、外观恢复和标签关闭。关闭确认及配置错误通过检查双语对话框数据和错误文案验收，未实际终止用户进程或破坏现有配置。打包和签名校验通过，使用独立英文配置启动、正常退出并重启后，配置保留 `language = "english"`。未逐一人工检查所有系统弹窗和平台专属提示。

### 第十轮 · 重启后保留外观偏好

- [主题](app/src/settings/theme.rs)在 Lite 中始终显示浅色，保留原有主题和跟随系统偏好。移除启动时强制写入配置的逻辑。[命令块分隔线](app/src/terminal/block_list_settings.rs)只在 Lite 没有保存值时默认关闭，普通和紧凑布局都读取已保存的选择。
- 竖排标签默认关闭。开启后，新窗口展开侧栏，恢复窗口沿用上次的展开或收起状态。启用「恢复窗口时显示竖排标签面板」会强制展开。关闭竖排标签后，恢复窗口和拖出标签都忽略旧的展开状态。
- 14 项目标单测通过。[真实窗口用例](crates/integration/src/test/settings_file_hot_reload.rs)载入旧配置，执行两条命令后核对[分隔线和竖排标签截图](docs/warp-lite/p3-4/saved.png)。签名校验通过的应用使用同一独立配置启动、正常退出并重启，原有深色主题、跟随系统、分隔线和两个竖排选项均未被改写。此前版本已覆盖的历史偏好无法自动找回。

### 第九轮 · 本地设置和搜索

- Lite 的[隐私页](app/src/settings_view/privacy_page.rs)只创建本地命令历史说明和敏感信息遮盖控件。保留自定义正则。遮盖不会删除本机或 Shell 已有的历史记录。
- 外观、功能和快捷键页移除无效的会话标题、云同步提示及相关搜索词。命令面板同步限制设置开关及上下文标志。保留本地终端字体、输入、补全和分屏设置。完整版的共享实现仍在。
- 42 项设置单测和 7 项真实窗口用例通过。[搜索回归](crates/integration/src/test/settings_navigation.rs)覆盖历史、敏感信息、字体、补全，验证会话、Drive、云端、Agent、遥测、崩溃报告和上传关键词无结果，清空后恢复分类。另检查设置页的打开与关闭、原生菜单、本地入口和历史搜索。截图见[隐私页](docs/warp-lite/p3-3/privacy.png)和[字体搜索](docs/warp-lite/p3-3/font.png)。

### 第八轮 · 本地入口与旧配置

- [URI](app/src/uri/mod.rs) 在分派前检查目标，保留本地窗口、标签、文件、仓库、Docker、启动布局、会话定位和可用设置。拒绝旧 Drive、团队、共享会话、MCP、云任务和对话链接。文件树有独立事件，旧 Drive 或对话侧栏快照不再打开项目树。Dock 继续只提供新建窗口。
- [命令面板](app/src/search/command_palette/data_sources.rs) 排除云对象和对话最近项。终端右键移除分享和保存到 Drive 的入口，保留本地命令搜索、复制和粘贴。竖排标签不取 Agent 标题、提示词、云端状态和 Drive 徽标。用户仍可在本地 Shell 运行第三方 CLI。
- 导入 [快捷键](app/src/keyboard.rs) 时跳过不可用的动作及 AI、笔记本和云环境变量组。读取 [启动配置](app/src/user_config/native.rs) 时，任一窗格需要 Agent 或云端的 YAML 布局、TOML 标签配置整项跳过，避免执行一半。原配置文件保持不变。规则只看窗格类型，不检查用户写的 Shell 命令。
- 文件树和全局搜索原本交给内置编辑器的本地文件改交外部编辑器，保留行列信息。测试截获请求并检查路径，实际编辑器启动与中文路径行列定位仍待手动验证。
- `test_lite_local_entries` 覆盖 13 个被拒链接、7 个本地链接、混合分屏、快捷键 YAML 导入、旧面板动作和新建标签。另有 14 项回归通过，涵盖文件树键盘导航、两项历史搜索、四项右键、窄窗、原生菜单、设置、本地工作流、补全、会话选择和标签关闭。历史搜索用例根据列表向上或向下展开选择方向，仍要求回填同一条命令。

### 第七轮 · macOS 原生菜单与语言切换

- Lite 顶栏保留 Warp、文件、编辑、视图、标签页、块和窗口。移除 AI、Drive、Agent 会话列表、外链帮助、隐私外链和应用调试子菜单。保留本地工作流、输入同步、项目文件树及侧栏快捷键。Dock 仍可新建窗口。
- Lite 启动时跳过对应的云对象创建、分享、邀请、AI 命令搜索和 MCP 管理绑定。原先名为 `ToggleWarpDrive` 的本地侧栏快捷键改用 `CustomAction::ToggleLeftPanel`，用户绑定名 `workspace:toggle_left_panel` 不变。非 Lite 构建仍使用原有云菜单和绑定。本轮不涉及云服务实现和依赖删除。
- 真实窗口测试首次切换语言时，AppKit 因系统“服务”子菜单仍属于旧菜单而中止进程。[修复](crates/warpui/src/platform/mac/objc/app.m)在重建菜单时先解除旧的父子关系，再挂载同一份系统菜单。
- `test_lite_native_menus` 在隔离配置下通过简中冷启动、切换英文、切回简中，检查菜单标题、动作描述、分隔线、Dock 和 15 个禁用绑定。另有设置开关、本地项目工作流、键入补全、会话选择、标签关闭五项回归通过。旧配置导入、右键、URI 和命令面板旁路留到 P3.2。

### 第六轮 · 两种窗口尺寸的工作区验收

- 真实窗口用例 `test_lite_layout_narrow` 和 `test_lite_layout_wide` 使用含空格的中文路径，分别验证 960×640 和 1440×900 逻辑尺寸。构建 `cargo build --offline -p integration --bin integration --features warp/warp_lite` 后，设置 `WARPUI_USE_REAL_DISPLAY_IN_INTEGRATION_TESTS=1` 和 `WARP_INTEGRATION_TEST_ARTIFACTS_DIR`，逐一运行 `target/debug/integration <用例名>`。
- 横排标签宽度在 58 至 70 pt 之间时保留图标和独立关闭区，悬停时显示关闭按钮。小于 58 pt 时仍只允许直接关闭当前标签。实测十个标签时关闭第二个，最后一个标签仍聚焦。随后按 Esc 关闭选择器，再用 ⌘3 回到原来的三窗格，右下窗格保留焦点。
- 会话列表从左侧截断过长的副标题，优先保留末级目录与状态。筛选仍匹配完整文本。终端字号增加四档后，备用屏幕程序在尺寸变化时重绘，核对 PTY 行列数和四角标记，窄窗为 27 行 93 列，宽窗为 40 行 141 列。
- 另有 14 项真实显示回归通过，覆盖补全及候选定位、撤销重做、选择与组词事件、字号、备用屏幕、滚动、窗格恢复、会话切换和连续关闭。视觉依据沿用本机 Rex 的观察记录。本轮未能重新读取官网四张参考图。L2、L3、L5、L6 仍需手工复核带空格路径中段补全、系统拼音选词、全屏程序内拖动分隔线、重启恢复与外部编辑器打开中文文件。

| 逻辑尺寸 | 单窗格 | 分屏 | 标签与会话 |
| --- | --- | --- | --- |
| 960×640 | [默认](docs/warp-lite/p2-4/narrow/single.png) · [大字号](docs/warp-lite/p2-4/narrow/large.png) · [全屏四角](docs/warp-lite/p2-4/narrow/edges.png) | [三窗格](docs/warp-lite/p2-4/narrow/split.png) · [放大](docs/warp-lite/p2-4/narrow/zoom.png) · [还原后竖排](docs/warp-lite/p2-4/narrow/vertical.png) | [十标签悬停](docs/warp-lite/p2-4/narrow/ten.png) · [会话列表](docs/warp-lite/p2-4/narrow/picker.png) |
| 1440×900 | [默认](docs/warp-lite/p2-4/wide/single.png) · [大字号](docs/warp-lite/p2-4/wide/large.png) · [全屏四角](docs/warp-lite/p2-4/wide/edges.png) | [三窗格](docs/warp-lite/p2-4/wide/split.png) · [放大](docs/warp-lite/p2-4/wide/zoom.png) · [还原后竖排](docs/warp-lite/p2-4/wide/vertical.png) | [十标签悬停](docs/warp-lite/p2-4/wide/ten.png) · [会话列表](docs/warp-lite/p2-4/wide/picker.png) |

### 第五轮 · 本地会话与标签关闭

- 对照本机 Rex 的横排标签。标题靠左，关闭位预留在末端，保留已有左侧关闭偏好。横排、竖排的关闭符号共用 14 pt 图标和 20 pt 点击区，悬停与按下分两级加深。横排极窄标签只允许在当前标签上显示关闭按钮，避免误关后台会话。
- 点击横排标签左侧的叠层图标，按标题、目录或 Shell 筛选当前窗口的标签。按 ↑ / ↓ 选择，Enter 确认，Esc 返回，数字快捷键沿用原绑定。清空筛选后可选「新建本地会话」。选择器按窗格组 ID 切换，保留原窗格焦点和草稿。打开或筛选时根据聚焦窗格的本地命令状态和退出码显示快照，未知留空。
- 手动真实显示用例 `test_lite_session_picker` 验证分屏草稿、目录筛选、键盘切换和新建。`test_lite_tab_close` 验证按下不激活、移出取消、连续关闭时中心位置变化小于 1 pt。十标签测试曾在按下时意外激活后台标签，随后三次独立复测通过。P2.4 继续在窄窗口与快速移动鼠标时复核。
- [标签悬停](docs/warp-lite/p2-3/tab.png) · [按钮悬停](docs/warp-lite/p2-3/hover.png) · [按下](docs/warp-lite/p2-3/pressed.png) · [十个标签](docs/warp-lite/p2-3/ten-tabs.png) · [本地会话](docs/warp-lite/p2-3/sessions.png)

### 第四轮 · 多窗格和连续输出

- 统一单窗格、分屏与放大视图。终端内容面使用 9 pt 圆角、1 pt 描边、左右和底部约 7 pt 外边距，分屏间隔 8 pt。标题高 30 pt，Shell 与终端正文左对齐，目录从左侧截断。活动分屏用主题强调色描边，取消蓝色角标。仅当前窗格显示操作，放大后只保留还原和关闭。分隔线悬停时显示，保留两侧拖动命中区和双击复位。
- Lite 默认使用 Waterfall 输入位置和紧凑间距，尊重已有位置与间距设置。隐藏默认内存统计，移除提示符目录、Git 分支和差异信息的常驻边框，保留菜单和悬停。字体、行高、ANSI 配色与编辑器缓冲区未变。
- 共享终端模型修正了 `clear` 执行时命令块高度尚为零的情况。清屏命令保留在滚动历史，空闲状态下的 Ctrl+L 仍让下一条命令出现在清屏后。
- 69 项窗格布局和命令块单元测试、20 项 GUI 用例通过。包括真实窗口分屏按钮、放大还原和关闭、焦点切换、滚动和选择、清屏、终端尺寸、字号变化、补全位置、组词事件、Vim 进入退出与四种鼠标转发组合。测试按终端实际边界定位选区和右键，显式核对鼠标转发设置。P2.4 继续验证全屏末行末列字符、窄窗口与极端字号，系统输入法选词仍待人工复核。
- [单窗格](docs/warp-lite/p2-2/single.png) · [连续输出](docs/warp-lite/p2-2/output.png) · [三窗格](docs/warp-lite/p2-2/split.png) · [放大](docs/warp-lite/p2-2/zoom.png) · [补全](docs/warp-lite/p2-2/completion.png) · [竖排标签](docs/warp-lite/p2-2/vertical.png) · [设置搜索](docs/warp-lite/p2-2/settings.png)

### 第三轮 · 顶栏和单窗格

- Lite 顶栏内容高 42 pt，另有 1 pt 下边界。原生标题栏、窗格拖动偏移和标签脱离判定共用高度计算。保留原生窗口控件位置、标签自定义色、分组和关闭逻辑。常规终端标签有终端图标，活动标签使用主题背景。横排右侧新增命令面板入口，竖排搜索改用对应语言的命令面板名称。
- 单窗格两侧及底部各留 7 pt，圆角 9 pt，描边 1 pt。沿用 34 pt 的现有窗格标题高度，左侧显示 Shell 和工作目录，右侧按钮复用向右、向下分屏操作。没有修改输入模式、ANSI 配色或终端行高。P2.2 再结合分屏和大字号检查标题能否缩到 30 pt。
- 对照 [原始基线](docs/warp-lite/baseline/) 与新版 [单窗格](docs/warp-lite/p2-1/single.png)、[补全](docs/warp-lite/p2-1/completion.png)、[四标签三窗格](docs/warp-lite/p2-1/split.png)、[竖排标签](docs/warp-lite/p2-1/vertical.png)、[设置搜索](docs/warp-lite/p2-1/settings.png)。沿用下方真实显示测试命令。测试框架输出不含 macOS 原生红绿灯。
- 真实显示测试点击两个新按钮后均成功启动新窗格。标签切换、恢复已关窗格、键入候选、接受补全、弹层定位和组词期间输入六项回归通过。另用 `--features warp/warp_lite,drag_tabs_to_windows` 构建 integration，标签拖动重排与脱离为新窗口均通过。日常 Debug 包仍沿用 `gui,warp_lite`，未额外开启跨窗口拖动。设置页搜索 `font` 仍无匹配，留给 P3。项目选择器属于 P2.3，窄窗口、长路径及全屏应用矩阵属于 P2.4。

### 第二轮 · 本地候选与视觉基线

- 检查签名库 `d3725aa` 后发现 npm 搜索、SDKMAN 版本查询会调用 curl，部分云服务 CLI 也会请求远端。当前经典补全的动态候选和别名查询都经过 [SessionContext](app/src/completer/mod.rs)。Lite 仅在本地会话执行已审查的脚本，限制 Git 延迟抓取，给 Cargo、npm 设置离线环境。升级签名库时复核命令字符串。未列入清单的外部动态候选会缺失，静态签名和本地路径仍保留。这一限制不约束用户主动执行的命令，也无法保证自定义 PATH 下的程序完全断网。
- 50 项补全、别名及输入测试通过，签名校验通过。独立新版实测 `git checkout feature-l` 按 Tab 得到 `feature-local`，未执行。P1.1 仍需补异步竞态和生成器失败时继续编辑的端到端验证。
- 5 项编辑器标记文本测试通过，覆盖 `nihao` 转为“你好”、多选区、Vim。真实窗口使用 Ctrl+Space 后只得到英文，无法确认切换成功。待用系统简体拼音输入 `echo ` 后的“你好”，确认空格选词不执行、回车只执行一次、Esc 取消组词保留草稿。
- macOS 真实显示集成测试 [test_lite_workspace_baseline](crates/integration/src/test.rs) 显式开启 Lite，使用默认测试字号，输出 2560 × 1600。已检查 [单窗格](docs/warp-lite/baseline/single.png)、[四标签三窗格](docs/warp-lite/baseline/split.png)、[竖排标签](docs/warp-lite/baseline/vertical.png)、[补全弹层](docs/warp-lite/baseline/completion.png)、[设置搜索](docs/warp-lite/baseline/settings.png)。竖排标题栏仍提到 agents，设置搜索 `font` 显示无匹配，P3 在日常配置复查。截图来自测试配置，Git 分支和改动数字随工作区改变。

```bash
cargo build --offline -p integration --bin integration --features warp/warp_lite
WARPUI_USE_REAL_DISPLAY_IN_INTEGRATION_TESTS=1 WARP_INTEGRATION_TEST_ARTIFACTS_DIR=/tmp/wl-shots target/debug/integration test_lite_workspace_baseline
```

### 第一轮验证记录

- **构建**　macOS 27.2.1，Apple Silicon，zsh，Debug OSS。运行 `RUSTC_WRAPPER= WARP_BIN_NAME=warp-oss WARP_CHANNEL=oss FEATURES=gui,warp_lite ./script/macos/run --dont-open`，产物 `target/debug/bundle/osx/WarpOss.app` 约 636 MiB，通过 `codesign --verify --deep --strict`。改动前主进程空闲 RSS 单次采样约 333 MiB。首次可输入时间、字体和缩放待记录。
- **输入与渲染**　Lite 固定 Shell，绕过自然语言分类、Agent 斜杠命令与附件处理，过滤对话历史，取消 Agent 状态视图和错误的调试提示。共用的 Agent 类型和非 Lite 入口仍在，P1.3 的剩余引用需结合 P5、P6 清点。
- **补全**　当前依赖树使用 `warp_completer` 和 `warp-command-signatures`。在独立配置、禁止出站 IP 连接的 zsh 中，用分支 `feature-local`、`feature-test` 和目录 `中文 目录` 下的 `hello world`、`hello warp` 验证。输入 `git checkout feature-l` 按 Tab 补齐且不执行，中文路径正确转义，`cat hello` 补齐公共前缀，继续输入到 `wo` 后按 → 接受余下文件名。本次断网实测只覆盖上述候选。
- **交互**　实测中文粘贴、行中编辑、撤销重做、历史回填、Shell 注释、多行命令、分屏及切换标签后恢复草稿。合成输入事件已测，系统中文输入法选词待测。尚需脱敏旧布局及日常配置完整 L1–L8。
- **回归**　本机未安装 nextest，改用 `cargo test`。初测 37 项中 26 项因模拟 HTTP 服务嵌套 Tokio 运行时等问题失败。隔离测试依赖后，应用定向测试 58 项、编辑器 501 项、补全 183 项通过，补全另有 4 项忽略。以 `cargo build --offline -p integration --bin integration --features warp/warp_lite` 构建 GUI 测试，修正三项用例的输入设置初始化后，最终 8 项通过，覆盖自动候选、接受补全、历史搜索、窗格和会话恢复、组词期间输入。

| 顺序 | 交付结果 | 开始条件 |
| --- | --- | --- |
| [P0](#p0) | 本地功能基线、可重现的构建和测试 | 从包含 `31aa01f82` 或等价改动的分支开始 |
| [P1](#p1) | 一套纯终端输入、补全和历史路径 | P0 已记录实际行为 |
| [P2](#p2) | Rex 风格的标签、分屏、会话切换和连续输出 | P1 的编辑与补全用例通过 |
| [P3](#p3) | 中英文一致的本地菜单、设置与快捷键 | P2 的操作和布局已确定 |
| [P4](#p4) | 本地恢复与旧数据迁移 | 已明确保留的设置和对象 |
| [P5](#p5) | 移除后台服务、订阅和专用实现 | 先完成相关消费者改造和 P4 恢复验证 |
| [P6](#p6) | 清除无用依赖、资源、构建开关和测试残留 | 按 P5 各模块逐批执行 |
| [P7](#p7) | 可长期自用的独立应用包 | 在干净构建和旧数据升级两条路径通过验收 |

## 1. 从提交记录判断进度

以 `personal/main` 的 `2e69a1d33` 为共同基线，到 `31aa01f82` 共 127 次提交，涉及 1,001 个文件，新增 3,528 行、删除 298,728 行。后续若直接从当前的 `personal/main` 开工，会漏掉这些修改。先用 `git merge-base --is-ancestor 31aa01f82 HEAD` 确认起点，若历史已压缩则核对等价改动。

[README 的里程碑](README.md) 和 [M1 功能清单](M1_FEATURE_INVENTORY.md) 反映早期范围。下面按提交和当前源码修正进度，已经删掉的页面无需重做一遍。

| 历史证据 | 已有成果 | 仍需处理 |
| --- | --- | --- |
| `0d11cfdf6`、`089fcafd4`、`30e5956c9`、`4eb707c53`、`2e69a1d33` | Metal 工具缺失时可运行时编译，首轮入口裁剪，修过菜单初始化崩溃，支持简中和英文 | 保留构建回退。清理菜单时同步验证 action 注册和语言切换 |
| `c69bef337`、`0f00aee37`、`2365a4faa` | Lite 直达本地终端，旧 Agent 默认值回落到本地标签，已有浅色、胶囊标签、连续输出、分屏标题 | 统一窗口层级、焦点、单窗格与分屏操作，处理旧偏好 |
| `f4de85f6e`、`4b77be4a2`、`bbd0793ed` | 本地历史建议已从网络预测中分离，删除联网命令建议，Enter 回到 Shell | 输入仍有 AI 分类、会话、附件和触发键分支。先保护本地候选和编辑行为 |
| `4b086fbe1`、`49d8a954e`、`95456c5f0`、`a513e58bf`、`ab11aef57`、`dbc6a2df0` | 已删 Drive 面板、引导、独立代码及笔记本窗格、差异窗格和多批设置、任务列表 UI | 查找菜单、搜索、旧布局、资源及共享类型里的消费者。保留项目树与终端输入编辑器 |
| `6b60e8e3c` | 已有移除窗口 Agent 筛选字段的迁移 | 同样检查历史库、窗口布局、偏好、快捷键的升级和回退 |
| `b4c22a29d`、`31aa01f82` | 为修复启动恢复了若干模型注册，部分在 Lite 下返回空状态或停止同步 | 先移除读取者和订阅者，再移除注册。直接跳过单例会重现启动崩溃 |

上次已打包并确认 Debug 进程启动。下列判断来自静态检查及已有应用包，不代表已实测离线、Release、交互或迁移。

## 2. 保留与删除的边界

| 范围 | 保留 | 移除或限制 |
| --- | --- | --- |
| 终端 | PTY、Shell 集成、提示符、ANSI、替代屏幕、滚动、链接、复制、查找、书签、命令退出状态 | 托管终端、共享会话、远程接管、上传命令块 |
| 智能补全 | 命令、别名、参数、路径、环境变量名、本地 Git 上下文、历史灰字与历史搜索 | 云预测、自然语言转命令、远程提示词、会话推荐。无需模型或 API key |
| 自由编辑 | **执行前**任意落点、选区、多行、撤销重做、多光标、Vim 键位、中文输入法、历史回填后再编辑 | 不改写已经执行的输出，不恢复此前删除的 IDE、Notebook 或代码评审窗格 |
| 本地工作区 | 多窗口、标签、分屏、缩放、恢复、启动目录、项目树、本地文件搜索、外部编辑器 | 账户、团队、订阅、Drive、云配置及同步。查找文件后可交给外部编辑器 |
| 外部程序 | 用户自行运行的 `ssh`、`vim`、`tmux`、`git`、`codex`、`claude` 等照常读写终端 | 不内置 Agent 编排、MCP 管理、BYOK、对话索引、远端服务器或 Rex 跨设备协议 |
| 应用 | 简中默认、英文切换、字体与快捷键、隐私保护、本地日志、手动安装 | 自动更新、遥测上报、崩溃上传、营销、反馈、教程、自动安装工具 |

**自用版取舍。** 延续 M2 的浅色和顶部标签作为默认外观。侧栏复用已有竖排标签，作为另一种视图。此次不增加深色主题工程、独立 TUI 新功能或公开分发流程。终端内运行的全屏程序与仓库的 `crates/warp_tui` 是两件事，前者必须正常，后者只在共享代码变化时检查兼容。

<a id="p0"></a>
## P0　先固定验证基线

- [ ] **P0.1 构建对照。** 记录提交号、系统、Shell、字体、显示缩放和实际启用的功能。确认 [OSS 入口](app/src/bin/oss.rs)、[Cargo 配置](app/Cargo.toml) 与 [运行脚本](script/run) 走 `warp-oss + gui,warp_lite`。记录首次可输入时间、空闲内存、包大小和依赖树，供 P6 比较。
- [ ] **P0.2 固定样本。** 准备全新配置、当前 Lite 配置、含旧 Agent/Drive 布局的脱敏副本。准备本地 Git 仓库，含两个分支、中文目录、带空格路径、同前缀文件和一个别名。使用干净的 zsh 及日常配置各走一次文末 L1–L8。原始用户库不参与破坏性测试。
- [x] **P0.3 固定画面。** 同一台 Mac、同一字号下，记录单窗格、四标签三窗格、竖排标签、补全弹层、设置搜索五张基准图。保留相同的命令和输出，便于 P2 只比较应用界面。记录已有失败，尤其是菜单启动、分屏恢复、切换语言和输入焦点。
- [x] **P0.4 补最小回归。** 先复用 [输入测试](app/src/terminal/input_tests.rs) 的 `test_tab_completion_with_multibyte_chars`、`test_tab_completion_with_cursor_movement`、`test_history_up_buffer_restoration`、`test_history_up_multiline` 和 [编辑器测试](app/src/editor/view/mod_tests.rs) 的 `test_undo_redo`。仅给缺失的 Lite 行为补用例，确认测试确实开启 `FeatureFlag::WarpLite`，避免仅靠二进制入口的初始化。

**通过条件**　同一份样本能重复触发补全、编辑、分屏、重启恢复。已记录哪些结果与目标不符，后续每批只重测受影响的部分。

<a id="p1"></a>
## P1　保住 Warp 输入体验，再拆掉 AI 路径

| 交互 | 实现起点 | 目标行为 |
| --- | --- | --- |
| 编辑与选区 | [EditorView](app/src/editor/view/mod.rs)、[warp_editor](crates/editor/)、[InputBufferModel](app/src/terminal/input/buffer_model.rs) | 只有一份可编辑文本。鼠标点到行中后可改词、跨行选择、粘贴、撤销。候选及灰字不进入实际缓冲区 |
| 本地补全 | [SessionContext](app/src/completer/mod.rs)、[warp_completer](crates/warp_completer/)、[候选列表](app/src/input_suggestions.rs) | 从当前窗格的工作目录、PATH、别名和命令签名生成候选。只替换光标处参数，保留引号、转义和右侧文本 |
| 历史与灰字 | [历史建议](app/src/terminal/input/history_autosuggestion.rs)、[历史模型](app/src/terminal/history.rs)、[命令搜索](app/src/search/command_search/view.rs) | 按前缀和目录匹配，沿用现有接受键。回填后可编辑，取消能还原草稿，不混入对话、工作流或其他窗格的过期候选 |
| 键盘与弹层 | [Input](app/src/terminal/input.rs)、[共用输入渲染](app/src/terminal/input/common.rs)、[弹层定位](app/src/terminal/input/inline_menu/positioning.rs) | 输入法组词优先，候选打开时按现有绑定选择或取消，随后才处理编辑和提交。全屏程序接管键鼠时按终端协议透传 |

- [ ] **P1.1 分开三种数据。** 分别验证 Tab 候选、行尾历史灰字和历史搜索。有候选时 Esc 只关闭当前层。切换目录、光标、标签或窗格后丢弃过期异步结果。候选生成器失败时仍可直接输入。检查会调用外部命令的生成器，默认候选不得触发远程查询。
- [x] **P1.2 缩短提交流程。** 从输入事件追到 Shell 写入，逐项拆除 `InputType::AI`、自然语言分类、`#` 搜索触发、Agent 斜杠命令、附件上传和对话切换。保留 Shell 注释、绝对路径、换行、粘贴保护、Ctrl+C 和历史草稿。图片单独粘贴不上传、不切模式，文件路径按 Shell 规则转义。
- [ ] **P1.3 收拢渲染。** 核查 `terminal/input/{classic,terminal,universal,agent}.rs` 的实际调用。保留本地输入模式共用的编辑与提示符逻辑，删除只服务 Agent 的工具条、模型选择、上下文和状态。删除 [旧测试](app/src/editor/view/mod_tests.rs) 中已失效的切换 Agent 预期，补上文本、光标、无提交的断言。
- [x] **P1.4 确定实际补全引擎。** [app/Cargo.toml](app/Cargo.toml) 仍有 `classic_completions`、`force_classic_completions` 和可选 `completions_v2`。按 Lite 实际运行路径验证命令签名和动态候选。单跑 v2 测试不能证明应用在使用 v2，不能按名称删除签名库或执行器。

**通过条件**　L2–L5 在断网下通过。输入字面文本、接受候选、送给 PTY 的命令可分别断言。每次明确提交只执行一次。

<a id="p2"></a>
## P2　按 Rex 的 Mac 界面改造工作区

以 [Rex 官网](https://www.superlogical.com/rex) 的产品画面为准。主要对照 [顶部标签与三窗格](https://www.superlogical.com/rex/hero-live/hero-window.webp?v=8)、[Mac 侧栏](https://www.superlogical.com/ScreenshotMac.webp)、[会话选择器](https://www.superlogical.com/videos/every-machine/poster-wide.webp?v=dbf23cad1e) 和 [单窗格全屏程序](https://www.superlogical.com/rex-twin/shots/k2w5nc-light.webp)。只参考窗口组织、密度、层级和反馈。图中 Claude Code、Vite、lazygit 的应用内容由各程序自己绘制。

### 默认窗口

```text
┌──────────────────────────────────────────────────────────────────┐
│ ● ● ●   项目 ▾    (终端 · src)    测试     日志      搜索  ⌘  ＋ │
│ ┌──────────────────────────────┐ ┌─────────────────────────────┐ │
│ │ zsh  ~/work/app    分屏 缩放 ×│ │ pnpm  ~/work/app            │ │
│ │                              │ │ 本地开发服务                │ │
│ │ ~/work/app  main › git status│ └─────────────────────────────┘ │
│ │ 命令输出                     │ ┌─────────────────────────────┐ │
│ │ ~/work/app  main › git ch▏   │ │ zsh  ~/work/app             │ │
│ │                   补全列表   │ │ 测试输出                    │ │
│ └──────────────────────────────┘ └─────────────────────────────┘ │
└──────────────────────────────────────────────────────────────────┘
```

示意图只约定层级。下表尺寸为建议的 macOS 逻辑点起始值，需用 P0 截图校准。终端文字和行高遵守用户设置。

| 区域 | 从当前实现到目标 | 验收细节 |
| --- | --- | --- |
| 窗口与顶栏 | [workspace/view.rs](app/src/workspace/view.rs)、[tab.rs](app/src/tab.rs)。浅灰中性底，原生红绿灯、本地会话选择、横向标签和操作区共用一行，高约 40–44 pt | 窗口有可拖动空白。标题只出现一次。当前标签为白色胶囊，其他标签弱化底色，悬停显示关闭或更多。保留重排和跨窗拖动 |
| 会话选择与侧栏 | 复用 [竖排标签](app/src/workspace/view/vertical_tabs.rs)、[分组](app/src/workspace/view/tab_grouping.rs) 与现有标签模型。横排时点固定的叠层图标可筛选本地标签、切换或新建；竖排时用约 200–240 pt 的可调栏替代横排列表 | 以本机窗口或项目分组，行内展示程序、短路径和活动状态。选中行有浅底。无项目则显示当前目录。会话栏和文件树共用左侧空间，避免并排两列常驻 |
| 窗格 | [pane_group/tree.rs](app/src/pane_group/tree.rs)、[pane_impl.rs](app/src/terminal/view/pane_impl.rs)。白色内容面，外边距和间距 6–8 pt，圆角 8–10 pt，细描边。单窗格也有紧凑标题，标题高约 26–30 pt | 左侧程序名和弱化路径，右侧左右拆分、上下拆分、放大还原、关闭。当前或悬停窗格显示操作，位置不跳动。非活动窗格降对比但文字可读，拖动分隔条命中范围不缩小 |
| 连续输出 | [TerminalSpacing](app/src/settings/mod.rs)、[命令块绘制](app/src/terminal/block_list_element.rs)、[输入渲染](app/src/terminal/input/terminal.rs)。减少命令之间的空行，提示符与输出同列，默认不显示逐块卡片和常驻输入工具条 | 块模型保留。局部选中、整块复制、失败状态、块内查找仍可辨认。当前 Lite 的选中边框宽度为零，需验证背景高亮足够清晰 |
| 补全与弹出层 | [inline_menu](app/src/terminal/input/inline_menu/) 和现有 WarpUI 菜单。候选跟随输入，在上下空间不足时换向或限高，主文本、参数说明、选中态有层级 | 不跨窗格遮住其他输入，不盖住当前行和输入法候选。小窗优先缩短路径，再收起低频操作，最后折叠侧栏 |

- [x] **P2.1 先做顶部和单窗格。** 在现有 `Appearance` 与主题颜色上统一间距、圆角和焦点，复用按钮主题和持久化的 `MouseStateHandle`。不要全局改按钮或改写 ANSI 配色。窗口控件用系统字体，终端保留等宽字体。
- [x] **P2.2 再做分屏和连续输出。** 复用分屏、放大、还原、关闭 action。保留当前输入位置偏好，默认让提示符紧跟输出。核对像素到行列的换算、滚动锚点、选择坐标、PTY 尺寸和全屏应用边缘字符。渲染标题时复用已有状态，避免重复获取 `TerminalModel` 锁。
- [x] **P2.3 接入本地会话切换。** 一个条目对应一个实际标签，切换后恢复其上次聚焦的窗格和草稿。支持方向键、Enter、Esc 和已有数字快捷键。状态只取自本地命令开始、退出码或明确的事件，未知时留空。不要通过扫描输出猜测程序是否在等用户。
- [ ] **P2.4 截图验收。** 在 1440×900 和 960×640 逻辑尺寸对照四张参考图。覆盖 1 个及 10 个标签、长中文路径、三窗格、悬停、非焦点、放大还原、全屏程序和字体放大。检查边缘对齐、焦点归属、文字截断、图标可点击和键盘可达，再回跑 L2、L3、L5、L6。

<a id="p3"></a>
## P3　收口所有入口和中文界面

- [x] **P3.1 原生菜单。** [Lite 菜单](app/src/app_menus.rs) 仅构建本地操作。已清理对应注册、描述、默认快捷键和多余分隔线，冷启动及中英文菜单重建回归通过。
- [x] **P3.2 封闭旁路。** 已检查本地菜单、Dock、命令面板、URI 和配置导入。移除旧 Drive 到项目树的跳转，阻止对话侧栏和云端窗格入口。底层模块删除与依赖清理仍按 P5、P6 推进。
- [x] **P3.3 只保留有效设置。** [SettingsSection](app/src/settings_view/mod.rs) 已缩为外观、功能、快捷键、隐私、关于。逐行核查会话历史、第三方 Agent 标题、云同步、上传等残项。静态移除的控件不再创建，动态项用 `should_render`。同步清理搜索词、widget 深链、命令面板开关和上下文标志。隐私页保留本地历史与敏感内容保护。
- [x] **P3.4 修正持久化矛盾。** Lite 固定浅色显示，保留原主题偏好。命令块分隔线仅在未设置时默认关闭。竖排标签按当前开关和窗口快照恢复，见第十轮。
- [x] **P3.5 补齐简中和英文。** 沿用 [localization.rs](app/src/localization.rs) 的语言切换和原文回退。覆盖菜单、提示、弹层、设置、空结果、错误和关闭确认。清除已删除的翻译键。设置按行提供中英文搜索词，搜索“分屏”“补全”及对应英文时只返回相关项，清空可还原。命令、路径、输出和快捷键保持原文。

**通过条件**　全新和旧配置都能打开全部本地设置。逐一验证菜单、命令面板、快捷键、深链和恢复入口，无孤立标题、空分组、无效按钮、错误跳转或隐形快捷键。

<a id="p4"></a>
## P4　先迁移个人数据，再拆服务

- [x] **P4.1 列出读写关系。** 见[数据清单与验证](docs/warp-lite/p4-1.md)。 从 [启动逻辑](app/src/lib.rs)、[持久化层](crates/persistence/) 和设置初始化追踪数据库、TOML、平台偏好、钥匙串及窗口恢复键。区分账户标识、历史、书签、快捷键、会话布局、已删除功能专属数据。确认改为无账户后旧历史仍能找到。
- [x] **P4.2 兼容旧布局。** 保留正常窗格、顺序、当前目录、分屏比例和选中项。旧 Agent、Drive、Notebook 等无法恢复的节点单独跳过，折叠空分支。整窗为空时创建一个本地 Shell。只恢复已有能力支持的状态，不能自动重跑历史命令或承诺恢复已退出的进程。
- [x] **P4.3 迁移与回退。** 见[备份、导出和回退说明](docs/warp-lite/p4-3.md)。 比照 [已有迁移](crates/persistence/migrations/2026-12-10-003000_drop_agent_management_filters/) 新增向前迁移，更新 Diesel schema、读写模型与测试，保留已发布迁移历史。迁移前备份副本，失败时保留原库并提供本地错误提示。未同步笔记、工作流等用户内容先保留可导出的副本，不能当缓存静默删除。
- [x] **P4.4 验证。** 见[双启动与回退验收](docs/warp-lite/p4-4.md)。 对新库、当前 Lite 库、旧混合布局、损坏配置各启动两次。核对历史数量、路径、键位、语言、布局。书签只在同一会话内验证标记、定位和取消。第二次无重复导入或回写，旧账户凭据不再被读取或刷新。用备份验证可回退。

<a id="p5"></a>
## P5　按依赖方向删除后台实现

**每一批都执行同一个顺序。** 搜索构造、读取、订阅和退出回调 → 将仍需的本地能力移到已有本地模型 → 移除消费者和事件 → 删除注册、任务、客户端与专属类型 → 检查依赖和打包产物。每批结束都要冷启动、打开新窗格、恢复旧窗口并退出。空模型、恒假分支和空回调只能作为迁移中的临时状态。

- [x] **P5.1 更新、推广、上报。** [启动与退出](app/src/lib.rs)、[服务请求](app/src/server/server_api.rs)、[遥测开关](crates/warp_core/src/telemetry.rs)。去掉工作区订阅、启动事件、退出 flush、更新状态和上传路径，保留本地错误日志与崩溃恢复。
  - 验收时确认不请求公告、推荐、实验、更新或遥测。退出不等待上传。
- [x] **P5.2 Agent 与 MCP。** 从输入、窗格标题、标签、搜索、恢复和项目树解除会话依赖，再拆 [AI 模块](app/src/ai/) 的对话、文档、编排、云环境、MCP 文件监听、模板迁移和进程管理。
  - 验收时确认没有 Agent 占位模型、MCP 配置扫描或自动拉起的工具进程。直接运行 CLI 仍正常。
- [x] **P5.3 Drive 与共享。** 检查 [Drive](app/src/drive/)、[云对象更新](app/src/server/cloud_objects/update_manager.rs)、[同步队列](app/src/server/sync_queue.rs) 和共享会话。先拆工作流别名、历史、退出保护对云对象的依赖，再移除队列、事件监听、持久化写入和重试。
  - 验收时确认关窗、退出、断网重连均不恢复同步，不因虚构的未同步对象阻塞退出。
- [x] **P5.4 认证、团队、服务端。** [启动路径](app/src/lib.rs) 已停用认证、团队策略、凭据刷新和生产服务，保留本地通信。共享类型和构建依赖归 P6。
  - 验收时确认新机无登录引导，旧机不读凭据。无多余监听端口，保留必要本地通信。

重点复查 `CloudEnvironmentCatalog`、`AIDocumentModel`、`AgentConversationsModel`、`CloudModel`、`UpdateManager` 和 `SyncQueue`。区分 `app/src/server/sync_queue.rs` 与 `warp_core::sync_queue::SyncQueue<SyncTask>`，它们有不同注册条件。不要用批量删除 `add_singleton_model` 的方式试错。

**网络验收分两轮。** 先断网验证可用性，再在联网且无用户联网命令的环境核对请求。OSS 已移除生产服务配置，仍需核对共享代码及子进程的实际行为。用受控 Shell 排除启动脚本干扰，分别记录应用、自动启动的子进程和用户主动运行的程序。覆盖首次启动、恢复、补全、设置、空闲 10 分钟、睡眠唤醒、重连和退出。检查 DNS、HTTP、WebSocket、失败重试及定时任务，对超过观察期的任务用测试触发。应用及其自动任务的非本地请求和尝试均须为零。

<a id="p6"></a>
## P6　清到源码、依赖树和应用包

- [ ] **P6.1 源码。** 使用 `rg` 从已删功能的 action、事件、类型名、设置键和 URI 反查。清理无调用模块、空实现、只剩测试的桩、遗留翻译、过期注释和为绕过检查添加的 lint 豁免。检查 [notebooks](app/src/notebooks/) 和 [code](app/src/code/) 中仍被输入、富文本、项目树使用的部分，先拆出共享逻辑再删专用代码。
- [ ] **P6.2 依赖。** [app/Cargo.toml](app/Cargo.toml) 已定义 Lite 本地特性，依赖对比见第二十一至二十七轮。继续按消费者拆分 `ai`、`cloud_object_*`、`warp_server_*` 和托管密钥，核对工作区成员、构建脚本及 Cargo.lock。保留本地补全签名、Shell 集成和运行时 Metal 回退。
- [ ] **P6.3 资源。** 新 Debug 包的 `Contents/Resources/bundled` 已为空，`skills` 和 `mcp_skills` 不再打入。继续从嵌入清单核查引导素材、模型权重、旧图标、模板、框架及 CLI 包装脚本。用新输出目录重新打包，不能只手动清理旧包。
- [ ] **P6.4 共享目标。** 核对 `crates/warp_tui`、集成测试和其他二进制的依赖。仓库内确有其他目标使用的代码应归属使用方并退出 Lite 构建图；全仓无消费者的实现、crate、测试夹具和资源直接删除。旧数据解码仅保留必要字段及兼容测试，不能为读取旧字段保留整套服务。
- [ ] **P6.5 对账。** 每个删除项记录“名称｜原消费者｜剩余引用及原因｜依赖路径｜包内文件｜运行证据”。完成时无未解释引用，无 Lite 专属死分支，无已移除服务的可执行实现、专属依赖和资源。旧迁移、迁移测试、共享协议及历史文档的合法命中逐项注明，不用全仓关键词数量代替验收。

<a id="p7"></a>
## P7　完成自用安装与维护

- [ ] **P7.1 修正打包差异。** [script/macos/bundle](script/macos/bundle) 已修正 OSS GUI 的 Lite 和分类器特性。检查 TUI 打包中残留的 `voice_input`。区分优化构建 `--release` 和正式包特性 `release_bundle`，两者分别验证。
- [x] **P7.2 统一应用身份。** macOS 已改用 Warp Lite、`dev.warp.WarpLite` 和 `warplite`，旧数据由脚本导入，见第二十八轮。
- [x] **P7.3 实测最终产物。** 本机临时签名后检查 `.app`，从最终签名且资源齐全的应用制作 DMG。挂载后核对应用标识、签名和资源清单，从 `/Applications/Warp Lite.app` 启动，并与旧 WarpOss 同时运行。自用阶段不上传、不公证、不公开发布。
- [x] **P7.4 同步维护说明。** README 已更新分支、构建、功能状态、上游基线、当前提交、已知限制和恢复方法。以后合入上游改动时重点检查默认特性、菜单、后台任务和打包资源是否重新引入已删功能。

## 3. 最终验收清单

| 编号 | 可重复操作 | 合格结果 |
| --- | --- | --- |
| L1 启动 | 无账户、空数据首次启动，再从旧配置启动。新建窗口、标签和分屏 | 直接出现可输入的本地 Shell，无空白页、登录、引导、崩溃或卡死 |
| L2 补全 | 在样本仓库输入 `git che`、`git checkout `、`cd 中文`，再在 `cat  后缀` 中间补带空格文件名。切到另一目录重复 | 本地上下文正确，候选可选可取消，字符转义正确，右侧文本保留，不主动执行或联网 |
| L3 编辑 | 鼠标移到行中，中文组词时按 Enter，跨行选取、粘贴、撤销重做，切换窗格再返回 | 组词确认不执行命令，未提交文本和光标仍在，撤销不误改历史，执行一次只生成一个命令块 |
| L4 历史与块 | 输入部分旧命令，接受灰字或浏览历史后取消，再回填修改。运行一个成功和一个失败命令，搜索、选块、复制 | 草稿可恢复，历史无 AI 条目，退出状态可辨，复制内容准确，连续排版不丢块边界 |
| L5 终端兼容 | 在分屏打开 Vim、less 或 tmux，拖动边界、缩放、滚动、退出，测试 Ctrl+C | 键鼠传递正确，无补全抢键，网格和光标对齐，退出后原会话可继续编辑 |
| L6 工作区 | 四标签、左一右二分屏。切换横竖布局、跨窗拖动、最大化还原、重启。搜索中文文件并用外部编辑器打开 | 聚焦、路径和布局正确，不自动重新执行命令，无多余会话栏和空编辑窗格 |
| L7 本地化 | 切换简中与英文，搜索设置、命令面板，调用旧快捷键和深链，重启 | 切换即时生效，保留偏好，旧入口不可达，命令与用户内容不被翻译 |
| L8 离线与清理 | 完成 P5 两轮网络检查、P6 引用与包清单对账，核验安装副本和源包 | 无后台外连尝试、无废弃资源、无未解释依赖，日常终端和用户主动启动的程序仍可用 |

### 后续执行时的检查命令

按变更范围选择。命令基于当前目录结构，随模块和产物改名同步更新。测试筛选需确认实际命中了用例。

```bash
# P0 / P1 · Lite 应用与本地编辑、补全
cargo check -p warp --bin warp-oss --no-default-features --features gui,warp_lite
cargo nextest run -p warp --lib --no-default-features --features gui,warp_lite \
  -E 'test(test_tab_completion) | test(test_history_up) | test(test_find_autosuggestion) | test(test_undo_redo)'
cargo nextest run -p warp_editor -p warp_completer

# P3 / P4 · 设置、恢复和数据迁移
cargo nextest run -p warp --lib --no-default-features --features gui,warp_lite \
  -E 'test(settings_view) | test(restoration)'
cargo nextest run -p persistence

# P5 / P6 · 搜索只是起点，还需追踪每个命中的消费者
rg -n 'AISearch|SearchDrive|OpenMCPServerCollection|AgentConversationsModel|CloudEnvironmentCatalog' app/src
./script/test_warp_lite_dependencies
cargo tree -p warp --no-default-features --features gui,warp_lite -e normal,build
cargo check --workspace --all-targets
git diff --check

# P7 · 先验证正式脚本参数，再核对本地构建产物
./script/macos/bundle --channel oss --artifact app --arch aarch64 --check-only
WARP_BIN_NAME=warp-oss WARP_CHANNEL=oss FEATURES=gui,warp_lite ./script/macos/run --dont-open
codesign --verify --deep --strict "target/debug/bundle/osx/Warp Lite.app"
find "target/debug/bundle/osx/Warp Lite.app/Contents/Resources" -type f | sort
```

如果修改了共享框架或打算合入主线，按仓库要求执行对应的格式、Clippy 和 presubmit 检查。最后以安装副本跑完 L1–L8，记录构建号、变更前后数据、测试结果和剩余问题。任何一项仍依赖隐藏入口、空服务或未经验证的迁移，都不能把该项标记为完成。
