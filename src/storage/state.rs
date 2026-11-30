use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;

use crate::core::domain::{decimal_id, request_key};
use crate::core::error::{AppError, Result};
use crate::storage::config::read_json;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Instance {
    pub id: String,
    pub installation_id: String,
    pub endpoint: String,
    pub ws_endpoint: Option<String>,
    pub credential_key: String,
    pub account: Option<String>,
    pub run_id: String,
    pub state: String,
    pub process_id: Option<u32>,
    pub process_started: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Installation {
    pub id: String,
    pub version: String,
    pub digest: String,
    pub directory: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Registry {
    pub schema_version: u8,
    pub installations: Vec<Installation>,
    pub instances: Vec<Instance>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub maintenance_intents: BTreeMap<String, String>,
}

impl Default for Registry {
    fn default() -> Self {
        Self {
            schema_version: 1,
            installations: vec![],
            instances: vec![],
            maintenance_intents: BTreeMap::new(),
        }
    }
}

pub(crate) struct Lock {
    #[cfg_attr(
        not(all(target_os = "macos", target_arch = "aarch64")),
        allow(dead_code)
    )]
    file: File,
}

impl Lock {
    pub(crate) fn acquire(
        root: &Path,
        name: &str,
        deadline: Instant,
        busy_code: &'static str,
    ) -> Result<Self> {
        private_dir(root)?;
        let path = root.join(name);
        reject_links(&path)?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            .map_err(|_| AppError::storage())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
        }
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Self { file }),
                Err(TryLockError::WouldBlock) if Instant::now() < deadline => {
                    thread::sleep(Duration::from_millis(10));
                }
                Err(TryLockError::WouldBlock) => {
                    return Err(AppError::new(
                        busy_code,
                        "Local state is busy; no operation was attempted.",
                        6,
                    )
                    .safe_to_retry());
                }
                Err(_) => return Err(AppError::storage()),
            }
        }
    }

    pub(crate) fn verify(&self) -> Result<()> {
        Ok(())
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    pub(crate) fn identity(&self) -> Result<(u64, u64, u64, u64)> {
        use std::os::unix::fs::MetadataExt;
        let meta = self.file.metadata().map_err(|_| AppError::storage())?;
        Ok((meta.dev(), meta.ino(), 0, 0))
    }
}

pub struct Store {
    root: PathBuf,
}

pub struct Transaction<'a> {
    store: &'a Store,
    lock: Lock,
    pub registry: Registry,
}

impl Store {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn read(&self) -> Result<Registry> {
        let path = self.root.join("registry.json");
        reject_links(&path)?;
        let registry: Registry = match read_json(&path, 4 * 1024 * 1024) {
            Ok(value) => value,
            Err(error) if error.code == "FILE_NOT_FOUND" => Registry::default(),
            Err(error) => return Err(error),
        };
        if registry.schema_version != 1 {
            return Err(AppError::storage());
        }
        let mut seen = std::collections::HashSet::new();
        for instance in &registry.instances {
            request_key(&instance.id).map_err(|_| AppError::storage())?;
            request_key(&instance.run_id).map_err(|_| AppError::storage())?;
            if !seen.insert(&instance.id) {
                return Err(AppError::storage());
            }
            if let Some(account) = &instance.account {
                decimal_id(account).map_err(|_| AppError::storage())?;
            }
        }
        for (id, reference) in &registry.maintenance_intents {
            request_key(id).map_err(|_| AppError::storage())?;
            if !seen.contains(&id)
                || !(reference.starts_with("v1.") || reference.starts_with("v2."))
                || reference.len() > 128
            {
                return Err(AppError::storage());
            }
        }
        Ok(registry)
    }
    pub fn transaction(&self, deadline: Instant) -> Result<Transaction<'_>> {
        let lock = Lock::acquire(&self.root, "state.lock", deadline, "STATE_BUSY")?;
        let registry = self.read()?;
        Ok(Transaction {
            store: self,
            lock,
            registry,
        })
    }
}

impl Transaction<'_> {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    pub(crate) fn lock_identity(&self) -> Result<(u64, u64, u64, u64)> {
        self.lock.identity()
    }
    pub(crate) fn verify_lock(&self) -> Result<()> {
        self.lock.verify()
    }
    pub(crate) fn store(&self) -> &Store {
        self.store
    }
    pub fn commit(self) -> Result<()> {
        self.persist()
    }
    /// Commit without releasing the lock, for operations with a subsequent journal update.
    pub fn persist(&self) -> Result<()> {
        atomic_json(&self.store.root.join("registry.json"), &self.registry)
    }
}

pub fn select(registry: &Registry, requested: Option<&str>) -> Result<Instance> {
    if let Some(id) = requested {
        return registry
            .instances
            .iter()
            .find(|i| i.id == id)
            .cloned()
            .ok_or_else(|| {
                AppError::new(
                    "INSTANCE_NOT_FOUND",
                    "The selected instance is not registered.",
                    4,
                )
            });
    }
    match registry.instances.as_slice() {
        [instance] => Ok(instance.clone()),
        [] => Err(AppError::new(
            "INSTANCE_NOT_FOUND",
            "No instance is registered; use napcat start.",
            4,
        )),
        candidates => Err(AppError::new(
            "INSTANCE_AMBIGUOUS",
            "Select an instance with --instance.",
            2,
        )
        .with_details(crate::core::contracts::failure::Details::Candidates {
            candidates: candidates
                .iter()
                .take(20)
                .map(|i| crate::core::contracts::failure::Candidate {
                    instance_id: i.id.clone(),
                    state: i.state.clone(),
                    account: i.account.clone(),
                })
                .collect(),
            truncated: candidates.len() > 20,
        })),
    }
}

pub fn atomic_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let parent = path.parent().ok_or_else(AppError::storage)?;
    reject_links(path)?;
    let mut temporary = NamedTempFile::new_in(parent).map_err(|_| AppError::storage())?;
    serde_json::to_writer(&mut temporary, value).map_err(|_| AppError::storage())?;
    temporary
        .write_all(b"\n")
        .map_err(|_| AppError::storage())?;
    temporary
        .as_file()
        .sync_all()
        .map_err(|_| AppError::storage())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        temporary
            .as_file()
            .set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|_| AppError::storage())?;
    }
    temporary.persist(path).map_err(|_| AppError::storage())?;
    Ok(())
}

/// Reject a leaf path that is itself a symbolic link or Windows reparse point.
/// Ancestor system aliases such as macOS `/tmp -> /private/tmp` are allowed.
pub fn reject_links(path: &Path) -> Result<()> {
    if let Ok(metadata) = fs::symlink_metadata(path) {
        #[cfg(windows)]
        let linked = {
            use std::os::windows::fs::MetadataExt;
            metadata.file_attributes() & 0x400 != 0
        };
        #[cfg(not(windows))]
        let linked = metadata.file_type().is_symlink();
        if linked {
            return Err(AppError::new(
                "UNSAFE_PATH",
                "Symbolic links or reparse points are not allowed in private state.",
                6,
            ));
        }
    }
    Ok(())
}

pub fn private_dir(path: &Path) -> Result<()> {
    reject_links(path)?;
    if path.exists() {
        return Ok(());
    }
    fs::create_dir_all(path).map_err(|_| AppError::storage())?;
    restrict_private(path)
}

/// Apply owner-only Unix permissions (`0700` dir / `0600` file) to a newly created path.
/// On Windows, user profile directories already inherit user-private ACLs.
pub fn restrict_private(path: &Path) -> Result<()> {
    reject_links(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let directory = path.metadata().map_err(|_| AppError::storage())?.is_dir();
        fs::set_permissions(
            path,
            fs::Permissions::from_mode(if directory { 0o700 } else { 0o600 }),
        )
        .map_err(|_| AppError::storage())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn ancestor_symlinks_are_allowed_while_leaf_symlinks_are_rejected() {
        let temp = tempfile::tempdir().unwrap();
        let real_parent = temp.path().join("real");
        fs::create_dir(&real_parent).unwrap();
        let alias_parent = temp.path().join("alias");
        std::os::unix::fs::symlink(&real_parent, &alias_parent).unwrap();
        let store = Store::new(alias_parent.join("state"));
        let tx = store
            .transaction(Instant::now() + Duration::from_secs(5))
            .unwrap();
        tx.commit().unwrap();
        assert!(store.root().join("registry.json").is_file());
        let linked_leaf = alias_parent.join("linked-leaf.json");
        std::os::unix::fs::symlink(store.root().join("registry.json"), &linked_leaf).unwrap();
        assert_eq!(reject_links(&linked_leaf).unwrap_err().code, "UNSAFE_PATH");
    }
}
