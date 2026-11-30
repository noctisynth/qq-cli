//! DMG verification and standard hdiutil mount guard.
pub mod acquire;

use crate::core::error::{AppError, Result};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Instant,
};

pub struct Image {
    path: PathBuf,
    size: u64,
    digest: String,
}

impl Image {
    pub fn inspect(path: &Path, deadline: Instant) -> Result<Self> {
        Self::inspect_expected(path, super::DMG_BYTES, super::DMG_SHA256, deadline)
    }

    pub(crate) fn inspect_expected(
        path: &Path,
        bytes: u64,
        digest: &str,
        deadline: Instant,
    ) -> Result<Self> {
        crate::core::deadline::check(deadline)?;
        let canonical = path.canonicalize().map_err(|_| invalid())?;
        let mut file = File::open(&canonical).map_err(|_| invalid())?;
        let meta = file.metadata().map_err(|_| invalid())?;
        if !meta.is_file() || meta.len() != bytes {
            return Err(invalid());
        }
        let mut hash = Sha256::new();
        let mut buffer = [0u8; 65536];
        let mut read_bytes = 0u64;
        loop {
            crate::core::deadline::check(deadline)?;
            let n = file.read(&mut buffer).map_err(|_| invalid())?;
            if n == 0 {
                break;
            }
            hash.update(&buffer[..n]);
            read_bytes += n as u64;
        }
        if read_bytes != bytes || format!("{:x}", hash.finalize()) != digest {
            return Err(invalid());
        }
        Ok(Self {
            path: canonical,
            size: bytes,
            digest: digest.into(),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn size(&self) -> u64 {
        self.size
    }

    pub fn digest(&self) -> &str {
        &self.digest
    }
}

/// RAII wrapper around a read-only `hdiutil attach` mount point.
/// Detaches automatically on Drop so test or runtime failures leave no orphan DMGs.
pub struct MountedDmg {
    _dir: tempfile::TempDir,
    mount_point: PathBuf,
}

impl MountedDmg {
    pub fn attach(dmg: &Path, deadline: Instant) -> Result<Self> {
        crate::core::deadline::check(deadline)?;
        let canonical = dmg.canonicalize().map_err(|_| invalid())?;
        if !canonical.is_file() {
            return Err(invalid());
        }
        let dir = tempfile::Builder::new()
            .prefix("qq-cli-dmg-")
            .tempdir()
            .map_err(|_| AppError::storage())?;
        let mount_point = dir
            .path()
            .canonicalize()
            .unwrap_or_else(|_| dir.path().to_owned());
        let output = Command::new("/usr/bin/hdiutil")
            .args([
                "attach",
                "-readonly",
                "-nobrowse",
                "-noverify",
                "-noautoopen",
                "-mountpoint",
            ])
            .arg(&mount_point)
            .arg(&canonical)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .map_err(|_| mount_failed())?;
        if !output.status.success() {
            return Err(mount_failed());
        }
        crate::core::deadline::check(deadline)?;
        Ok(Self {
            _dir: dir,
            mount_point,
        })
    }

    pub fn mount_point(&self) -> &Path {
        &self.mount_point
    }
}

impl Drop for MountedDmg {
    fn drop(&mut self) {
        let detached = Command::new("/usr/bin/hdiutil")
            .args(["detach", "-quiet"])
            .arg(&self.mount_point)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        if !detached {
            let _ = Command::new("/usr/bin/hdiutil")
                .args(["detach", "-force", "-quiet"])
                .arg(&self.mount_point)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }
}

pub(super) fn invalid() -> AppError {
    AppError::new(
        "QQ_IMAGE_INVALID",
        "QQ disk image bytes or checksum do not match the expected release.",
        4,
    )
}

fn mount_failed() -> AppError {
    AppError::new(
        "QQ_IMAGE_MOUNT_FAILED",
        "Failed to attach the QQ disk image with hdiutil.",
        4,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn deadline() -> Instant {
        Instant::now() + Duration::from_secs(5)
    }

    #[test]
    fn image_verification_checks_size_and_sha256() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("source.dmg");
        std::fs::write(&path, b"synthetic disk image").unwrap();
        let digest = format!("{:x}", Sha256::digest(b"synthetic disk image"));
        let image = Image::inspect_expected(
            &path,
            b"synthetic disk image".len() as u64,
            &digest,
            deadline(),
        )
        .unwrap();
        assert_eq!(image.size(), b"synthetic disk image".len() as u64);
        assert_eq!(image.digest(), digest);
        std::fs::write(&path, b"changed disk image!!").unwrap();
        assert!(
            Image::inspect_expected(
                &path,
                b"synthetic disk image".len() as u64,
                &digest,
                deadline(),
            )
            .is_err()
        );
    }
}
