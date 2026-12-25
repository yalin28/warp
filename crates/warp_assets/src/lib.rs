use std::borrow::Cow;

use anyhow::{Result, anyhow};
use rust_embed::RustEmbed;
use warpui_core::AssetProvider;

// Keep the include paths in sync with BUNDLED_ASSETS_DIR and ASYNC_ASSETS_DIR.
#[derive(Clone, Copy, RustEmbed)]
#[folder = "../../app/assets"]
#[include = "bundled/**"]
#[include = "async/**"]
// Web fetches these on demand. Headless builds and Lite's fixed light theme don't use
// the onboarding, promotion or background images.
#[cfg_attr(
    any(target_family = "wasm", feature = "standalone", feature = "warp_lite"),
    exclude = "async/**"
)]
pub struct Assets;

impl AssetProvider for Assets {
    fn get(&self, path: &str) -> Result<Cow<'_, [u8]>> {
        <Assets as RustEmbed>::get(path)
            .map(|f| f.data)
            .ok_or_else(|| anyhow!("no asset exists at path {}", path))
    }
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
