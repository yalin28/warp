# Warp Lite 自用版开发与验收

**范围**　macOS Apple Silicon 上的 `warp-oss`。打开即用本地 Shell，保留 Warp 的编辑、补全、历史和命令块。窗口组织和操作反馈参考 [Rex](https://www.superlogical.com/rex)、[Mac 操作](https://www.superlogical.com/rex/docs/reference/mac-actions)与[界面设置](https://www.superlogical.com/rex/docs/reference/mac-settings)。用户主动运行的 SSH、Git、Codex、Claude Code 等照常工作。应用不接入账户、云同步、Agent 编排、远端扩展或自动更新。独立 TUI、其他平台和公开发行不在本轮范围内。

**对照基线**　`26964bdb9`，安装包 `20261223.144922`。正式应用 299.40 MiB，主程序 293.31 MiB，其中可匹配的引导 PNG 占 39.74 MiB。macOS 本机 Cargo 正常与构建依赖按包名和版本去重，完整 GUI 938 个，Lite 开发版与正式包均为 823 个。包体按文件字节统计，依赖数不代表运行性能。

已有免登录启动、本地工作区、双语设置、[数据清单](docs/warp-lite/p4-1.md)、[备份回退](docs/warp-lite/p4-3.md)和[旧库双启动](docs/warp-lite/p4-4.md)记录。历史截图见[初始界面](docs/warp-lite/baseline/)、[双尺寸工作区](docs/warp-lite/p2-4/)及[中文设置](docs/warp-lite/p3-5/)。下面只跟踪本轮工作，代码验证与正式包实测分别记账。

**下一步**　按用户确认暂缓整机睡眠和网络切换，P0.4 保留部分通过。P1.5 待实机拼音选词。P2 还需测正式包的输入和拖动耗时，并按[本轮记录](#本轮记录)拆分仍有调用方的共享依赖。

## P0　关闭后台外联，移除废弃资源

| 编号 | 状态 | 开发任务 | 验收标准 |
| --- | --- | --- | --- |
| P0.1 | 已验证 | 阻止旧提示符和页脚启动 GitHub 查询 | 自定义提示符带 PR、默认提示符和旧配置恢复均不创建 GitHub 订阅或启动定时 `gh`。本地分支、差异和用户主动执行的命令可用，保留原偏好。 |
| P0.2 | 已验证 | 隔离 SSH 扩展 | Lite 开发版和正式版均不注入 SSH 包装、不探测或安装远端程序。旧的自动安装偏好无效，普通版原行为和正式包的跨窗拖动保留。 |
| P0.3 | 已验证 | 从构建源头排除引导、营销和推广素材 | 重新构建正式包，核对签名、包内文件与主程序嵌入字节，废弃图片和技能均为零。保留本地界面与 Shell 所需资源，普通版仍能加载自身素材。记录同口径体积。 |
| P0.4 | 部分通过 | 核对正式包离线行为与运行资源 | 按下文网络矩阵记录两轮结果。空配置和旧配置均可启动，无资源缺失、意外外联或自动命令。 |

**网络矩阵**　使用隔离目录、干净的 zsh、本地 Git 样本和带旧 PR 提示符的配置副本。第一轮断网跑 L1–L7。第二轮保持联网，不输入联网命令，逐一检查启动、恢复、切分支、补全、设置、空闲 10 分钟、睡眠唤醒、重连和退出。区分应用、自动子进程和用户主动命令。记录 DNS、HTTP、WebSocket 和失败重试，前两类非本地请求尝试均须为零。单次套接字采样、仅禁用 HTTP 或模拟重连均不能替代实测。

## P1　日常操作与中文界面

| 编号 | 状态 | 开发任务 | 验收标准 |
| --- | --- | --- | --- |
| P1.1 | 已验证 | 清理项目树和提示符编辑器的英文与失效入口 | 本地文件只有一个外部编辑器入口，目录、复制路径、插入路径等动作与文案一致。中英文切换、中文路径和行列跳转正确，旧 IDE 和 AI 入口不出现。 |
| P1.2 | 已验证 | 快速选择并区分同目录会话 | 横排和竖排可用无冲突快捷键唤起，保留清屏快捷键。能按名称、前台程序和路径查找，当前任务与退出状态可辨。方向键选中、Enter 切换、Esc 退回原窗格，草稿与焦点不丢。 |
| P1.3 | 已验证 | 减少重复路径和悬停时的布局跳动 | 标签、窗格和提示符分工清楚。聚焦、移入和移出时标题与终端网格稳定。长中文路径、放大字体、窄窗下操作可达。 |
| P1.4 | 交互已验证 | 打磨分屏、焦点和侧栏反馈 | 切换焦点、开关窗格和侧栏时过渡连续，可中断，不延迟键盘输入。快速拖动、缩放还原、切换标签不丢焦点，不误触。对照两种尺寸录制或实测。 |
| P1.5 | 部分通过 | 补全与真实工作区回归 | 用两个分支、中文和空格路径、同前缀文件与别名跑 L2–L7。覆盖异步候选过期、生成器失败、拼音选词、全屏程序和真实外部编辑器。 |

**界面样本**　1440×900 与 960×640，分别观察单标签、十标签、左一右二分屏、横竖切换和重启恢复。保留浅色默认、胶囊标签、紧凑的连续输出、可辨的选区和退出状态。对照[三窗格](docs/warp-lite/p2-4/narrow/split.png)和[选择器](docs/warp-lite/p2-4/narrow/picker.png)，检查焦点边框、悬停按钮、标题截断、补全遮挡和全屏程序边缘字符。

## P2　性能与共享依赖

| 编号 | 状态 | 开发任务 | 验收标准 |
| --- | --- | --- | --- |
| P2.1 | 启动与集成帧已测 | 建立可比较的正式版性能基线 | 同机同配置记录系统、字体、缩放、样本和构建号。多次测量首次可输入时间、空闲 RSS、大量输出下的输入延迟与分屏拖动帧耗时，记录中位数和最差样本并复测回归。 |
| P2.2 | 已裁减部分订阅 | 按实际消费者拆分遗留服务 | 逐项核查云对象、服务端客户端、托管密钥、Agent 历史和输入渲染。区分旧库解码、测试、共享类型和运行服务。移除无人使用的实现与订阅，保留迁移和其他目标需要的能力。 |
| P2.3 | 产物已核对 | 核对依赖、资源与安装副本 | 记录包名、依赖路径、剩余用途和验证结果。检查设置 schema、模板、图标、框架及旧入口。依赖脚本通过，重跑迁移回退与 L1–L8，记录最终签名包、体积和遗留项。 |

## 验收矩阵

| 编号 | 可重复操作 | 合格结果 |
| --- | --- | --- |
| L1 启动 | 无账户、空数据首次启动，再从旧配置启动。新建窗口、标签和分屏 | 直接出现可输入的本地 Shell，无空白页、登录、引导、崩溃或卡死 |
| L2 补全 | 在样本仓库输入 `git che`、`git checkout `、`cd 中文`，再在 `cat  后缀` 中间补带空格文件名。切到另一目录重复 | 本地上下文正确，候选可选可取消，字符转义正确，右侧文本保留，不主动执行或联网 |
| L3 编辑 | 鼠标移到行中，中文组词时按 Enter，跨行选取、粘贴、撤销重做，切换窗格再返回 | 组词确认不执行命令，未提交文本和光标仍在，撤销不误改历史，执行一次只生成一个命令块 |
| L4 历史与块 | 输入部分旧命令，接受灰字或浏览历史后取消，再回填修改。运行一个成功和一个失败命令，搜索、选块、复制 | 草稿可恢复，历史无 AI 条目，退出状态可辨，复制内容准确，连续排版不丢块边界 |
| L5 终端兼容 | 在分屏打开 Vim、less 或 tmux，拖动边界、缩放、滚动、退出，测试 Ctrl+C | 键鼠传递正确，无补全抢键，网格和光标对齐，退出后原会话可继续编辑 |
| L6 工作区 | 四标签、左一右二分屏。切换横竖布局、跨窗拖动、最大化还原、重启。搜索中文文件并用外部编辑器打开 | 聚焦、路径和布局正确，不自动重新执行命令，无多余会话栏和空编辑窗格 |
| L7 本地化 | 切换简中与英文，搜索设置、命令面板，调用旧快捷键和深链，重启 | 切换即时生效，保留偏好，旧入口不可达，命令与用户内容不被翻译 |
| L8 离线与清理 | 完成 P0 两轮网络检查、P2 引用与包清单对账，核验安装副本和源包 | 无后台外连尝试、无废弃资源、无未解释依赖，日常终端和用户主动启动的程序仍可用 |

## 复测入口

单独构建 Lite，避免 Cargo 合并其他目标的默认特性。完整特性叠加 Lite 的 GUI 集成测试只能证明其覆盖的交互。只使用临时数据或脱敏副本，不覆写个人库和已安装应用。

```bash
./script/test_warp_lite_dependencies
cargo check --locked -p warp --bin warp-oss --no-default-features --features gui,warp_lite
./script/test_prepare_bundled_resources
./script/macos/bundle --channel oss --artifact app --arch aarch64 --selfsign --dmg-name-suffix local-check
app="target/release-lto/bundle/osx/Warp Lite.app"
./script/macos/test_warp_lite_bundle "$app"
./script/macos/test_warp_lite_startup "$app" --audit-network
./script/macos/test_warp_lite_startup "$app" --legacy --runs 4 --audit-network
./script/macos/test_warp_lite_startup "$app" --legacy --online --seconds 610 --audit-network
git diff --check
```

[启动检查](script/macos/test_warp_lite_startup)会打开测试窗口。它复制并临时重签应用，改用随机的三段式 bundle ID 和独立偏好域，移除副本的协议注册。只改 `HOME` 无法隔离 macOS 的 `NSUserDefaults`。每次运行结束只删除本次创建的测试域和临时目录。默认限制应用及其子进程的出站 IP 和 mDNSResponder 访问，`--online` 保持系统原网络状态。原始签名、体积和嵌入资源均用[包检查](script/macos/test_warp_lite_bundle)核对原产物。

`--audit-network` 只读取带当次随机标识的沙箱事件。启动前及退出后各发送一组本机 TCP 与 DNS 服务套接字探针，任一标记缺失即验收失败。能发现采样间隔内的短连接和失败尝试，不解析协议，也无法覆盖其他系统服务代发的请求。已用一个额外的测试子进程校准，两次回环连接及一次保留域名解析共触发 3 个事件，检查按预期失败。

实机验收在长测命令末尾加 `--require-cycle`。看到 `Network ready` 后，在观察窗口内完成睡眠唤醒、断网重连，并留足重试时间。[观察程序](script/macos/warp_lite_cycle.swift)只收集系统睡眠、唤醒和网络通断事件。负例已测，没有发生真实转换会失败。此项未通过前 P0.4 保留部分通过。

```bash
cargo test --locked -p warp --lib --no-default-features --features gui,warp_lite -- \
  --test-threads=1 settings::schema_generation::tests lite_does_not_subscribe util::file::external_editor:: context_chips::prompt::tests features::tests \
  terminal::warpify::settings::tests completer::test::lite_generators \
  terminal::model_events::tests warp_lite::tests localization::tests \
  test_tab_completion_with_cursor_movement test_tab_completion_with_multibyte_chars \
  test_history_up_buffer_restoration test_history_up_multiline test_undo_redo \
  test_tab_completion_with_leading_space test_tab_completion_with_spaces \
  test_tab_completion_with_selection test_classic_tab_completions \
  test_tab_completions_menu_for_classic_completions test_tab_completion_longest_common_prefix \
  test_vim_escape_with_history_menu persistence::sqlite::tests::migration_ \
  lite_discards_late_completions_after_edit_or_cursor_move
cargo test --locked -p warp_assets --lib --no-default-features --features rust-embed/debug-embed
cargo test --locked -p warp_assets --lib --no-default-features --features rust-embed/debug-embed,warp_lite
cargo test --locked -p warp_completer --lib --no-default-features
cargo test --locked -p warp_terminal --lib -- parse_dcs_precmd
cargo build --locked -p integration --bin integration --features warp/warp_lite
./script/macos/test_warp_lite_startup "$app" --audit-network --gui \
  workspace_baseline local_completions session_picker drag_between_windows file_tree tab_close \
  layout_narrow layout_wide native_menus local_entries settings_search saved_appearance \
  restore_mixed_notebook_window restore_workflow_only_window frame_timing vim_session
./script/macos/test_warp_lite_startup "$app" --audit-network --legacy --online --gui \
  local_completions file_tree settings_search restore_mixed_notebook_window
```

`--gui` 先完成正式副本的启动、退出与数据库校验，再逐个运行 `target/debug/integration` 的 `test_lite_*` 用例。两段分别校准并审计网络事件。每个 GUI 用例有独立的测试主目录，禁用全局 Git 配置。 单项失败会继续运行后续用例，最后汇总失败项并以非零状态退出。

## 本轮记录

macOS 27.3，Apple Silicon，zsh。前一轮 47 项应用定向测试、184 项补全引擎测试以及普通版与 Lite 资源测试通过，补全引擎另有 4 项原有忽略项。本轮 15 项断网 GUI 功能测试、1 项帧耗时测试、3 项 Precmd 解码测试、44 项应用定向测试及单独的提示符和编辑回归通过。各测试组有重叠，数量不累加。GUI 测试使用完整特性叠加 Lite。正式包另行检查。

### P0　2026-12-25

- **最新正式包**　macOS arm64 自签名构建 `20261225.145731`。应用 243.63 MiB、主程序 237.60 MiB，比最初基线分别少 55.77 和 55.71 MiB。较上轮应用增加 0.05 MiB。主程序未命中 83 份废弃图片，三类 Shell 引导脚本与源码一致。DMG 57.72 MiB，`hdiutil verify`、只读挂载签名校验和应用逐文件比较通过。产物为 `target/release-lto/bundle/osx/Warp Lite.app` 与同目录 `Warp Lite-local-check.dmg`。未公证，未覆盖安装副本。
- **P0.1–P0.2**　[渠道开关](app/src/features.rs)合并完毕后，Lite 移除 PR 与 SSH 远端服务开关，保留正式包跨窗拖动。[提示符](app/src/context_chips/prompt.rs)读取时跳过旧 PR 项，[终端](app/src/terminal/view.rs)拒绝建立 GitHub 订阅。[SSH 偏好](app/src/terminal/warpify/settings.rs)在 Lite 中不启用包装或安装流程。旧设置保留。zsh、Bash 语法和包装开关两种状态已检查，另在临时目录解包 Fish 4.10.0，用 `--no-config --interactive` 加载实际引导脚本。两组均完成 Bootstrapped，关闭时 `ssh` 为外部文件且参数透传到本地替身，打开时为函数。未连远端。正式渠道开关断言和断网双窗拖动均通过，后者使用 GUI 测试构建。
- **P0.1 回归**　在[终端视图测试](app/src/terminal/view_tests.rs)中主动打开 PR 功能、模拟已抑制但会重试的默认校验状态和本地仓库。确认重试条件成立时 Lite 仍拒绝订阅，GitHub 模型为空。旧提示符过滤和保留偏好的用例、正式副本启动与本地分支切换均通过。
- **P0.3**　[构建特性](crates/warp_assets/src/lib.rs)从编译阶段排除 `async/**`。普通 GUI 未启用该特性，Lite 开发和打包配置均已启用。按相同口径统计，应用依赖仍为 823 个，普通 GUI 938 个。普通版和 Lite 两组嵌入资源单测均通过。
- **P0.4**　用本地 Git 样本和 zsh 测试。空配置包含 NodeVersion，旧配置含 PR 且没有 NodeVersion，检查 PTY 环境变量分别为 1、0，以确认读到了正确的提示符。两组都要求 SSH 包装关闭、`ssh` 解析为普通命令。用 PATH 中的记录脚本检查自动调用，用 `lsof` 抽样检查进程树。P0 构建 `20261225.134849` 的独立副本加载旧提示符并切换分支后，连网观察 610 秒，569 次采样未发现 IP 套接字，无自动 `gh` 或 `ssh`，退出正常。这轮使用新数据库，后续脚本才加入旧库迁移。构建 `20261225.142107` 用旧混合布局、旧设置及两条测试历史重新联网观察 610 秒。578 次套接字抽样通过，启动前与退出后共 4 个探针全部命中，应用和子进程未观测到出站 IP 或 DNS 服务事件，未自动调用 `gh` 或 `ssh`。
- **新包联网检查**　构建 `20261225.145731` 加载旧混合布局、历史和偏好，在本地仓库切换分支后观察 610 秒。进程树 575 次套接字抽样均通过。启动前和退出后共 4 个探针命中，未观测到出站 IP 或 DNS 服务事件、自动 `gh` 或 `ssh`。退出、旧库备份与偏好校验正常。按用户确认，整机睡眠唤醒和真实断线重连留待实测。补全与设置的联网验证使用隔离 GUI 构建，未向正式包注入键鼠事件。
- **上一轮正式包断网检查**　对构建 `20261225.142107` 的临时副本限制出站 IP。空配置启动一次，旧提示符加旧混合布局连续启动四次。每次启动后切换分支并观察 10 秒。共 97 次采样，未发现 IP 套接字、自动 `gh` 或 `ssh`、资源缺失日志或异常退出。旧库只产生一份迁移前备份，原终端 UUID、两条历史、笔记及旧提示符保留，主库与备份的完整性检查通过。再次启用 IP 和 DNS 事件审计，旧库 4 次启动共 57 次套接字抽样，前后 4 个探针有效，应用树无命中。
- **新包断网检查**　构建 `20261225.145731` 在临时标识下做空配置 1 次、旧库 4 次启动，每次引导后观察 10 秒。共 106 次套接字检查，IP 与 DNS 事件均为零，前后探针有效。未触发 `gh`、`ssh`、资源缺失或异常退出。旧库迁移前备份 1 份，终端 UUID、历史、笔记、PR 提示符、SSH 自动安装偏好及完整性检查通过。
- **断网 GUI**　关闭进程树出站 IP 与 mDNSResponder 后，15 项 GUI 用例通过，包括旧混合布局、设置、项目入口、双尺寸四角、分屏、Vim 长文件与跨窗拖动。已修正 Ctrl+C 断言，等待输入框恢复后验证中文草稿。全屏网格等待 SIGWINCH 重绘后再比对尺寸。Rust 的历史、选块、复制和搜索定向用例通过。并行初始化本机模拟服务曾触发嵌套运行时错误，失败的 9 项按单线程复测通过。 首次串跑时，跨窗用例遇到测试框架未找到活动窗口。更新复测脚本后整组通过，15 项功能、1 项帧耗时和追加的跨窗复测均通过，前后探针有效，应用树无 IP 或 DNS 服务事件。
- **联网 GUI**　同样用隔离的测试主目录和随机标识网络审计，覆盖 `local_completions`、`file_tree`、`settings_search` 和 `restore_mixed_notebook_window`。前后探针全部有效，未记录 IP 或 DNS 服务访问，范围限 GUI 集成进程树。
- **隔离校正**　早期仅指定临时主目录的启动检查不计入旧配置验收。系统偏好文件的修改时间与当次启动重合，没有修改前的逐键快照，无法确认具体变化。之后改用临时标识，未覆盖个人配置或安装副本。 本轮测试前后只核对个人偏好文件与数据库的元数据，修改时间、大小和文件编号均未变化。

### P1　工作区和输入

- **P1.1**　项目树文本文件只保留一个外部编辑器入口。测试确认向 `cat ` 草稿插入中文和空格路径时自动引用，未执行命令。提示符编辑器、提示信息及项目树新增中文映射。断网 GUI 测试右击 `中文 示例.md` 并选择外部编辑器，检查目标路径和单窗格、单标签。中英切换、路径操作和提示符词条测试通过。[编辑器](app/src/util/file/external_editor/mod.rs)修正 Vim 与 Neovim 的无效 `+行:列` 命令，临时主目录下系统 Vim 禁用配置与历史，实测在 `中文 示例.txt` 第 2 行第 4 列。Cursor、VS Code、Zed 的 URL 含中文、空格、`#`、`?` 和 `%20`，解码后路径与行列无损。未启动个人图形编辑器。
- **P1.2**　`⌘J` 打开会话选择器，保留 `⌘K` 清屏。横竖布局、程序名、目录、上下键、数字切换、Esc、原分屏草稿和 Ctrl+C 已测试。普通搜索按可见路径匹配，绝对路径查询才使用完整目录，避免临时主目录误命中。程序名来自执行事件中的首个顶层命令，复合命令与嵌套 Shell 不保证始终对应当前进程。
- **P1.3–P1.4**　单窗格不重复显示目录，分屏只显示末级目录，悬停按钮预留宽度，焦点边框用 100 毫秒过渡。两种尺寸下覆盖十标签、长中文目录、放大字体、三窗格、最大化还原和全屏网格四角。两种尺寸下实测悬停、离开后 3 个终端行列数不变。连续六次反向拖移分界线后左侧增宽、右侧两格收窄，焦点仍在右下。项目树连续开合后直接续写原草稿，跨窗拖动后两侧标签和命令归属正确。帧耗时归 P2.1。
- **P1.5**　[补全引擎](crates/warp_completer/src/completer/suggest/mod.rs)按文件名原文匹配显示标签与高亮，写回时保留 Shell 转义。[临时仓库用例](crates/integration/src/test/input.rs)验证 Git 和启动配置里的 `gco` 别名补全，当前分支仍是 `main`。输入 `cat hello` 后按 Tab 补齐共同前缀，行中 `cat hello\ wo 后缀` 补成 `cat hello\ world 后缀`。新增别名快照随提示符更新，异步请求保留原快照。断网 zsh 中创建 `gcnew`、改绑 `git switch` 和删除后分别验证分支补全与会话状态，均通过。3 项 Precmd 解码测试通过，空列表可清除别名。另在 Bash 交互 PTY 和 Fish 4.10.0 中验证新增、清空及无变化三种上报。测试 Git 分支生成器主动返回 128，标记确认走到失败路径、草稿保留，恢复后补全正常。在全屏 Vim 中输入、按 Tab、退出不保存，回到原 Shell 执行检查通过。[Vim 长文件用例](crates/integration/src/test/workspace.rs)在分屏中打开 1000 行中文文件，持续一分钟交替最大化与还原 12 次，每次跳转首行或末行并检查屏幕内容。退出、关闭窗格后原中文草稿和焦点保留。中文组词 Enter 已用合成事件验证，真实拼音选词待实测。
- **过期结果**　[输入回归](app/src/terminal/input_tests.rs)确认，在光标移动或插入中文后，迟到的候选不会覆盖草稿或打开旧菜单。

### P2　下一步拆分依据

| 依赖及代码入口 | 已确认的用途和边界 | 下一步 |
| --- | --- | --- |
| [cloud_objects](app/src/cloud_object/mod.rs)、[CloudModel 与 SyncQueue](app/src/lib.rs) | 工作区与旧数据仍使用共享对象和 ID。Lite 启动跳过模型与同步队列注册 | 先隔离旧库读取与恢复所需类型，再移出同步实现 |
| [warp_server_client](app/src/server/server_api.rs) | 共享应用接口与认证事件仍编译，Lite 不启用 Firebase 与事件流 | 逐个移除本地路径中的客户端消费者 |
| [warp_managed_secrets](crates/managed_secrets/src/lib.rs) | 共享表单和接口需要值类型，Lite 未启用管理器 | 将非必要调用移到完整功能下，保留兼容类型 |
| [agent_history 和输入](app/src/terminal/input.rs) | 输入与终端仍引用技能、动作类型。Lite 跳过 Agent 页脚、状态与排队视图 | 按模型、渲染和持久化分别隔离，复测旧库及输入 |

- **P2.1**　同机默认外观，单窗口 zsh。构建 `20261225.142107` 临时副本从创建进程到观察到 Shell 引导完成，空配置 2.45 秒，首次迁移 2.39 秒，同一旧库随后三次为 0.49、0.48、0.47 秒。三次重启各自的空闲主进程 RSS 中位数为 208.48、208.25、208.41 MiB，最高采样 208.50 MiB。引导耗时包含轮询误差。编译期间旧包启动超时，单独复测通过。帧耗时用例改成先确认两个 Shell 就绪再施加输出负载，预跑失败不计样本。
- **新包启动基线**　`Mac15,12`，24 GiB，macOS 27.3，Hack 13，缩放 100%，单窗口。`20261225.145731` 从创建进程到第一次完成 bootstrap 后的 `zle-line-init`，空配置 2666.6 ms，首次迁移 2589.7 ms。复用同一旧库的 3 次重启为 694.1、728.9、687.0 ms，中位 694.1 ms，最慢 728.9 ms。每次就绪 2 秒后至第 10 秒采样，3 次主进程 RSS 中位数分别为 208.34、208.91、208.47 MiB，整体中位 208.47 MiB，最高单次采样 209.05 MiB。ZLE 指标仅代表 Shell 已能接收输入。
- **真实窗口帧耗时**　`test_lite_frame_timing` 采用 GUI 集成构建，960×640，左右两格。右侧每 16 ms 输出 64 行，左侧输入 12 个字符，分界线连续拖动 12 次。记录事件交给窗口至该窗口下一帧完成回调的间隔。第一轮输入中位 10.28 ms、最大 14.32 ms，拖动中位 8.94 ms、最大 14.06 ms。第二轮输入中位 9.55 ms、最大 14.11 ms，拖动中位 9.54 ms、最大 15.06 ms。断网整组复测时输入中位 9.87 ms、最大 16.29 ms，拖动中位 9.13 ms、最大 15.85 ms。每步检查焦点与运行中命令，输入后检查草稿，拖动后核对列数。数据不包含系统输入设备和显示器延迟，不能代替正式包性能。当前测试进程没有 macOS 系统事件投递权限，未改权限或向正式包发送按键，正式包的两项耗时仍待测。
- **P2.2**　开发与打包两种配置均通过[依赖断言](script/test_warp_lite_dependencies)。上表列出待拆分的消费者，未删除旧库兼容类型。核对后，技能、MCP、全局规则是主目录监视器的消费者，远端索引由 AI 上下文与搜索使用。已给 Lite 移除主目录监视、强制遍历忽略的技能目录、远端索引及仓库快照订阅，保留本地项目树和 Git 监视。应用和 GUI 测试构建、13 项断网工作区及恢复用例已通过。用 `cargo tree --depth 1 --edges normal,build` 确认上述 4 组均为 `warp` 的直接依赖，包含 `cloud_object_client`、`cloud_object_models` 和 `cloud_object_persistence`，版本均为 `0.1.0`。正式包仍为 823 个不同包名与版本组合，运行时裁减未减少依赖数。
- **P2.3**　[设置说明生成器](app/src/settings/schema_generation.rs)在生成 Lite 类型定义前过滤账户、Agent、云平台、Drive、SSH 扩展、遥测及其他不可用字段，通知与编辑器嵌套类型同步裁减。普通版和 Lite 的对照测试、依赖和资源准备检查通过。未改偏好导入。保留图标、Dock 插件、命令行入口与第三方许可。生成许可时有 `GPL-2.0` 旧标识解析告警，需在分发前复核。只读核验 `/Applications/Warp Lite.app` 的签名和版本号 `20261223.144922`，没有替换。正式包的设置说明从 214 项降至 112 项，49 个定义均能从本地设置项到达，所有引用可解析，无 Agent、SSH、MCP 或 Drive 类型残留。签名、`warplite` 协议、图标、Dock 插件、命令行入口、许可文件与空框架清单均已核对。[包检查](script/macos/test_warp_lite_bundle)已加入引用检查，缺失定义和孤立自引用两组反例均按预期被拒绝。
- **旧库回归**　沿用 [P4.3](docs/warp-lite/p4-3.md) 和 [P4.4](docs/warp-lite/p4-4.md) 的方法。启动脚本的 `--legacy` 现在复制仓库中的旧混合布局，加入两条历史，检查原终端 UUID、历史和笔记、唯一迁移前备份及 SQLite `quick_check`。定向测试另覆盖 WAL、失败回滚和导入不覆盖现有目标。

## 历史记录

<details>
<summary>截至 2026-12-23 的 29 轮记录，沿用当时的任务编号</summary>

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
- **MCP 历史**　[共享结果类型](crates/agent_history/src/agent/action_result/mcp.rs)在 Lite 直接保留协议中的工具输出与资源内容。[回归测试](crates/agent_history/src/agent/action_result/convert_tests.rs)验证 JSON 展示、图片和二进制资源往返。仅启用 `agent_mode` 不再引入 `rmcp`，`mcp_server` 负责启用 SDK 和服务。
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

</details>
