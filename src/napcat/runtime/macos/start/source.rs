//! Scoped macOS QQ source resolution: uses local `/Applications/QQ.app` when
//! installed, otherwise mounts the cached/official DMG and detaches on Drop.
use super::*;
use crate::napcat::install::macos::source::Source;

pub(super) fn with_source<T>(
    context: &Context<'_, impl Credentials>,
    deadline: Instant,
    operation: impl FnOnce(&Source, Instant) -> Result<T>,
) -> Result<T> {
    let _lock = crate::storage::state::Lock::acquire(
        context.store.root(),
        "qq-source.lock",
        deadline,
        "QQ_SOURCE_BUSY",
    )?;
    let source = Source::resolve(context.store, None, deadline)?;
    operation(&source, deadline)
}
