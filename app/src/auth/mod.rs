pub mod auth_manager;
mod auth_override_warning_body;
pub mod auth_override_warning_modal;
mod auth_view_body;
pub mod auth_view_modal;
mod auth_view_shared_helpers;
mod login_error_modal;
mod login_failure_notification;
pub mod login_slide;
pub mod needs_sso_link_view;
pub mod paste_auth_token_modal;
mod user_properties;
pub use warp_server_auth::{auth_state, credentials, user, user_uid};
#[cfg(target_family = "wasm")]
pub mod web_handoff;

pub use auth_manager::AuthManager;
pub use auth_state::AuthStateProvider;
pub use login_failure_notification::LoginFailureReason;
#[cfg(feature = "tui")]
use url::Url;
pub use user_uid::UserUid;
#[cfg(any(test, feature = "tui"))]
use warp_core::channel::ChannelState;
use warpui::AppContext;

pub fn init(app: &mut AppContext) {
    auth_view_modal::init(app);
    auth_view_body::init(app);
    auth_override_warning_body::init(app);
    login_slide::init(app);
    paste_auth_token_modal::init(app);
}

/// Returns the configured Warp web logout URL.
///
/// Keep this derived from the channel's server root so local and non-production
/// builds log out of the same web session they use for authentication.
#[cfg(any(test, feature = "tui"))]
pub fn web_logout_url() -> String {
    format!(
        "{}/logout",
        ChannelState::server_root_url().trim_end_matches('/')
    )
}

/// Returns the configured Warp web logout URL with a validated browser continuation.
///
/// TUI logout only continues to the same Warp web origin's device page. This
/// keeps the logout endpoint from becoming an open redirect if an unexpected
/// device-authorization response reaches the client.
#[cfg(feature = "tui")]
pub fn web_logout_url_with_continue(continue_url: &str) -> Option<String> {
    let mut logout_url =
        Url::parse(&web_logout_url()).expect("configured Warp web logout URL must be valid");
    let continue_url = Url::parse(continue_url).ok()?;
    let has_required_query = continue_url
        .query_pairs()
        .any(|(key, value)| key == "user_code" && !value.is_empty())
        && continue_url
            .query_pairs()
            .any(|(key, value)| key == "source" && value == "warp-agent-cli");
    if continue_url.origin() != logout_url.origin()
        || continue_url.path() != "/device"
        || !continue_url.username().is_empty()
        || continue_url.password().is_some()
        || continue_url.fragment().is_some()
        || !has_required_query
    {
        return None;
    }
    logout_url
        .query_pairs_mut()
        .append_pair("continue", continue_url.as_str());
    Some(logout_url.into())
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
