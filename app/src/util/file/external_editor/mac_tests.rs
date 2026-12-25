use std::path::Path;

use url::Url;
use warp_util::path::LineAndColumnArg;

use super::{Editor, is_warp_bundle};

#[test]
fn editor_url_preserves_special_characters_and_position() {
    let path = Path::new("/tmp/中文 项目/例#子?100%20.rs");
    let position = LineAndColumnArg {
        line_num: 7,
        column_num: Some(12),
    };
    for editor in [Editor::Cursor, Editor::VSCode, Editor::Zed] {
        let (_, args) = editor.command_executable_and_arguments(Some(position), path);
        let url = Url::parse(&args[0]).unwrap();
        assert!(url.query().is_none() && url.fragment().is_none());
        assert_eq!(
            urlencoding::decode(url.path()).unwrap(),
            "/tmp/中文 项目/例#子?100%20.rs:7:12"
        );
    }
}

#[test]
fn is_warp_bundle_recognises_warp_channels() {
    assert!(is_warp_bundle("dev.warp.Warp"));
    assert!(is_warp_bundle("dev.warp.WarpDev"));
    assert!(is_warp_bundle("dev.warp.WarpPreview"));
    assert!(is_warp_bundle("dev.warp.WarpLite"));
}

#[test]
fn is_warp_bundle_rejects_other_apps() {
    assert!(!is_warp_bundle("com.microsoft.VSCode"));
    assert!(!is_warp_bundle("com.apple.TextEdit"));
    assert!(!is_warp_bundle("dev.zed.Zed"));
    assert!(!is_warp_bundle("invalid"));
    assert!(!is_warp_bundle(""));
}
