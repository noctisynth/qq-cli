//! Flexible macOS QQ application source: prefers local `/Applications/QQ.app`,
//! falling back to a local or downloaded official DMG mounted via standard `hdiutil`.
use crate::core::error::{AppError, Result};
use crate::napcat::qq::{Application, macos};
use crate::storage::state::Store;
use std::path::{Path, PathBuf};
use std::time::Instant;

pub mod image;

/// Recommended fallback DMG used when no local `/Applications/QQ.app` is installed.
pub const DMG_URL: &str =
    "https://qqdl.gtimg.cn/qqfile/QQNTV2/9.9.36/release/837fcb63/QQ_7.0.2_260924_01.dmg";
pub const DMG_BYTES: u64 = 488_441_429;
pub const DMG_SHA256: &str = "d270b78f0b210532637076532a883dc8659851b6daa92451983985ab9f3216f0";
pub const QQ_VERSION: &str = "7.0.2-53644";
pub const QQ_BUILD: &str = "53644";
pub const SYSTEM_QQ_APP: &str = "/Applications/QQ.app";

/// Validated macOS QQ.app source directory. If backed by a mounted DMG, the
/// image is detached automatically when `Source` is dropped.
pub struct Source {
    root: PathBuf,
    application: Application,
    _mounted: Option<image::MountedDmg>,
}

impl Source {
    /// Inspect an existing `QQ.app` bundle directory (system install, mounted DMG,
    /// or test fixture). Validates arm64 Mach-O payloads and `package.json` metadata
    /// without pinning a single QQ version.
    pub fn inspect(root: &Path, deadline: Instant) -> Result<Self> {
        crate::core::deadline::check(deadline)?;
        let canonical = root.canonicalize().map_err(|_| unsupported())?;
        if !canonical.is_dir() || canonical.extension().is_none_or(|ext| ext != "app") {
            return Err(unsupported());
        }
        let application = macos::inspect(&canonical.join("Contents/MacOS/QQ"), deadline)?;
        if application.architecture != "aarch64" {
            return Err(unsupported());
        }
        Ok(Self {
            root: canonical,
            application,
            _mounted: None,
        })
    }

    /// Inspect the local `/Applications/QQ.app` (or `QQ_CLI_QQ_APP` if set) if present.
    pub fn installed(deadline: Instant) -> Result<Option<Self>> {
        let candidate = std::env::var_os("QQ_CLI_QQ_APP")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(SYSTEM_QQ_APP));
        if !candidate.exists() {
            return Ok(None);
        }
        Self::inspect(&candidate, deadline).map(Some)
    }

    /// Mount a DMG read-only via `hdiutil` and inspect its `QQ.app`.
    pub fn open_dmg(dmg: &Path, deadline: Instant) -> Result<Self> {
        let mounted = image::MountedDmg::attach(dmg, deadline)?;
        let app_root = mounted.mount_point().join("QQ.app");
        let mut source = Self::inspect(&app_root, deadline)?;
        source._mounted = Some(mounted);
        Ok(source)
    }

    /// Resolve a usable QQ source:
    /// 1. Explicit local `.app` or `.dmg` path if provided;
    /// 2. Local `/Applications/QQ.app` (or `QQ_CLI_QQ_APP`) if installed and valid;
    /// 3. Cached or downloaded official DMG mounted via `hdiutil`.
    pub fn resolve(store: &Store, from: Option<&Path>, deadline: Instant) -> Result<Self> {
        if let Some(path) = from {
            return if path.is_dir() {
                Self::inspect(path, deadline)
            } else {
                Self::open_dmg(path, deadline)
            };
        }
        if let Ok(Some(installed)) = Self::installed(deadline) {
            return Ok(installed);
        }
        let image = image::acquire::acquire(store, None, deadline)?;
        Self::open_dmg(image.path(), deadline)
    }

    /// Check that a QQ source is available before stopping an existing instance.
    pub fn preflight_available(store: &Store, deadline: Instant) -> Result<()> {
        if let Ok(Some(_)) = Self::installed(deadline) {
            return Ok(());
        }
        image::acquire::acquire(store, None, deadline)?;
        Ok(())
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn application(&self) -> &Application {
        &self.application
    }

    pub fn package_bytes(&self, deadline: Instant) -> Result<Vec<u8>> {
        crate::core::deadline::check(deadline)?;
        let path = self.root.join("Contents/Resources/app/package.json");
        let meta = std::fs::metadata(&path).map_err(|_| unsupported())?;
        if !meta.is_file() || meta.len() > 1024 * 1024 {
            return Err(unsupported());
        }
        std::fs::read(&path).map_err(|_| unsupported())
    }
}

fn unsupported() -> AppError {
    AppError::new(
        "QQ_SOURCE_UNSUPPORTED",
        "QQ source is not a valid native Apple Silicon QQ.app bundle.",
        4,
    )
}
