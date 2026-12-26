//! Lock poisoning: PHP has none, so a poisoned lock's data is used as
//! the panic left it.
//!
//! Upstream: none

use std::sync::{Mutex, MutexGuard, PoisonError};

/// The guard of `mutex`.
#[expect(
    clippy::disallowed_methods,
    reason = "a panic in another thread leaves the data usable, as PHP has no poisoning"
)]
pub fn lock<T: ?Sized>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
