pub use ai_types::AIDocumentId;

pub const DEFAULT_PLANNING_DOCUMENT_TITLE: &str = "Planning document";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AIDocumentVersion(pub usize);

impl AIDocumentVersion {
    #[cfg(feature = "test-util")]
    pub fn new_for_test(version: usize) -> Self {
        Self(version)
    }

    pub fn next(&self) -> Self {
        Self(self.0 + 1)
    }
}

impl std::fmt::Display for AIDocumentVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "v{}", self.0)
    }
}

impl Default for AIDocumentVersion {
    fn default() -> Self {
        Self(1)
    }
}
