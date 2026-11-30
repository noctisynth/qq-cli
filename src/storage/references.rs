use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};

use crate::core::error::{AppError, Result};
use crate::storage::config::read_json;
use crate::storage::state::{Store, private_dir, reject_links};

const MAX_WATCH_CHECKPOINTS: usize = 64;
const WATCH_CHECKPOINT_TTL: Duration = Duration::from_secs(24 * 60 * 60);

/// Handle issuer/resolver for CLI tokens and internal runtime records.
///
/// - Public locator/cursor handles (`m1`, `f1`, `c1`, `h1`, `e1`) are self-contained
///   base64url JSON tokens (`<kind>.<base64url>`) and create zero files on disk.
/// - Watch checkpoints (`w1`) are stored as plain JSON files with bounded retention
///   (at most 64 files / 24h TTL) to keep `--resume` tokens compact.
/// - Internal runtime records are plain JSON files under `references/` without HMAC signing.
pub struct References {
    directory: PathBuf,
}

impl References {
    pub fn for_store(store: &Store) -> Self {
        Self::new(store.root().join("references"))
    }

    pub fn new(directory: PathBuf) -> Self {
        Self { directory }
    }

    /// Deterministic SHA-256 fingerprint of API parameters (never stores raw inputs or secrets).
    pub fn api_fingerprint(&self, value: &serde_json::Value) -> Result<String> {
        let mut hasher = Sha256::new();
        hasher.update(b"qq-cli-api-params-v1:");
        hasher.update(serde_json::to_vec(value).map_err(|_| AppError::invalid())?);
        Ok(format!("{:x}", hasher.finalize()))
    }

    pub fn issue<T: Serialize>(&self, kind: &str, value: &T) -> Result<String> {
        validate_kind(kind)?;
        let bytes = serde_json::to_vec(value).map_err(|_| AppError::storage())?;
        if bytes.len() > reference_limit(kind) {
            return Err(AppError::storage());
        }
        if is_inline_kind(kind) {
            return Ok(format!("{kind}.{}", URL_SAFE_NO_PAD.encode(&bytes)));
        }
        private_dir(&self.directory)?;
        if kind == "w1" {
            prune_watch_checkpoints(&self.directory);
        }
        let mut nonce = [0_u8; 16];
        getrandom::fill(&mut nonce).map_err(|_| AppError::storage())?;
        let nonce = URL_SAFE_NO_PAD.encode(nonce);
        let token = format!("{kind}.{nonce}");
        let path = self.directory.join(format!("{token}.json"));
        let mut file = fs::File::create_new(&path).map_err(|_| AppError::storage())?;
        file.write_all(&bytes)
            .and_then(|_| file.sync_all())
            .map_err(|_| AppError::storage())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
        }
        Ok(token)
    }

    pub fn get<T: DeserializeOwned>(&self, kind: &str, token: &str) -> Result<T> {
        validate_kind(kind)?;
        let bad = || {
            AppError::new(
                "REFERENCE_INVALID",
                "Reference is invalid, missing, modified or from another state directory.",
                2,
            )
        };
        if is_inline_kind(kind) {
            let Some((prefix, payload)) = token.split_once('.') else {
                return Err(bad());
            };
            if prefix != kind || payload.is_empty() || payload.contains('.') {
                return Err(bad());
            }
            if payload.len() > 16 * 1024 {
                return Err(bad());
            }
            let bytes = URL_SAFE_NO_PAD.decode(payload).map_err(|_| bad())?;
            if bytes.len() > reference_limit(kind) {
                return Err(bad());
            }
            return serde_json::from_slice(&bytes).map_err(|_| bad());
        }
        if token.len() > 128 {
            return Err(bad());
        }
        let parts = token.split('.').collect::<Vec<_>>();
        if parts.len() != 2 || parts[0] != kind {
            return Err(bad());
        }
        if URL_SAFE_NO_PAD
            .decode(parts[1])
            .ok()
            .is_none_or(|n| n.len() != 16)
        {
            return Err(bad());
        }
        let path = self.directory.join(format!("{token}.json"));
        reject_links(&path)?;
        let bytes = {
            use std::io::Read;
            let file = fs::File::open(&path).map_err(|_| bad())?;
            let mut bytes = Vec::new();
            file.take(reference_limit(kind) as u64 + 1)
                .read_to_end(&mut bytes)
                .map_err(|_| bad())?;
            if bytes.len() > reference_limit(kind) {
                return Err(bad());
            }
            bytes
        };
        serde_json::from_slice(&bytes).map_err(|_| bad())
    }
}

fn is_inline_kind(kind: &str) -> bool {
    matches!(kind, "m1" | "f1" | "c1" | "h1" | "e1")
}

fn prune_watch_checkpoints(directory: &Path) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    let now = SystemTime::now();
    let mut files = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if !name.starts_with("w1.") || !name.ends_with(".json") {
            continue;
        }
        let modified = entry
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        if now.duration_since(modified).unwrap_or_default() > WATCH_CHECKPOINT_TTL {
            let _ = fs::remove_file(entry.path());
        } else {
            files.push((modified, entry.path()));
        }
    }
    if files.len() >= MAX_WATCH_CHECKPOINTS {
        files.sort_by_key(|(modified, _)| *modified);
        let remove_count = files.len() + 1 - MAX_WATCH_CHECKPOINTS;
        for (_, path) in files.into_iter().take(remove_count) {
            let _ = fs::remove_file(path);
        }
    }
}

fn validate_kind(kind: &str) -> Result<()> {
    if matches!(
        kind,
        "m1" | "w1"
            | "m2"
            | "c1"
            | "f1"
            | "h1"
            | "e1"
            | "i1"
            | "u1"
            | "a1"
            | "r1"
            | "s1"
            | "t1"
            | "j1"
            | "j2"
            | "d2"
            | "l2"
            | "r2"
            | "n1"
            | "n2"
            | "d1"
            | "p1"
            | "p2"
            | "x1"
            | "g1"
            | "g2"
            | "v1"
            | "v2"
            | "k1"
            | "k2"
    ) {
        Ok(())
    } else {
        Err(AppError::storage())
    }
}

fn reference_limit(kind: &str) -> usize {
    if kind == "i1" {
        4 * 1024 * 1024
    } else if kind == "p2" {
        1024 * 1024
    } else {
        64 * 1024
    }
}

/// For private checkpoints that are not exposed as public handles.
pub fn checkpoint<T: DeserializeOwned>(path: &Path) -> Result<T> {
    reject_links(path)?;
    read_json(path, 64 * 1024)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn inline_handles_avoid_disk_and_watch_checkpoints_stay_bounded() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("references");
        let refs = References::new(dir.clone());
        for kind in ["m1", "f1", "c1", "h1", "e1"] {
            let token = refs.issue(kind, &json!({"k": kind})).unwrap();
            assert!(!dir.exists(), "inline kind {kind} must not create files");
            let back: serde_json::Value = refs.get(kind, &token).unwrap();
            assert_eq!(back["k"], kind);
        }
        let mut last = String::new();
        for i in 0..70 {
            last = refs.issue("w1", &json!({"n": i})).unwrap();
        }
        let count = fs::read_dir(&dir).unwrap().count();
        assert!(
            count <= MAX_WATCH_CHECKPOINTS,
            "watch checkpoints should be bounded, got {count}"
        );
        let back: serde_json::Value = refs.get("w1", &last).unwrap();
        assert_eq!(back["n"], 69);
    }
}
