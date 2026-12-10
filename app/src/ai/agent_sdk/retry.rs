//! Test re-exports of the shared HTTP retry helpers. Production call sites use
//! [`crate::server::retry_strategies`] directly.

#[cfg(test)]
pub(crate) use crate::server::retry_strategies::{
    MAX_ATTEMPTS, is_transient_http_error, with_bounded_retry,
};

#[cfg(test)]
#[path = "retry_tests.rs"]
mod tests;
