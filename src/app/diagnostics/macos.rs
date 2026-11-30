//! Read-only managed-app diagnostics. Never mount, prepare, launch or create keys.
use super::*;
use crate::core::contracts::diagnostic::{Check, Compatibility, Detail, PreparationState, Verdict};
use crate::napcat::{
    doctor::PlatformReport,
    install::{catalog::Release, macos::source},
    runtime::macos::{compatibility, deploy},
};
use crate::storage::state::Registry;

pub(super) fn inspect(
    store: &Store,
    registry: &Registry,
    instance: Option<&Instance>,
    release: &Release,
    deadline: Instant,
) -> Result<PlatformReport> {
    crate::core::deadline::check(deadline)?;
    let supported_version =
        crate::napcat::runtime::macos::release::lookup(&release.version).is_ok();
    let (state, code) = if !supported_version {
        (PreparationState::Unavailable, "VERSION_UNSUPPORTED")
    } else {
        match deployment(store, registry, instance, deadline) {
            Ok(value) => value,
            Err(error) => (PreparationState::Unavailable, error.code),
        }
    };
    let available = !matches!(&state, PreparationState::Unavailable);
    let compatibility = if supported_version {
        match assess(store, &release.version) {
            Ok(value) => value,
            Err(error) => Compatibility {
                state: Verdict::Unknown,
                reason: error.code.into(),
                key_fingerprint: None,
                evidence: vec![],
            },
        }
    } else {
        Compatibility {
            state: Verdict::Unsupported,
            reason: "VERSION_UNSUPPORTED".into(),
            key_fingerprint: None,
            evidence: vec![],
        }
    };
    let (qq_version, qq_build) = local_qq_metadata()
        .unwrap_or_else(|| (source::QQ_VERSION.to_owned(), source::QQ_BUILD.to_owned()));
    let can_start = available && compatibility.state != Verdict::Unsupported;
    crate::core::deadline::check(deadline)?;
    Ok(PlatformReport {
        checks: vec![
            Check::Detail(Detail::ManagedQq {
                state,
                qq_version,
                qq_build,
                source_sha256: source::DMG_SHA256.into(),
                code: code.into(),
            }),
            Check::Detail(Detail::Compatibility {
                result: compatibility,
            }),
        ],
        can_start,
    })
}

fn local_qq_metadata() -> Option<(String, String)> {
    let app = std::env::var_os("QQ_CLI_QQ_APP")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(source::SYSTEM_QQ_APP));
    let bytes = std::fs::read(app.join("Contents/Resources/app/package.json")).ok()?;
    let value: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    let version = value.get("version")?.as_str()?.to_owned();
    let build = value.get("buildVersion")?.as_str()?.to_owned();
    if version.is_empty() || build.is_empty() {
        return None;
    }
    Some((version, build))
}

fn assess(store: &Store, version: &str) -> Result<Compatibility> {
    if !compatibility::has_evidence(store)? {
        return compatibility::assessment_for(store, None, version);
    }
    let refs = References::for_store(store);
    compatibility::assessment_for(store, Some(&refs), version)
}

fn deployment(
    store: &Store,
    registry: &Registry,
    instance: Option<&Instance>,
    deadline: Instant,
) -> Result<(PreparationState, &'static str)> {
    let Some(instance) = instance else {
        return Ok((PreparationState::Required, "QQ_PREPARATION_REQUIRED"));
    };
    if !deploy::has_record(store, instance)? {
        return Ok((PreparationState::Required, "QQ_PREPARATION_REQUIRED"));
    }
    let installation = registry
        .installations
        .iter()
        .find(|v| v.id == instance.installation_id)
        .ok_or_else(crate::core::error::AppError::storage)?;
    let refs = References::for_store(store);
    crate::napcat::install::installation::verify(store, installation, &refs, deadline)?;
    match deploy::completed_target(store, &refs, instance, deadline)? {
        Some(_) => Ok((PreparationState::Prepared, "QQ_DEPLOYMENT_VERIFIED")),
        None => Ok((PreparationState::Required, "QQ_PREPARATION_REQUIRED")),
    }
}
