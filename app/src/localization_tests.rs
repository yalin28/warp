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
    let labels = [
        ("Settings", "设置"),
        ("Open in external editor", "用外部编辑器打开"),
        ("Insert relative path", "插入相对路径"),
        ("Copy relative path", "复制相对路径"),
        ("Copy path", "复制路径"),
        ("cd to directory", "切换到此目录"),
        ("Edit prompt", "编辑提示符"),
        ("Same line prompt", "提示符与命令同一行"),
        ("Git Branch", "Git 分支"),
        ("cat 中文/README.md", "cat 中文/README.md"),
    ];
    let chinese = labels.map(|(label, _)| text_owned(label));

    set_language(AppLanguage::English);
    let english = labels.map(|(label, _)| text_owned(label));

    set_language(original_language);

    assert_eq!(chinese, labels.map(|(_, translation)| translation));
    assert_eq!(english, labels.map(|(label, _)| label));
}
