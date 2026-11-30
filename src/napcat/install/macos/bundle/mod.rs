//! Dedicated macOS QQ.app copy, entry patching, dynamic inside-out signing, and verification.
pub mod artifact;
pub mod signing;

pub use artifact::Artifact;
pub use signing::{SigningPlan, SigningTarget, sign_bundle};

use crate::core::error::{AppError, Result};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

const PACKAGE: &str = "Contents/Resources/app/package.json";

/// Copy a macOS `.app` bundle into a new destination directory.
/// Prefers APFS clonefile (`cp -cR`) for near-instant zero-copy creation on the
/// same volume, falling back to `ditto` across volumes (e.g., from a mounted DMG).
pub fn copy_app(source: &Path, destination: &Path, deadline: Instant) -> Result<()> {
    crate::core::deadline::check(deadline)?;
    let source = source.canonicalize().map_err(|_| copy_failed())?;
    if !source.is_dir() || destination.exists() {
        return Err(copy_failed());
    }
    let parent = destination.parent().ok_or_else(copy_failed)?;
    if !parent.is_dir() {
        return Err(copy_failed());
    }
    let cloned = Command::new("/bin/cp")
        .args(["-cR"])
        .arg(&source)
        .arg(destination)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());

    if !cloned {
        if destination.exists() {
            let _ = std::fs::remove_dir_all(destination);
        }
        crate::core::deadline::check(deadline)?;
        let status = Command::new("/usr/bin/ditto")
            .arg(&source)
            .arg(destination)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|_| copy_failed())?;
        if !status.success() {
            return Err(copy_failed());
        }
    }

    crate::core::deadline::check(deadline)?;
    // Ensure copied DMG files are user-writable for package.json edits and codesign.
    let chmod = Command::new("/bin/chmod")
        .args(["-R", "u+w"])
        .arg(destination)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|_| copy_failed())?;
    if !chmod.success() {
        return Err(copy_failed());
    }

    // Best-effort strip of Gatekeeper quarantine attribute if present.
    let _ = Command::new("/usr/bin/xattr")
        .args(["-dr", "com.apple.quarantine"])
        .arg(destination)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    crate::core::deadline::check(deadline)
}

/// Patch `Contents/Resources/app/package.json` in a dedicated `QQ.app` copy after
/// verifying its current content matches `expected_source_digest`.
pub fn write_package_json(
    app_root: &Path,
    expected_source_digest: &str,
    new_bytes: &[u8],
    deadline: Instant,
) -> Result<()> {
    crate::core::deadline::check(deadline)?;
    if new_bytes.len() > 2 * 1024 * 1024 {
        return Err(bundle_changed());
    }
    let target = app_root.join(PACKAGE);
    let actual_digest = artifact::hash_file(&target, deadline)?;
    if actual_digest != expected_source_digest {
        return Err(bundle_changed());
    }
    std::fs::write(&target, new_bytes).map_err(|_| bundle_changed())?;
    crate::core::deadline::check(deadline)
}

/// Enumerate executable regular files inside a deployed `.app` bundle (without following symlinks).
pub(crate) fn execution_paths(app_root: &Path, deadline: Instant) -> Result<Vec<PathBuf>> {
    crate::core::deadline::check(deadline)?;
    let root = app_root.canonicalize().map_err(|_| bundle_changed())?;
    let mut paths = Vec::new();
    collect_executables(&root, &mut paths, deadline)?;
    Ok(paths)
}

fn collect_executables(dir: &Path, out: &mut Vec<PathBuf>, deadline: Instant) -> Result<()> {
    crate::core::deadline::check(deadline)?;
    for entry in std::fs::read_dir(dir).map_err(|_| bundle_changed())? {
        let entry = entry.map_err(|_| bundle_changed())?;
        let path = entry.path();
        let meta = std::fs::symlink_metadata(&path).map_err(|_| bundle_changed())?;
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            collect_executables(&path, out, deadline)?;
        } else if meta.is_file() && meta.permissions().mode() & 0o111 != 0 {
            out.push(path);
        }
    }
    Ok(())
}

fn copy_failed() -> AppError {
    AppError::new(
        "MACOS_BUNDLE_COPY_FAILED",
        "Failed to create a dedicated macOS QQ.app copy.",
        3,
    )
}

fn bundle_changed() -> AppError {
    AppError::new(
        "MACOS_BUNDLE_CHANGED",
        "Dedicated macOS application bundle is missing or modified.",
        3,
    )
}
