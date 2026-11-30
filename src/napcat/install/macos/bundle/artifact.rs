//! Lightweight verification record for a deployed macOS QQ.app copy.
use crate::core::error::{AppError, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::time::Instant;

const EXECUTABLE: &str = "Contents/MacOS/QQ";
const PACKAGE: &str = "Contents/Resources/app/package.json";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Artifact {
    pub executable_sha256: String,
    pub package_sha256: String,
}

impl Artifact {
    pub fn capture(root: &Path, deadline: Instant) -> Result<Self> {
        crate::core::deadline::check(deadline)?;
        if !root.is_dir() {
            return Err(invalid());
        }
        let executable_sha256 = hash_file(&root.join(EXECUTABLE), deadline)?;
        let package_sha256 = hash_file(&root.join(PACKAGE), deadline)?;
        Ok(Self {
            executable_sha256,
            package_sha256,
        })
    }

    pub fn verify(&self, root: &Path, deadline: Instant) -> Result<()> {
        let current = Self::capture(root, deadline)?;
        if current != *self {
            return Err(invalid());
        }
        Ok(())
    }
}

pub(super) fn hash_file(path: &Path, deadline: Instant) -> Result<String> {
    crate::core::deadline::check(deadline)?;
    let mut file = File::open(path).map_err(|_| invalid())?;
    let mut hash = Sha256::new();
    let mut buffer = [0u8; 65536];
    loop {
        crate::core::deadline::check(deadline)?;
        let n = file.read(&mut buffer).map_err(|_| invalid())?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
    }
    Ok(format!("{:x}", hash.finalize()))
}

fn invalid() -> AppError {
    AppError::new(
        "MACOS_BUNDLE_CHANGED",
        "Dedicated macOS application bundle is missing or modified.",
        3,
    )
}
