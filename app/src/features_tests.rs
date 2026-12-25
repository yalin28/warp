use std::collections::HashSet;

use super::{FeatureFlag, apply_channel_defaults};

#[test]
fn lite_release_keeps_window_features_without_remote_integrations() {
    let mut flags = HashSet::from([
        FeatureFlag::WarpLite,
        FeatureFlag::GithubPrPromptChip,
        FeatureFlag::SshRemoteServer,
    ]);
    apply_channel_defaults(&mut flags, true);
    assert!(!flags.contains(&FeatureFlag::GithubPrPromptChip));
    assert!(!flags.contains(&FeatureFlag::SshRemoteServer));
    #[cfg(target_os = "macos")]
    assert!(flags.contains(&FeatureFlag::DragTabsToWindows));
}

#[cfg(not(windows))]
#[test]
fn normal_release_still_supports_ssh_remote_server() {
    let mut flags = HashSet::new();
    apply_channel_defaults(&mut flags, true);
    assert!(flags.contains(&FeatureFlag::SshRemoteServer));
}
