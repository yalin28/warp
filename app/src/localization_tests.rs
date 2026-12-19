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
