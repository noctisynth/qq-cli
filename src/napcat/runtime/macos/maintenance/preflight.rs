//! Read-only target and source verification before any maintenance/stop intent.
use super::*;
use crate::napcat::{
    install::{installation, macos::source::Source},
    runtime::macos::release,
};

pub(super) fn verify(
    context: &start::Context<'_, impl Credentials>,
    current: &Instance,
    original: &Installation,
    target: &Installation,
    _trial: bool,
    deadline: Instant,
) -> Result<()> {
    for installed in [original, target] {
        let release = release::lookup(&installed.version)?;
        if installed.version != release.version || !release.matches_digest(&installed.digest) {
            return Err(version_intent::conflict());
        }
        installation::verify(context.store, installed, context.references, deadline)?;
    }
    if original.id == target.id {
        return Ok(());
    }
    Source::preflight_available(context.store, deadline)?;
    if matches!(current.state.as_str(), "ready" | "login_required") {
        let tx = context.store.transaction(deadline)?;
        super::super::run::reopen_service(&tx, context.references, current, original, deadline)?;
        tx.verify_lock()?;
    }
    Ok(())
}
