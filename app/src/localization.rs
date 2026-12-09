use std::sync::atomic::{AtomicU8, Ordering};

/// Languages supported by the Warp user interface.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    Eq,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[serde(rename_all = "snake_case")]
#[schemars(rename_all = "snake_case")]
#[repr(u8)]
pub enum AppLanguage {
    #[default]
    SimplifiedChinese,
    English,
}

impl AppLanguage {
    pub const fn all() -> [Self; 2] {
        [Self::SimplifiedChinese, Self::English]
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::SimplifiedChinese => "简体中文",
            Self::English => "English",
        }
    }
}

static CURRENT_LANGUAGE: AtomicU8 = AtomicU8::new(AppLanguage::SimplifiedChinese as u8);

/// Returns the language currently used by user-facing Warp UI text.
pub fn current_language() -> AppLanguage {
    match CURRENT_LANGUAGE.load(Ordering::Relaxed) {
        value if value == AppLanguage::SimplifiedChinese as u8 => AppLanguage::SimplifiedChinese,
        value if value == AppLanguage::English as u8 => AppLanguage::English,
        _ => AppLanguage::SimplifiedChinese,
    }
}

/// Updates the language used by user-facing Warp UI text.
pub fn set_language(language: AppLanguage) {
    CURRENT_LANGUAGE.store(language as u8, Ordering::Relaxed);
}

/// Translates a static English UI string, falling back to the original string.
///
/// The fallback is intentional: terminal output, user content, model names, paths, commands,
/// and newer strings that have not been translated must remain unchanged.
pub fn text_owned(text: &str) -> String {
    if current_language() == AppLanguage::English {
        return text.to_owned();
    }

    chinese_text(text).unwrap_or(text).to_owned()
}

fn chinese_text(text: &str) -> Option<&'static str> {
    Some(match text {
        // Native application menus and common actions.
        "New Window" => "新建窗口",
        "Preferences" => "偏好设置",
        "Privacy Policy..." => "隐私政策…",
        "Debug" => "调试",
        "Set Warp as Default Terminal" => "将 Warp 设为默认终端",
        "Log out" => "退出登录",
        "Hide Warp" => "隐藏 Warp",
        "Hide Others" => "隐藏其他应用",
        "Show All" => "显示全部",
        "Quit Warp" => "退出 Warp",
        "Minimize" => "最小化",
        "Zoom" => "缩放",
        "ToggleFullScreen" => "切换全屏",
        "Bring All to Front" => "将全部窗口置于前台",
        "Warp" => "Warp",
        "File" => "文件",
        "Open Recent" => "打开最近项目",
        "Edit" => "编辑",
        "Use Warp's Prompt" => "使用 Warp 提示符",
        "Copy on Select within the Terminal" => "在终端中选中即复制",
        "Synchronize Inputs" => "同步输入",
        "Toggle Mouse Reporting" => "切换鼠标报告",
        "Toggle Scroll Reporting" => "切换滚动报告",
        "Toggle Focus Reporting" => "切换焦点报告",
        "Compact Mode" => "紧凑模式",
        "View" => "视图",
        "Tab" => "标签页",
        "AI" => "AI",
        "Blocks" => "块",
        "Drive" => "Drive",
        "Window" => "窗口",
        "Manually Toggle Network Status" => "手动切换网络状态",
        "Create anonymous user" => "创建匿名用户",
        "Send Feedback..." => "发送反馈…",
        "Help" => "帮助",
        "Warp Documentation..." => "Warp 文档…",
        "GitHub Issues..." => "GitHub Issues…",
        "Join our Slack community..." => "加入 Slack 社区…",
        "Save New..." => "另存为…",
        "New Terminal Tab" => "新建终端标签页",
        "New Agent Tab" => "新建 Agent 标签页",
        "Reopen closed session" => "重新打开已关闭的会话",
        "Launch Configurations" => "启动配置",
        "Enable Shell Debug Mode (-x) for New Sessions" => "为新会话启用 Shell 调试模式 (-x)",
        "Disable Shell Debug Mode (-x) for New Sessions" => "为新会话停用 Shell 调试模式 (-x)",
        "Enable In-band Generators for New Sessions" => "为新会话启用带内生成器",
        "Disable in-band generators for new sessions" => "为新会话停用带内生成器",
        "Enable PTY Recording Mode (warp.pty.recording)" => {
            "启用 PTY 录制模式 (warp.pty.recording)"
        }
        "Disable PTY Recording Mode (warp.pty.recording)" => {
            "停用 PTY 录制模式 (warp.pty.recording)"
        }
        "Show Initialization Block" => "显示初始化块",
        "Hide Initialization Block" => "隐藏初始化块",
        "Show In-band Command Blocks" => "显示带内命令块",
        "Hide In-band Command Blocks" => "隐藏带内命令块",
        "Show Warpified SSH Blocks" => "显示 Warp 化 SSH 块",
        "Hide Warpified SSH Blocks" => "隐藏 Warp 化 SSH 块",
        "Export Default Settings as CSV to home dir" => "将默认设置导出为 CSV 到主目录",

        // Settings navigation and categories.
        "About" => "关于",
        "Account" => "账户",
        "Billing and usage" => "账单与用量",
        "Appearance" => "外观",
        "Features" => "功能",
        "Keyboard shortcuts" => "键盘快捷键",
        "Privacy" => "隐私",
        "Shared blocks" => "共享块",
        "Scripting" => "脚本",
        "Warp Drive" => "Warp Drive",
        "Warp Agent" => "Warp Agent",
        "Profiles" => "配置文件",
        "MCP servers" => "MCP 服务器",
        "Knowledge" => "知识库",
        "Third party CLI agents" => "第三方 CLI Agent",
        "Indexing and projects" => "索引与项目",
        "Editor and Code Review" => "编辑器与代码审查",
        "Environments" => "环境",
        "API keys" => "API 密钥",
        "Agents" => "Agent",
        "Code" => "代码",
        "Cloud platform" => "云平台",
        "Teams" => "团队",
        "Warpify" => "Warpify",
        "Referrals" => "推荐",
        "Language" => "语言",
        "Themes" => "主题",
        "Icon" => "图标",
        "Tools panel" => "工具面板",
        "Input" => "输入",
        "Panes" => "面板",
        "Text" => "文本",
        "Cursor" => "光标",
        "Tabs" => "标签页",
        "Full-screen Apps" => "全屏应用",
        "Search" => "搜索",
        "Reset to default" => "重置为默认值",
        "This setting is not synced to your other devices" => "此设置不会同步到其他设备",
        "Choose the language used by Warp's interface." => "选择 Warp 界面使用的语言。",

        // Common settings controls and appearance labels.
        "Create custom theme" => "创建自定义主题",
        "Theme" => "主题",
        "Font size" => "字体大小",
        "Font family" => "字体",
        "Font weight" => "字体粗细",
        "Line height" => "行高",
        "Opacity" => "不透明度",
        "Blur" => "模糊",
        "Input mode" => "输入模式",
        "Input type" => "输入类型",
        "App icon" => "应用图标",
        "Cursor type" => "光标类型",
        "Show the tab bar" => "显示标签栏",
        "Always" => "始终",
        "When windowed" => "窗口模式时",
        "Only on hover" => "仅悬停时",
        "Show jump to bottom button" => "显示跳转到底部按钮",
        "Show block dividers" => "显示块分隔线",
        "Dim inactive panes" => "调暗非活动面板",
        "Focus follows mouse" => "焦点跟随鼠标",
        "Compact mode" => "紧凑模式",
        "Tab indicators" => "标签页指示器",
        "Close button position" => "关闭按钮位置",
        "Vertical tabs" => "垂直标签页",
        "Tab bar position: left sidebar" => "标签栏位置：左侧边栏",
        "Use vertical tab layout" => "使用垂直标签栏布局",
        "Preserve active tab color" => "保留活动标签页颜色",
        "Terminal font" => "终端字体",
        "AI font" => "AI 字体",
        "Notebook font size" => "笔记本字体大小",
        "Ligatures" => "连字",
        "Blinking cursor" => "闪烁光标",
        "Alt screen padding" => "备用屏幕边距",
        "Reset zoom level" => "重置缩放级别",
        "Zoom level" => "缩放级别",
        "Light" => "浅色",
        "Dark" => "深色",
        "Current theme" => "当前主题",
        "Sync with OS" => "与操作系统同步",
        "Automatically switch between light and dark themes when your system does." => {
            "根据系统设置自动切换浅色和深色主题。"
        }
        "Create your own custom theme" => "创建自定义主题",
        "Match terminal" => "与终端一致",
        "View all available system fonts" => "查看所有可用系统字体",
        "Font size (px)" => "字体大小（像素）",
        "Cursor type is disabled in Vim mode" => "Vim 模式下无法设置光标类型",
        "Directory tab colors" => "目录标签页颜色",
        "Automatically color tabs based on the directory or repo you're working in." => {
            "根据当前目录或仓库自动设置标签页颜色。"
        }
        "Uniform padding (px)" => "统一边距（像素）",
        "Window Opacity:" => "窗口不透明度：",
        "Window Blur Radius:" => "窗口模糊半径：",
        "Show the project explorer / file tree tab in the tools panel." => {
            "在工具面板中显示项目资源管理器／文件树标签页。"
        }
        "Show the agent conversation history tab in the tools panel." => {
            "在工具面板中显示 Agent 会话历史标签页。"
        }
        "Show the global file search tab in the tools panel." => {
            "在工具面板中显示全局文件搜索标签页。"
        }
        "Show the Warp Drive tab in the tools panel." => "在工具面板中显示 Warp Drive 标签页。",
        "When using the vertical tab layout, hide the search bar in the title bar. Search stays available via the command palette and keyboard shortcuts." => {
            "使用垂直标签页布局时，隐藏标题栏中的搜索栏。你仍可通过命令面板和键盘快捷键进行搜索。"
        }
        "Show the latest user prompt instead of the generated conversation title for Oz and third-party agent sessions in vertical tabs." => {
            "在垂直标签页中，为 Oz 和第三方 Agent 会话显示最近的用户提示词，而不是生成的会话标题。"
        }
        "Default (no color)" => "默认（无颜色）",

        // Common dialog and command-palette labels.
        "Cancel" => "取消",
        "Save" => "保存",
        "Done" => "完成",
        "Close" => "关闭",
        "Delete" => "删除",
        "Update" => "更新",
        "Create" => "创建",
        "Add" => "添加",
        "Rename" => "重命名",
        "Copy" => "复制",
        "Paste" => "粘贴",
        "Cut" => "剪切",
        "Select all" => "全选",
        "Search by name or by keys (ex. \"cmd d\")" => "按名称或按键搜索（例如“cmd d”）",
        "Keybinding" => "键绑定",
        "Change keybinding" => "更改键绑定",
        "Open file" => "打开文件",
        "Open repository" => "打开仓库",
        "Open in Warp" => "在 Warp 中打开",
        "Open in editor" => "在编辑器中打开",
        "Copy link" => "复制链接",
        "Copy path" => "复制路径",
        "Copy URL" => "复制 URL",
        "Learn more" => "了解更多",
        "Get started" => "开始使用",
        "Finish" => "完成",
        "Dismiss" => "忽略",
        "Reset" => "重置",
        "Settings" => "设置",
        "Documentation" => "文档",
        "Feedback" => "反馈",
        "What's new" => "最新动态",
        "View Warp logs" => "查看 Warp 日志",
        "Switch team" => "切换团队",
        "Upgrade" => "升级",
        "Invite a friend" => "邀请好友",
        "Close other tabs" => "关闭其他标签页",
        "Ungroup tabs" => "取消标签页分组",
        "New tab in group" => "在组中创建新标签页",
        "Copy output" => "复制输出",
        "Copy filtered output" => "复制筛选后的输出",
        "Copy prompt" => "复制提示符",
        "Copy working directory" => "复制工作目录",
        "Copy git branch" => "复制 Git 分支",
        "Split pane right" => "向右拆分面板",
        "Split pane left" => "向左拆分面板",
        "Split pane down" => "向下拆分面板",
        "Split pane up" => "向上拆分面板",
        "Close pane" => "关闭面板",
        "Command search" => "命令搜索",
        "AI command search" => "AI 命令搜索",
        "Ask Warp AI" => "询问 Warp AI",
        "Save as workflow" => "保存为工作流",
        "Toggle block filter" => "切换块筛选",
        "Toggle bookmark" => "切换书签",
        "Insert into input" => "插入到输入框",
        "Show in Warp Drive" => "在 Warp Drive 中显示",
        "Copy as Markdown" => "复制为 Markdown",
        "Save as markdown file" => "保存为 Markdown 文件",
        "Attach to active session" => "附加到当前会话",
        "Copy plan ID" => "复制计划 ID",
        "No conversations yet" => "暂无会话",
        "No usage history" => "暂无用量记录",
        "No results found" => "未找到结果",
        "No results found." => "未找到结果。",
        "All" => "全部",
        "Last 24 hours" => "过去 24 小时",
        "Past 3 days" => "过去 3 天",
        "Last week" => "过去一周",
        "Pull Request" => "Pull Request",
        "Plan" => "计划",
        "Screenshot" => "截图",

        // Command palette and keybinding descriptions.
        "New File" => "新建文件",
        "Switch to next tab" => "切换到下一个标签页",
        "Switch to previous tab" => "切换到上一个标签页",
        "Create New Window" => "新建窗口",
        "Zoom In" => "放大",
        "Zoom Out" => "缩小",
        "Create new tab" => "新建标签页",
        "New Cloud Agent Tab" => "新建云端 Agent 标签页",
        "Create a new team notebook" => "新建团队笔记本",
        "Create a new personal notebook" => "新建个人笔记本",
        "Create a new team workflow" => "新建团队工作流",
        "Create a new personal workflow" => "新建个人工作流",
        "Create a new team folder" => "新建团队文件夹",
        "Create a new personal folder" => "新建个人文件夹",
        "Open Left Panel" => "打开左侧面板",
        "Toggle code review" => "切换代码审查",
        "Toggle Code Review" => "切换代码审查",
        "Toggle vertical tabs panel" => "切换垂直标签页面板",
        "Toggle Vertical Tabs Panel" => "切换垂直标签页面板",
        "Left Panel: Project explorer" => "左侧面板：项目资源管理器",
        "Left Panel: Agent conversations" => "左侧面板：Agent 会话",
        "Left Panel: Global search" => "左侧面板：全局搜索",
        "Toggle hidden files in Project Explorer" => "切换项目资源管理器中的隐藏文件",
        "Left Panel: Warp Drive" => "左侧面板：Warp Drive",
        "Toggle project explorer" => "切换项目资源管理器",
        "Project Explorer" => "项目资源管理器",
        "Open global search" => "打开全局搜索",
        "Global Search" => "全局搜索",
        "Toggle Warp Drive" => "切换 Warp Drive",
        "Toggle Agent conversation list view" => "切换 Agent 会话列表",
        "Agent conversation list view" => "Agent 会话列表",
        "Close focused panel" => "关闭当前面板",
        "Toggle command palette" => "切换命令面板",
        "Command Palette" => "命令面板",
        "Move tab left" => "向左移动标签页",
        "Move tab right" => "向右移动标签页",
        "Close Window" => "关闭窗口",
        "Close tabs to the right" => "关闭右侧标签页",
        "Toggle navigation palette" => "切换导航面板",
        "Navigation Palette" => "导航面板",
        "Create new team environment variables" => "新建团队环境变量",
        "Create new personal environment variables" => "新建个人环境变量",
        "Create a new personal prompt" => "新建个人提示词",
        "Create a new team prompt" => "新建团队提示词",
        "Copy current path" => "复制当前路径",
        "Open AI Rules" => "打开 AI 规则",
        "Open MCP Servers" => "打开 MCP 服务器",
        "Open Settings" => "打开设置",
        "Appearance..." => "外观…",
        "View Shared Blocks..." => "查看共享块…",
        "Configure Keyboard Shortcuts..." => "配置键盘快捷键…",
        "About Warp" => "关于 Warp",
        "Open Team Settings" => "打开团队设置",
        "Configure Warpify..." => "配置 Warpify…",
        "Open Settings: Appearance" => "打开设置：外观",
        "Open Settings: Shared Blocks" => "打开设置：共享块",
        "Open Settings: Keyboard Shortcuts" => "打开设置：键盘快捷键",
        "Open Settings: About" => "打开设置：关于",
        "Open Settings: Teams" => "打开设置：团队",
        "Open Settings: Privacy" => "打开设置：隐私",
        "Open Settings: Warpify" => "打开设置：Warpify",
        "Open Settings: AI" => "打开设置：AI",
        "Open Settings: Billing and usage" => "打开设置：账单与用量",
        "Open Settings: Code" => "打开设置：代码",
        "Open Settings: Referrals" => "打开设置：推荐",
        "Open Settings: Environments" => "打开设置：环境",
        "Open Settings: MCP Servers" => "打开设置：MCP 服务器",
        "Send feedback (opens external link)" => "发送反馈（打开外部链接）",
        "Join our Slack community (opens external link)" => "加入 Slack 社区（打开外部链接）",
        "View user docs (opens external link)" => "查看用户文档（打开外部链接）",
        "View privacy policy (opens external link)" => "查看隐私政策（打开外部链接）",
        "Invite People..." => "邀请他人…",
        "Close the current tab" => "关闭当前标签页",
        "Turn notifications on" => "开启通知",
        "Turn notifications off" => "关闭通知",
        "Launch configuration palette" => "启动配置面板",
        "Toggle Files Palette" => "切换文件面板",
        "Save new launch configuration" => "保存新的启动配置",
        "Search Warp Drive" => "搜索 Warp Drive",
        "Install update and relaunch" => "安装更新并重新启动",
        "View latest changelog" => "查看最新更新日志",
        "Toggle Warp AI" => "切换 Warp AI",
        "Edit Prompt" => "编辑提示词",
        "Attach Selected Block as Agent Context" => "将选中块附加为 Agent 上下文",
        "Attach Selected Text as Agent Context" => "将选中文本附加为 Agent 上下文",
        "Write current codebase index snapshot" => "写入当前代码库索引快照",
        "Initiate project for warp" => "为 Warp 初始化项目",
        "Add current folder as project" => "将当前文件夹添加为项目",
        "Selected block" => "选中块",
        "Move cursor up" => "向上移动光标",
        "Move cursor down" => "向下移动光标",
        "Move cursor left" => "向左移动光标",
        "Move cursor right" => "向右移动光标",
        "Move to beginning of line" => "移动到行首",
        "Move to end of line" => "移动到行尾",
        "Select up" => "向上选择",
        "Select down" => "向下选择",
        "Select left" => "向左选择",
        "Select right" => "向右选择",
        "Select line up" => "向上选择一行",
        "Select line down" => "向下选择一行",
        "Select to beginning of line" => "选择到行首",
        "Select to end of line" => "选择到行尾",
        "Move word left" => "向左移动一个单词",
        "Move word right" => "向右移动一个单词",
        "Select word left" => "向左选择一个单词",
        "Select word right" => "向右选择一个单词",
        "Delete word left" => "删除左侧单词",
        "Delete word right" => "删除右侧单词",
        "Delete to beginning of line" => "删除到行首",
        "Delete to end of line" => "删除到行尾",
        "Move to beginning of buffer" => "移动到文本开头",
        "Move to end of buffer" => "移动到文本末尾",
        "Select to beginning of buffer" => "选择到文本开头",
        "Select to end of buffer" => "选择到文本末尾",
        "Backspace" => "退格",
        "Enter" => "回车",
        "Indent" => "增加缩进",
        "Unindent" => "减少缩进",
        "Fold" => "折叠",
        "Unfold" => "展开",
        "Open command palette" => "打开命令面板",
        "This shortcut conflicts with other keybinds" => "此快捷键与其他键绑定冲突",
        "Add your own custom keybindings to existing actions below." => {
            "在下方为已有操作添加自定义键绑定。"
        }
        "Press new keyboard shortcut" => "按下新的键盘快捷键",
        "Use" => "使用",
        "to reference these keybindings in a side pane at anytime." => {
            "可随时在侧边面板中查看这些键绑定。"
        }
        "Default" => "默认",
        "Clear" => "清除",

        // Search filters and search-surface copy.
        "Search for a command" => "搜索命令",
        "Search your history, workflows, and more" => "搜索历史记录、工作流等内容",
        "Search history" => "搜索历史记录",
        "Search workflows" => "搜索工作流",
        "Search prompts" => "搜索提示词",
        "Search notebooks" => "搜索笔记本",
        "Search plans" => "搜索计划",
        "e.g. replace string in file" => "例如：替换文件中的字符串",
        "Search actions" => "搜索操作",
        "Search sessions" => "搜索会话",
        "Search tabs" => "搜索标签页",
        "Search conversations" => "搜索会话",
        "Search launch configurations" => "搜索启动配置",
        "Search objects in drive" => "搜索 Drive 中的对象",
        "Search environment variables" => "搜索环境变量",
        "Search prompt history" => "搜索提示词历史",
        "Search files" => "搜索文件",
        "Search commands" => "搜索命令",
        "Search blocks" => "搜索块",
        "Search code symbols" => "搜索代码符号",
        "Search AI rules" => "搜索 AI 规则",
        "Search code repos" => "搜索代码仓库",
        "Search diff sets" => "搜索差异集",
        "Search static slash commands" => "搜索静态斜杠命令",
        "Search skills" => "搜索技能",
        "Search base models" => "搜索基础模型",
        "Search full terminal use models" => "搜索完整终端使用模型",
        "Search conversations in current directory" => "搜索当前目录中的会话",
        "history" => "历史记录",
        "workflows" => "工作流",
        "prompts" => "提示词",
        "notebooks" => "笔记本",
        "plans" => "计划",
        "AI command suggestions" => "AI 命令建议",
        "actions" => "操作",
        "sessions" => "会话",
        "tabs" => "标签页",
        "conversations" => "会话",
        "launch configurations" => "启动配置",
        "environment variables" => "环境变量",
        "prompt history" => "提示词历史",
        "files" => "文件",
        "commands" => "命令",
        "blocks" => "块",
        "code" => "代码",
        "rules" => "规则",
        "code repos" => "代码仓库",
        "diff sets" => "差异集",
        "slash commands" => "斜杠命令",
        "skills" => "技能",
        "base models" => "基础模型",
        "full terminal use models" => "完整终端使用模型",
        "current directory conversations" => "当前目录中的会话",
        "Command Search" => "命令搜索",
        "I'm looking for..." => "我想查找……",
        "Example queries" => "示例查询",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{AppLanguage, current_language, set_language, text_owned};

    #[test]
    fn default_language_is_simplified_chinese() {
        assert_eq!(AppLanguage::default(), AppLanguage::SimplifiedChinese);
    }

    #[test]
    fn language_names_are_stable() {
        assert_eq!(AppLanguage::SimplifiedChinese.display_name(), "简体中文");
        assert_eq!(AppLanguage::English.display_name(), "English");
    }

    #[test]
    fn chinese_text_has_an_english_fallback() {
        assert_eq!(
            text_owned("untranslated test text"),
            "untranslated test text"
        );
    }

    #[test]
    fn language_switch_round_trips() {
        let original_language = current_language();

        set_language(AppLanguage::SimplifiedChinese);
        let chinese_text = text_owned("Settings");

        set_language(AppLanguage::English);
        let english_text = text_owned("Settings");

        set_language(original_language);

        assert_eq!(chinese_text, "设置");
        assert_eq!(english_text, "Settings");
    }
}
