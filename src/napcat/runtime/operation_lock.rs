//! Shared lifecycle lock; always acquired before short state transactions.
use std::time::Instant;

use crate::core::error::Result;
use crate::storage::state::{Lock, Store};

pub(crate) fn acquire(store: &Store, deadline: Instant) -> Result<Lock> {
    crate::core::deadline::check(deadline)?;
    Lock::acquire(store.root(), "startup.lock", deadline, "START_BUSY")
}
