# Warp Lite 自用版剩余开发计划

**基线**　2026-12-12 · `cursor/warp-lite-0582` · `31aa01f82` · macOS Apple Silicon · `warp-oss`

目标是打开应用就能在本地工作。窗口布局参考 Rex 的 Mac 客户端，输入、补全、命令块和历史沿用 Warp。断网、没有账户、只有本机 Shell 时，这些功能都要完整可用。

**当前进度（2026-12-12，工作区未提交）**　P0 已有可复测的本地样本，P1 已接通纯 Shell 输入路径。已归档 P0.3 五张基准图，P1.1 已限制外部候选命令。P2.1 和 P2.2 已完成主要实现。下一步进入 P2.3，补本地会话切换。系统拼音选词、大字号和全屏边缘仍需实测。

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
| 窗口与顶栏 | [workspace/view.rs](app/src/workspace/view.rs)、[tab.rs](app/src/tab.rs)。浅灰中性底，原生红绿灯、当前项目选择、横向标签和操作区共用一行，高约 40–44 pt | 窗口有可拖动空白。标题只出现一次。当前标签为白色胶囊，其他标签弱化底色，悬停显示关闭或更多。保留重排和跨窗拖动 |
| 会话选择与侧栏 | 复用 [竖排标签](app/src/workspace/view/vertical_tabs.rs)、[分组](app/src/workspace/view/tab_grouping.rs) 与现有标签模型。横排时点项目名可筛选本地标签、切换或新建；竖排时用约 200–240 pt 的可调栏替代横排列表 | 以本机窗口或项目分组，行内展示程序、短路径和活动状态。选中行有浅底。无项目则显示当前目录。会话栏和文件树共用左侧空间，避免并排两列常驻 |
| 窗格 | [pane_group/tree.rs](app/src/pane_group/tree.rs)、[pane_impl.rs](app/src/terminal/view/pane_impl.rs)。白色内容面，外边距和间距 6–8 pt，圆角 8–10 pt，细描边。单窗格也有紧凑标题，标题高约 26–30 pt | 左侧程序名和弱化路径，右侧左右拆分、上下拆分、放大还原、关闭。当前或悬停窗格显示操作，位置不跳动。非活动窗格降对比但文字可读，拖动分隔条命中范围不缩小 |
| 连续输出 | [TerminalSpacing](app/src/settings/mod.rs)、[命令块绘制](app/src/terminal/block_list_element.rs)、[输入渲染](app/src/terminal/input/terminal.rs)。减少命令之间的空行，提示符与输出同列，默认不显示逐块卡片和常驻输入工具条 | 块模型保留。局部选中、整块复制、失败状态、块内查找仍可辨认。当前 Lite 的选中边框宽度为零，需验证背景高亮足够清晰 |
| 补全与弹出层 | [inline_menu](app/src/terminal/input/inline_menu/) 和现有 WarpUI 菜单。候选跟随输入，在上下空间不足时换向或限高，主文本、参数说明、选中态有层级 | 不跨窗格遮住其他输入，不盖住当前行和输入法候选。小窗优先缩短路径，再收起低频操作，最后折叠侧栏 |

- [x] **P2.1 先做顶部和单窗格。** 在现有 `Appearance` 与主题颜色上统一间距、圆角和焦点，复用按钮主题和持久化的 `MouseStateHandle`。不要全局改按钮或改写 ANSI 配色。窗口控件用系统字体，终端保留等宽字体。
- [x] **P2.2 再做分屏和连续输出。** 复用分屏、放大、还原、关闭 action。保留当前输入位置偏好，默认让提示符紧跟输出。核对像素到行列的换算、滚动锚点、选择坐标、PTY 尺寸和全屏应用边缘字符。渲染标题时复用已有状态，避免重复获取 `TerminalModel` 锁。
- [ ] **P2.3 接入本地会话切换。** 一个条目对应一个实际标签，切换后恢复其上次聚焦的窗格和草稿。支持方向键、Enter、Esc 和已有数字快捷键。状态只取自本地命令开始、退出码或明确的事件，未知时留空。不要通过扫描输出猜测程序是否在等用户。
- [ ] **P2.4 截图验收。** 在 1440×900 和 960×640 逻辑尺寸对照四张参考图。覆盖 1 个及 10 个标签、长中文路径、三窗格、悬停、非焦点、放大还原、全屏程序和字体放大。检查边缘对齐、焦点归属、文字截断、图标可点击和键盘可达，再回跑 L2、L3、L5、L6。

<a id="p3"></a>
## P3　收口所有入口和中文界面

- [ ] **P3.1 原生菜单优先。** [app_menus.rs](app/src/app_menus.rs) 的 `menu_bar` 仍构造 `make_new_ai_menu`、`make_new_drive_menu`，并引用 `AISearch`、`SearchDrive`、`OpenMCPServerCollection`、分享等 action。逐项移走非本地操作，再删注册、描述、快捷键和分隔线。测试冷启动和切换语言时的菜单重建，防止缺少 action 名称导致断言失败。
- [ ] **P3.2 封闭旁路。** 检查 [工作区绑定](app/src/workspace/mod.rs)、[CustomAction](app/src/util/bindings.rs)、右键、Dock、命令面板、[URI](app/src/uri/mod.rs)、启动配置和快捷键导入。清掉 `compute_left_panel_views` 内的会话列表、竖排标签的云对象和对话状态、旧 Drive 跳转。旧链接不启动服务，也不误开项目树。
- [ ] **P3.3 只保留有效设置。** [SettingsSection](app/src/settings_view/mod.rs) 已缩为外观、功能、快捷键、隐私、关于。逐行核查会话历史、第三方 Agent 标题、云同步、上传等残项。静态移除的控件不再创建，动态项用 `should_render`。同步清理搜索词、widget 深链、命令面板开关和上下文标志。隐私页保留本地历史与敏感内容保护。
- [ ] **P3.4 修正持久化矛盾。** [settings/init.rs](app/src/settings/init.rs) 调用 [apply_first_run_defaults_if_needed](app/src/warp_lite.rs)，函数内部未检查是否首次启动，且会重写主题和块分隔线。浅色按当前 Lite 约束统一处理。块分隔线既然有开关，就只在没有偏好时默认关闭，重启后尊重选择。核实竖排标签开关和恢复行为一致。
- [ ] **P3.5 补齐简中和英文。** 沿用 [localization.rs](app/src/localization.rs) 的语言切换和原文回退。覆盖菜单、提示、弹层、设置、空结果、错误和关闭确认。清除已删除的翻译键。设置按行提供中英文搜索词，搜索“分屏”“补全”及对应英文时只返回相关项，清空可还原。命令、路径、输出和快捷键保持原文。

**通过条件**　全新和旧配置都能打开全部本地设置。逐一验证菜单、命令面板、快捷键、深链和恢复入口，无孤立标题、空分组、无效按钮、错误跳转或隐形快捷键。

<a id="p4"></a>
## P4　先迁移个人数据，再拆服务

- [ ] **P4.1 列出读写关系。** 从 [启动逻辑](app/src/lib.rs)、[持久化层](crates/persistence/) 和设置初始化追踪数据库、TOML、平台偏好、钥匙串及窗口恢复键。区分账户标识、历史、书签、快捷键、会话布局、已删除功能专属数据。确认改为无账户后旧历史仍能找到。
- [ ] **P4.2 兼容旧布局。** 保留正常窗格、顺序、当前目录、分屏比例和选中项。旧 Agent、Drive、Notebook 等无法恢复的节点单独跳过，折叠空分支。整窗为空时创建一个本地 Shell。只恢复已有能力支持的状态，不能自动重跑历史命令或承诺恢复已退出的进程。
- [ ] **P4.3 迁移与回退。** 比照 [已有迁移](crates/persistence/migrations/2026-12-10-003000_drop_agent_management_filters/) 新增向前迁移，更新 Diesel schema、读写模型与测试，保留已发布迁移历史。迁移前备份副本，失败时保留原库并提供本地错误提示。未同步笔记、工作流等用户内容先保留可导出的副本，不能当缓存静默删除。
- [ ] **P4.4 验证。** 对新库、当前 Lite 库、旧混合布局、损坏配置各启动两次。核对历史和书签数量、路径、键位、语言、布局。第二次无重复导入或回写，旧账户凭据不再被读取或刷新。用备份验证可回退。

<a id="p5"></a>
## P5　按依赖方向删除后台实现

**每一批都执行同一个顺序。** 搜索构造、读取、订阅和退出回调 → 将仍需的本地能力移到已有本地模型 → 移除消费者和事件 → 删除注册、任务、客户端与专属类型 → 检查依赖和打包产物。每批结束都要冷启动、打开新窗格、恢复旧窗口并退出。空模型、恒假分支和空回调只能作为迁移中的临时状态。

- [ ] **P5.1 更新、推广、上报。** [changelog_model.rs](app/src/changelog_model.rs)、[referral_theme_status.rs](app/src/referral_theme_status.rs)、[telemetry](app/src/server/telemetry/)。去掉工作区订阅、启动事件、退出 flush、更新状态和上传路径，保留本地错误日志与崩溃恢复。
  - 验收时确认不请求公告、推荐、实验、更新或遥测。退出不等待上传。
- [ ] **P5.2 Agent 与 MCP。** 从输入、窗格标题、标签、搜索、恢复和项目树解除会话依赖，再拆 [AI 模块](app/src/ai/) 的对话、文档、编排、云环境、MCP 文件监听、模板迁移和进程管理。
  - 验收时确认没有 Agent 占位模型、MCP 配置扫描或自动拉起的工具进程。直接运行 CLI 仍正常。
- [ ] **P5.3 Drive 与共享。** 检查 [Drive](app/src/drive/)、[云对象更新](app/src/server/cloud_objects/update_manager.rs)、[同步队列](app/src/server/sync_queue.rs) 和共享会话。先拆工作流别名、历史、退出保护对云对象的依赖，再移除队列、事件监听、持久化写入和重试。
  - 验收时确认关窗、退出、断网重连均不恢复同步，不因虚构的未同步对象阻塞退出。
- [ ] **P5.4 认证、团队、服务端。** [lib.rs](app/src/lib.rs) 仍创建 Auth、Server API 及多种客户端。最后移除账户状态、团队策略、凭据刷新、生产服务配置和只服务这些路径的 RPC。核查本地 HTTP、IPC 和命令行控制端的真实调用方。
  - 验收时确认新机无登录引导，旧机不读凭据。无多余监听端口，保留必要本地通信。

重点复查 `CloudEnvironmentCatalog`、`AIDocumentModel`、`AgentConversationsModel`、`CloudModel`、`UpdateManager` 和 `SyncQueue`。区分 `app/src/server/sync_queue.rs` 与 `warp_core::sync_queue::SyncQueue<SyncTask>`，它们有不同注册条件。不要用批量删除 `add_singleton_model` 的方式试错。

**网络验收分两轮。** 先断网验证可用性，再在联网且无用户联网命令的环境核对请求。OSS 入口中遥测、崩溃、更新配置为 `None`，但仍有生产服务配置和采集代码，仅凭配置无法判定是否外连。用受控 Shell 排除启动脚本干扰，分别记录应用、自动启动的子进程和用户主动运行的程序。覆盖首次启动、恢复、补全、设置、空闲 10 分钟、睡眠唤醒、重连和退出。检查 DNS、HTTP、WebSocket、失败重试及定时任务，对超过观察期的任务用测试触发。应用及其自动任务的非本地请求和尝试均须为零。

<a id="p6"></a>
## P6　清到源码、依赖树和应用包

- [ ] **P6.1 源码。** 使用 `rg` 从已删功能的 action、事件、类型名、设置键和 URI 反查。清理无调用模块、空实现、只剩测试的桩、遗留翻译、过期注释和为绕过检查添加的 lint 豁免。检查 [notebooks](app/src/notebooks/) 和 [code](app/src/code/) 中仍被输入、富文本、项目树使用的部分，先拆出共享逻辑再删专用代码。
- [ ] **P6.2 依赖。** [app/Cargo.toml](app/Cargo.toml) 的默认特性仍含 Agent、云端会话等，`warp_lite` 本身为空特性。逐批对照正常依赖和构建依赖，追到 `ai`、`cloud_object_*`、`warp_server_*`、`warp_multi_agent_client` 等直接或间接来源。同步处理 [build.rs](app/build.rs) 注入的调试特性、工作区成员、构建脚本及 Cargo.lock。保留本地补全签名、Shell 集成和运行时 Metal 回退。
- [ ] **P6.3 资源。** 已有 Debug 包的 `Contents/Resources/bundled` 内可见 `skills/claude-api`、`skills/oz-platform`、`skills/add-mcp-server` 和 `mcp_skills/figma`。从 [资源准备脚本](script/prepare_bundled_resources) 和嵌入清单去掉来源，核查引导素材、模型权重、旧图标、模板、框架及 CLI 包装脚本。用新输出目录重新打包，不能只手动清理旧包。
- [ ] **P6.4 共享目标。** 核对 `crates/warp_tui`、集成测试和其他二进制的依赖。仓库内确有其他目标使用的代码应归属使用方并退出 Lite 构建图；全仓无消费者的实现、crate、测试夹具和资源直接删除。旧数据解码仅保留必要字段及兼容测试，不能为读取旧字段保留整套服务。
- [ ] **P6.5 对账。** 每个删除项记录“名称｜原消费者｜剩余引用及原因｜依赖路径｜包内文件｜运行证据”。完成时无未解释引用，无 Lite 专属死分支，无已移除服务的可执行实现、专属依赖和资源。旧迁移、迁移测试、共享协议及历史文档的合法命中逐项注明，不用全仓关键词数量代替验收。

<a id="p7"></a>
## P7　完成自用安装与维护

- [ ] **P7.1 修正打包差异。** [script/macos/bundle](script/macos/bundle) 的 OSS 分支把特性重置为 `release_bundle,extern_plist`，后续 GUI 添加 `gui` 和分类器，未见必需的 `warp_lite`。先修正最终参数并核对分类器是否仍有消费者。检查 TUI 打包中残留的 `voice_input`。区分优化构建 `--release` 和正式包特性 `release_bundle`，两者分别验证。
- [ ] **P7.2 统一应用身份。** 延续 README 的自用名 Warp Lite。当前仍为 `WarpOss`、`dev.warp.WarpOss`、`warposs`。先确定独立标识和旧数据导入规则，再同步 OSS 入口、Cargo bundle、内嵌及外部 plist、脚本、日志目录、偏好域、数据库路径、URL scheme 和单实例标识。不得覆盖官方 Warp 或已有 OSS 数据。
- [ ] **P7.3 实测最终产物。** 本机签名后检查 `.app`，从最终签名且资源齐全的应用制作 DMG。挂载后再核对应用标识、签名和资源清单，从安装副本启动，验证与其他 Warp 版本并存、升级和回退。自用阶段不上传、不公证、不公开发布。
- [ ] **P7.4 同步维护说明。** 更新 README 中过时的分支、构建和功能状态，标注上游基线、当前提交、已知限制和恢复方法。以后合入上游改动时重点检查默认特性、菜单、后台任务和打包资源是否重新引入已删功能。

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
cargo check -p warp --bin warp-oss --features gui,warp_lite
cargo nextest run -p warp --lib --features gui,warp_lite \
  -E 'test(test_tab_completion) | test(test_history_up) | test(test_find_autosuggestion) | test(test_undo_redo)'
cargo nextest run -p warp_editor -p warp_completer

# P3 / P4 · 设置、恢复和数据迁移
cargo nextest run -p warp --lib --features gui,warp_lite \
  -E 'test(settings_view) | test(restoration)'
cargo nextest run -p persistence

# P5 / P6 · 搜索只是起点，还需追踪每个命中的消费者
rg -n 'AISearch|SearchDrive|OpenMCPServerCollection|AgentConversationsModel|CloudEnvironmentCatalog' app/src
cargo tree -p warp --features gui,warp_lite -e normal,build
cargo check --workspace --all-targets
git diff --check

# P7 · 先验证正式脚本参数，再核对本地构建产物
./script/macos/bundle --channel oss --artifact app --arch aarch64 --check-only
WARP_BIN_NAME=warp-oss WARP_CHANNEL=oss FEATURES=gui,warp_lite ./script/macos/run --dont-open
codesign --verify --deep --strict target/debug/bundle/osx/WarpOss.app
find target/debug/bundle/osx/WarpOss.app/Contents/Resources -type f | sort
```

如果修改了共享框架或打算合入主线，按仓库要求执行对应的格式、Clippy 和 presubmit 检查。最后以安装副本跑完 L1–L8，记录构建号、变更前后数据、测试结果和剩余问题。任何一项仍依赖隐藏入口、空服务或未经验证的迁移，都不能把该项标记为完成。
