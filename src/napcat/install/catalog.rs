//! Recommended upstream pins with full digest checks, plus explicit semver versions.
use crate::core::error::{AppError, Result};
use crate::napcat::install::archive::Expected;

#[derive(Clone)]
pub struct Release {
    pub version: String,
    pub commit: String,
    pub url: String,
    pub archive: Expected,
    /// Informational provenance annotation; neither legal permission nor launch authority.
    pub authorization_evidence: Option<&'static str>,
}

impl Release {
    pub fn matches_digest(&self, digest: &str) -> bool {
        self.archive
            .sha256
            .as_deref()
            .is_none_or(|expected| expected == digest)
    }
}

mod pins;

pub fn lookup(version: &str) -> Result<Release> {
    let trimmed = version.strip_prefix('v').unwrap_or(version);
    if let Some(pin) = match trimmed {
        "4.18.42" => Some(pins::V4_18_42),
        "4.18.41" => Some(pins::V4_18_41),
        "4.18.38" => Some(pins::V4_18_38),
        "4.18.37" => Some(pins::V4_18_37),
        _ => None,
    } {
        return Ok(Release {
            version: pin.version.into(),
            commit: pin.commit.into(),
            url: pin.url.into(),
            archive: Expected {
                bytes: Some(pin.bytes),
                sha256: Some(pin.sha256.into()),
                files: Some(pin.files),
                required: pin
                    .required
                    .iter()
                    .map(|(p, h)| ((*p).into(), (*h).into()))
                    .collect(),
            },
            // FACT-002: unchanged custom license; download and provenance do not establish permission.
            authorization_evidence: None,
        });
    }
    if !is_explicit_semver(trimmed) {
        return Err(AppError::new(
            "VERSION_UNSUPPORTED",
            "Specify an explicit semantic version (for example v4.18.42); latest and malformed versions are not accepted.",
            4,
        ));
    }
    let normalized = format!("v{trimmed}");
    Ok(Release {
        url: format!(
            "https://github.com/noctisynth/NapCatQQ/releases/download/{normalized}/NapCat.Framework.zip"
        ),
        version: normalized,
        commit: String::new(),
        archive: Expected {
            bytes: None,
            sha256: None,
            files: None,
            required: Vec::new(),
        },
        authorization_evidence: None,
    })
}

fn is_explicit_semver(value: &str) -> bool {
    if value.is_empty() || value.len() > 64 {
        return false;
    }
    let (core, pre) = match value.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (value, None),
    };
    let parts: Vec<&str> = core.split('.').collect();
    if parts.len() != 3
        || parts
            .iter()
            .any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()))
    {
        return false;
    }
    if let Some(pre) = pre
        && (pre.is_empty()
            || pre.split('.').any(|seg| {
                seg.is_empty() || !seg.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            }))
    {
        return false;
    }
    true
}
