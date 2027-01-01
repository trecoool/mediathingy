//! What every module uses: results whose error is shown in the page, and locks.
use std::sync::{Mutex, MutexGuard, PoisonError};

pub type Res<T> = Result<T, String>;

pub fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// A panic elsewhere does not block what comes after: values are replaced whole, never left half changed.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
