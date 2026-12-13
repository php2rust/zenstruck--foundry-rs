//! Lock poisoning: PHP has none, so a poisoned lock's data is used as
//! the panic left it.
//!
//! Upstream: none

use std::sync::PoisonError;

/// The guard of a poisoned lock.
#[expect(
    clippy::disallowed_methods,
    reason = "a panic in another thread leaves the data usable, as PHP has no poisoning"
)]
pub fn ignore_poison<T>(error: PoisonError<T>) -> T {
    error.into_inner()
}
