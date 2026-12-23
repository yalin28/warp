# Warp Personal Edition

这是基于 [Warp](https://github.com/warpdotdev/warp) 的个人版本，用于持续进行本地化、功能裁剪和界面调整。

本项目不是官方 Warp 产品，也不代表 Warp 官方立场。当前自用版本是 macOS 上的 Warp Lite：打开后直接进入本地终端，不依赖账户和云端服务。

## 当前状态

- 上游基线是 `personal/main` 的 `2e69a1d33`。当前开发分支是 `cursor/warp-lite-0582`，独立应用身份在 `9dba51ce2` 落地。
- macOS 应用名是 Warp Lite，标识是 `dev.warp.WarpLite`，链接协议是 `warplite://`。数据库在 `~/Library/Application Support/dev.warp.WarpLite`，配置在 `~/.warp-lite`，日志是 `~/Library/Logs/warp-lite.log`。
- 内部仍使用 `Channel::Oss` 和程序名 `warp-oss`，便于继续合并上游。图标沿用 OSS 图标。
- 本机已用正式包安装到 `/Applications/Warp Lite.app`，并完成导入旧数据、日常输入、历史、补全和拼音验收。自用阶段不上传、不公证、不公开发布。
- 已知限制：依赖和源码清理还没结束；空闲 10 分钟、睡眠唤醒等长周期网络验收还没做完；Linux 和 Windows 打包脚本仍写着 WarpOss；TUI 打包仍启用已删除的 `voice_input`。

## 当前目标

- 以 macOS 作为第一阶段的主要验证平台。
- 保留终端、标签页、分屏、搜索、主题、快捷键和设置等核心能力。
- 完成简体中文界面，优先覆盖菜单、设置、命令面板和常用提示。
- 按“隐藏入口 → 停止行为 → 清理状态 → 删除实现”的顺序裁剪功能。
- 减少不必要的登录、云同步、团队、托管 AI、反馈和后台网络行为。
- 继续清理无用依赖和资源，并补齐维护说明。

## 分支关系

```text
官方仓库
upstream/master
        │ fetch
        ▼
个人 fork 的同步基线
origin/master
        │
        │ 本地 master 跟踪此分支
        ▼
本地同步基线
master
        │
        │ 作为个人版本的开发基线
        ▼
本地个人主线
personal/main
        │
        ├── codex/feat/...
        ├── codex/fix/...
        ├── codex/refactor/...
        └── codex/style/...
```

### 分支含义

| 分支 | 用途 | 规则 |
| --- | --- | --- |
| `upstream/master` | 官方 Warp 仓库的远端跟踪分支 | 只用于获取上游更新，不直接提交 |
| `origin/master` | 个人 fork 中的上游同步基线 | 尽量保持与 `upstream/master` 一致 |
| `master` | 本地同步基线，目前跟踪 `origin/master` | 不放个人功能修改 |
| `personal/main` | 个人版本的长期主线 | 集成已验证的个人修改 |
| `codex/*` | 单个功能、修复或重构的短期分支 | 从 `personal/main` 创建，完成后合并回主线 |

当前 `personal/main` 已推送到 `origin/personal/main`。Warp Lite 的开发在 `cursor/warp-lite-0582` 上进行，完成后合并回 `personal/main`。

### 同步上游

先更新官方代码，再更新个人 fork 的同步基线：

```bash
git fetch upstream

git switch master
git merge --ff-only upstream/master
git push origin master
```

然后将上游变化合并到个人版本：

```bash
git switch personal/main
git merge master
```

如果 `master` 与 `upstream/master` 已经产生分叉，不要强行覆盖历史；先检查差异，再单独处理冲突。

### 开始一次功能修改

```bash
git switch personal/main
git pull
git switch -c codex/feat/short-description
```

功能完成后，先运行针对性验证，再合并回 `personal/main`。不要直接在 `master` 上开发个人功能，也不要把多个无关修改混成一个提交。

## 项目计划

### M0：建立可运行基线

- [x] 保留 `master` 作为上游同步基线。
- [x] 建立 `personal/main` 个人版本主线。
- [x] 支持没有完整 Xcode Metal 工具链时的构建 fallback。
- [x] 修正 Metal 工具缺失与 shader 编译失败的判断边界。
- [x] 通过 `cargo fmt --all -- --check`。
- [x] 通过 `RUSTC_WRAPPER= cargo check -p warpui`。
- [x] 将 `personal/main` 推送到 `origin/personal/main`。
- [x] 在本机完成一次应用启动和核心终端操作验证。

### M1：功能盘点与入口裁剪

- [x] 建立功能清单，分为“必须保留、暂时隐藏、完全删除、待定”（见 [M1_FEATURE_INVENTORY.md](M1_FEATURE_INVENTORY.md)）。
- [x] 盘点 AI、Drive、团队、账户、Billing、Feedback 和 onboarding 入口（见 [M1_FEATURE_INVENTORY.md](M1_FEATURE_INVENTORY.md)）。
- [x] 隐藏不需要的菜单、按钮、设置页、快捷命令和命令面板入口。
- [x] 检查被隐藏功能是否仍会初始化后台服务或订阅事件。

#### M1 参考案例（GitHub forks）

为了减少从零实现，先参考上游公开 forks 中已经完成的功能取舍。数据快照为 2026-08-26，Star 和更新时间会随 GitHub 页面变化。forks 页面没有统一的“每月提交数”指标，因此这里用 Star 排名、仓库 `History` 提交总量和 forks 页面最近更新时间作为提交活跃度的可比代理，不把提交总量直接当作代码质量结论。

| Star 排名 | 案例 | Star（forks 页面快照） | History | 最近更新 | 适配方向 |
| --- | --- | ---: | ---: | --- | --- |
| 1 | [zerx-lab/zap](https://github.com/zerx-lab/zap) | 约 2k | 810 | 2026-07-10 | local-first、BYOK、无强制云端、SSH、中文界面 |
| 2 | [cesaryuan/warp-refined](https://github.com/cesaryuan/warp-refined) | 104 | 931 | 2026-07-31 | OpenAI-compatible、本地 AI、BYOK、中文 UI |
| 3 | [SSYCloud/warp-cn](https://github.com/SSYCloud/warp-cn) | 52 | 277 | 2026-07-28 | 去除登录门控、简体中文、桌面安装包 |
| 4 | [the1812/warp-offline](https://github.com/the1812/warp-offline) | 12 | 109 | 2026-04-30 | LocalOnly 服务模式、云端入口/网络/遥测裁剪 |

推荐按下面的组合推进，而不是直接复制某一个 fork：

- **M1 入口盘点与裁剪：** 以 [warp-offline 的离线裁剪清单](https://github.com/the1812/warp-offline/blob/master/README.md) 为核对表，重点检查账户、Billing、Team、Drive、Cloud Agent、云端会话、反馈、遥测和自动更新入口；以 [zap](https://github.com/zerx-lab/zap) 的 local-first 产品边界作为保留功能的参考。
- **M2 本地优先与网络行为：** 优先参考 `zap` 的无强制云端、BYOP 和本地配置思路，再参考 `warp-offline` 的 `ServicesMode::LocalOnly`、后台订阅清理和网络策略。后续实现应先建立个人版的服务边界，再隐藏 UI，避免只删入口而留下后台初始化。
- **本地 AI/BYOK：** 参考 [warp-refined](https://github.com/cesaryuan/warp-refined) 的自定义 OpenAI-compatible endpoint、本地后端和多轮历史处理；它更适合 AI 路径，不适合作为完整离线裁剪基线。
- **M3 中文化与发布：** 参考 [warp-cn](https://github.com/SSYCloud/warp-cn) 的中文资源和登录门控处理，以及 `warp-refined` 的语言切换；`warp-cn` 仍保留较多云端能力，不应直接当作 M2 网络方案。

其中，`zap` 是 Star 和持续提交信号最强的综合参考，`warp-offline` 是与当前 M1/M2 todo 最贴近的实现清单。`warp-offline` 的公开说明主要验证过 Windows 10 且近期更新较少，因此只借鉴边界和检查项；代码合并前仍需结合当前 `personal/main` 的模块结构逐项验证。

### M2：本地优先与网络行为

- [x] 停止不需要的认证、云同步和后台任务初始化。
- [x] 审查遥测、崩溃报告、反馈和自动更新行为。
- [x] 验证首次启动、断网和本地会话恢复。Lite 不再提供登录和退出登录。
- [x] 确认离线状态下可以创建终端、打开标签页、分屏、搜索和恢复会话。
- [ ] 完成空闲、睡眠唤醒和长周期任务的网络请求检查。

### M3：简体中文

- [x] 确定 i18n 资源格式和 fallback 规则。
- [x] 先翻译菜单、右键菜单、设置页和命令面板。
- [x] 再翻译常用提示、错误信息和关闭确认。Lite 不再保留 onboarding。
- [x] 保留命令、路径、快捷键、模型名和代码片段的原文。
- [x] 检查占位符、复数、长文本和中文字体 fallback。
- [x] 覆盖中文输入法组合输入和键盘导航。

### M4：界面调整

- [x] 整理颜色、字体、圆角和间距等设计 token。
- [x] 调整设置页、菜单、侧栏和常用终端界面的布局。
- [x] 验证浅色界面、窗口缩放和长中文文本。Lite 固定浅色显示，保留原主题偏好。
- [x] 保持鼠标、键盘、快捷键行为正常。
- [x] 对交互变化补充针对性测试或截图回归记录。

### M5：个人身份与发布

- [x] 初步确定本机个人版本名称为 `Warp Lite`，当前沿用 OSS icon。
- [ ] 在公开分发前确认 Warp 名称与 OSS icon 的品牌使用边界。
- [x] 修改应用显示名称、Bundle ID、数据目录和 URL scheme。
- [x] 评估自动更新、日志、崩溃报告和遥测目标。Lite 只保留本地日志。
- [ ] 配置面向公开发布的 macOS 代码签名和 notarization 流程。自用包使用本机临时签名。
- [x] 不将证书、私钥、provisioning profile、API key 或 notarization 凭据提交到仓库。
- [x] 验证构建产物可以与旧 WarpOss 并行安装，不共用用户数据目录。

### M6：长期维护

- [ ] 建立固定的上游同步周期。
- [ ] 每次同步后验证启动、终端、标签页、分屏、会话恢复和中文界面。
- [ ] 删除已经确认不再使用的模块、依赖、资源和测试。
- [ ] 为每个版本记录上游基线、个人修改和已知限制。
- [ ] 在正式分发前完成许可证、第三方依赖和发布材料检查。

## 开发与验证

初始化环境：

```bash
./script/bootstrap
```

运行应用：

```bash
./script/run
```

没有 `warp-channel-config` 时，这个脚本会构建 `warp-oss`，并启用 `gui,warp_lite`。单独编译 Lite 使用：

```bash
cargo build -p warp --bin warp-oss --no-default-features --features gui,warp_lite
```

从旧 WarpOss 迁到 Warp Lite 时，先退出旧应用，再在首次打开 Warp Lite 前运行：

```bash
./script/macos/import_warposs_data
```

脚本只复制数据库、配置和系统偏好，旧数据留在原处。回退时直接打开旧的 WarpOss。

常用验证：

```bash
./script/format
cargo check -p warpui
./script/presubmit
```

构建 macOS 正式包和 DMG：

```bash
./script/macos/bundle --channel oss --artifact app --arch aarch64 --selfsign
```

产物在 `target/release-lto/bundle/osx/Warp Lite.app` 和 `Warp Lite.dmg`。

如果本机的 `sccache` 无法启动，可以临时使用：

```bash
RUSTC_WRAPPER= cargo check -p warpui
```

## 修改原则

- 先建立可验证的小改动，再逐步扩大范围。
- 删除功能前先隐藏入口，再停止初始化和网络行为，最后删除实现。
- 每个提交只解决一个明确问题。
- 代码、UI、配置、后台服务和命令面板需要一起检查，避免留下残余入口。
- 任何涉及跨平台、用户数据、认证、网络或发布的改动，都必须先记录影响范围。
- 不提交个人账号信息、访问令牌、证书、私钥、构建产物和本地缓存。

建议的提交格式：

```text
type(scope): 简体中文简短摘要
```

例如：

```text
feat(i18n): 添加设置页简体中文资源
fix(minimal): 停止启动时初始化 Drive 服务
style(settings): 调整设置页侧栏间距
```

## 许可证、版权与品牌

README 原有的官方产品介绍、营销链接和贡献流程已移除，但许可证和版权声明不能因此删除。

- 仓库的大部分代码使用 GNU AGPL v3，完整文本见 [`LICENSE-AGPL`](LICENSE-AGPL)。
- `warpui` 和 `warpui_core` 使用 MIT，完整文本见 [`LICENSE-MIT`](LICENSE-MIT)。
- 第三方依赖的许可证文件分散在各自目录中，发布或打包时必须继续保留并按要求归属。
- 不要删除或改写源文件中已有的版权、许可证、无担保和修改说明；个人修改应在适当位置标注修改内容和日期。
- 对外分发修改后的版本前，应提供相应源代码和完整许可证材料，并单独确认 AGPL、第三方依赖和商标要求。
- 本项目当前不表示获得 Warp 名称、图标或其他品牌资产的授权。正式发布前应使用独立名称和品牌，并自行确认商标边界。

官方许可证文本：[GNU AGPL v3](https://www.gnu.org/licenses/agpl-3.0.en.html) · [MIT License](https://opensource.org/license/mit)

本节是项目维护说明，不构成法律意见。

## 上游项目

- 源项目：[warpdotdev/warp](https://github.com/warpdotdev/warp)
- 个人 fork：[yalin28/warp](https://github.com/yalin28/warp)
- 工程说明：[`AGENTS.md`](AGENTS.md)
- 安全问题：[`SECURITY.md`](SECURITY.md)
