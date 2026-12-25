use super::Assets;

#[test]
fn shell_assets_are_available_and_images_follow_the_target() {
    for script in ["zsh_body.sh", "bash_body.sh", "fish.sh"] {
        assert!(Assets::get(&format!("bundled/bootstrap/{script}")).is_some());
    }
    let images = Assets::iter().find(|path| path.starts_with("async/") && path.ends_with(".png"));
    if cfg!(any(
        target_family = "wasm",
        feature = "standalone",
        feature = "warp_lite"
    )) {
        assert!(images.is_none());
    } else {
        let image = images.expect("normal GUI builds need background and onboarding images");
        assert!(!Assets::get(&image).unwrap().data.is_empty());
    }
}
