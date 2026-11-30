//! Read-only launch inputs. Successful inspection is not a process launch permit.
use std::collections::HashSet;
use std::time::Instant;

use crate::core::error::{AppError, Result};
use crate::napcat::compatibility::{self, Key, Verdict, Witness};
use crate::napcat::doctor::Probe;
use crate::napcat::install::catalog::Release;
use crate::napcat::qq::Application;
use crate::storage::state::{Installation, Registry, Store, Transaction};

/// Contains private paths; never expose this as CLI output or serialize it.
/// The caller must retain the lifecycle lock and recheck loaded files before dispatch.
pub struct Inputs {
    installation: Installation,
    application: Application,
    compatibility: Key,
}
impl Inputs {
    pub fn installation(&self) -> &Installation {
        &self.installation
    }
    pub fn application(&self) -> &Application {
        &self.application
    }
    pub fn compatibility(&self) -> &Key {
        &self.compatibility
    }

    /// Reinspect under the caller's existing lifecycle transaction. The closure
    /// cannot be invoked with stale inputs or outside that transaction's lifetime.
    /// This guards input identity only; runtime/intent/native handle gates remain
    /// mandatory, and external file writers are not excluded by the state lock.
    pub fn with_revalidated<T>(
        &self,
        transaction: &Transaction<'_>,
        release: &Release,
        witnesses: &[Witness],
        probe: &impl Probe,
        deadline: Instant,
        operation: impl FnOnce(&Transaction<'_>, &Inputs) -> Result<T>,
    ) -> Result<T> {
        let fresh = inspect(
            transaction.store(),
            &transaction.registry,
            release,
            witnesses,
            probe,
            deadline,
        )?;
        if self.compatibility != fresh.compatibility
            || self.application.executable != fresh.application.executable
            || self.installation.id != fresh.installation.id
            || self.installation.version != fresh.installation.version
            || self.installation.digest != fresh.installation.digest
            || self.installation.directory != fresh.installation.directory
        {
            return Err(AppError::new(
                "START_INPUTS_CHANGED",
                "Startup inputs changed after inspection; no guarded operation was invoked.",
                4,
            ));
        }
        crate::core::deadline::check(deadline)?;
        operation(transaction, &fresh)
    }
}

pub fn inspect(
    store: &Store,
    registry: &Registry,
    release: &Release,
    witnesses: &[Witness],
    probe: &impl Probe,
    deadline: Instant,
) -> Result<Inputs> {
    inspect_inner(store, registry, release, witnesses, probe, deadline, false)
}

/// Inspect immutable inputs for an explicitly requested first startup trial.
/// This produces no persistent positive compatibility evidence.
pub fn inspect_trial(
    store: &Store,
    registry: &Registry,
    release: &Release,
    witnesses: &[Witness],
    probe: &impl Probe,
    deadline: Instant,
) -> Result<Inputs> {
    inspect_inner(store, registry, release, witnesses, probe, deadline, true)
}

fn inspect_inner(
    store: &Store,
    registry: &Registry,
    release: &Release,
    witnesses: &[Witness],
    probe: &impl Probe,
    deadline: Instant,
    requested_trial: bool,
) -> Result<Inputs> {
    crate::core::deadline::check(deadline)?;
    let packages = registry
        .installations
        .iter()
        .filter(|item| {
            item.version.strip_prefix('v').unwrap_or(&item.version)
                == release
                    .version
                    .strip_prefix('v')
                    .unwrap_or(&release.version)
        })
        .collect::<Vec<_>>();
    if packages.is_empty() {
        return Err(AppError::new(
            "INSTALLATION_NOT_FOUND",
            "The requested release has no registered installation; install it before launching.",
            4,
        ));
    }
    if packages.len() != 1 {
        return Err(AppError::new("INSTALLATION_AMBIGUOUS", "The requested release has multiple registered installations; no launch input was selected.", 4)
            .with_details(crate::core::contracts::failure::Details::Installations {installation_ids:packages.iter().map(|item|item.id.clone()).collect()}));
    }
    let installation = packages[0];
    if !release.matches_digest(&installation.digest)
        || registry
            .installations
            .iter()
            .filter(|item| item.id == installation.id)
            .count()
            != 1
    {
        return Err(AppError::new(
            "INSTALLATION_MODIFIED",
            "Registered artifact identity does not match the release.",
            4,
        ));
    }
    crate::core::deadline::check(deadline)?;
    probe.artifact(store, installation, deadline)?;
    crate::core::deadline::check(deadline)?;
    let paths = probe.qq_paths()?;
    if paths.len() > 16 {
        return Err(AppError::new(
            "QQ_DISCOVERY_LIMIT",
            "QQ installation discovery exceeded its bounded candidate set; no launch input was selected.",
            4,
        ));
    }
    let mut seen = HashSet::new();
    let mut applications = Vec::new();
    for path in paths {
        crate::core::deadline::check(deadline)?;
        if !path.is_absolute() {
            return Err(AppError::new(
                "QQ_METADATA_INVALID",
                "QQ discovery returned an unverifiable installation location.",
                4,
            ));
        }
        // Same source may be reported by multiple registry views. This is metadata
        // deduplication only, never discovery or adoption of running QQ processes.
        if seen.insert(path.to_string_lossy().to_lowercase()) {
            applications.push(probe.inspect_qq(&path, deadline)?);
        }
    }
    crate::core::deadline::check(deadline)?;
    if applications.is_empty() {
        return Err(AppError::new(
            "QQ_NOT_FOUND",
            "No verifiable local QQ installation was discovered.",
            4,
        ));
    }
    if applications.len() != 1 {
        return Err(AppError::new(
            "QQ_INSTALLATION_AMBIGUOUS",
            "Multiple QQ installations were discovered; no launch input was selected.",
            4,
        )
        .with_details(crate::core::contracts::failure::Details::QqInstallations {
            qq_installation_ids: applications.iter().map(|item| item.id.clone()).collect(),
        }));
    }
    let _ = requested_trial;
    let application = applications.pop().ok_or_else(AppError::storage)?;
    let key = Key::from_installation(probe.host(), release, &application).unwrap_or_else(|| Key {
        host: probe.host(),
        mode: "framework_native".into(),
        napcat_version: release.version.clone(),
        commit: release.commit.clone(),
        archive_sha256: installation.digest.clone(),
        launcher_sha256: String::new(),
        loader_sha256: String::new(),
        qq_version: application.version.clone(),
        qq_installation_id: application.id.clone(),
        qq_build: application.build.clone(),
        qq_architecture: application.architecture.clone(),
        qq_fingerprint: application.fingerprint.clone(),
    });
    let assessment = compatibility::evaluate(&key, witnesses);
    if assessment.state == Verdict::Unsupported {
        return Err(AppError::new(
            "COMPATIBILITY_UNSUPPORTED",
            "This platform or software combination is unsupported.",
            4,
        )
        .with_details(crate::core::contracts::failure::Details::Compatibility {
            reason: assessment.reason.into(),
            key_fingerprint: key.fingerprint(),
            evidence: assessment.evidence,
        }));
    }
    crate::core::deadline::check(deadline)?;
    Ok(Inputs {
        installation: installation.clone(),
        application,
        compatibility: key,
    })
}
