use std::path::Path;
#[cfg(not(windows))]
use std::path::PathBuf;

#[cfg(not(unix))]
use crate::core::error::AppError;
use crate::core::error::Result;

pub trait Credentials {
    fn get(&self, key: &str) -> Result<String>;
    fn set(&self, key: &str, value: &str) -> Result<()>;
    fn delete(&self, key: &str) -> Result<()>;
}

pub struct SystemCredentials {
    #[cfg(unix)]
    root: PathBuf,
    #[cfg(windows)]
    service: String,
    #[cfg(not(any(unix, windows)))]
    _root: PathBuf,
}

impl SystemCredentials {
    pub fn new(state_root: &Path) -> Result<Self> {
        crate::storage::state::reject_links(state_root)?;
        #[cfg(unix)]
        {
            Ok(Self {
                root: state_root.to_path_buf(),
            })
        }
        #[cfg(windows)]
        {
            use sha2::{Digest, Sha256};
            let absolute = std::path::absolute(state_root).map_err(|_| AppError::storage())?;
            let mut ancestor = absolute.as_path();
            let mut missing = Vec::new();
            while !ancestor.try_exists().map_err(|_| AppError::storage())? {
                missing.push(
                    ancestor
                        .file_name()
                        .ok_or_else(AppError::storage)?
                        .to_owned(),
                );
                ancestor = ancestor.parent().ok_or_else(AppError::storage)?;
            }
            let mut canonical = ancestor.canonicalize().map_err(|_| AppError::storage())?;
            for part in missing.into_iter().rev() {
                canonical.push(part);
            }
            let identity = canonical
                .to_str()
                .ok_or_else(AppError::storage)?
                .to_lowercase();
            let digest = Sha256::digest(identity.as_bytes());
            Ok(Self {
                service: format!("qq-cli-{:x}", digest),
            })
        }
        #[cfg(not(any(unix, windows)))]
        {
            Ok(Self {
                _root: state_root.to_path_buf(),
            })
        }
    }
}

#[cfg(unix)]
mod unix_file {
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    use serde::{Deserialize, Serialize};

    use super::{Credentials, SystemCredentials};
    use crate::core::error::{AppError, Result};
    use crate::storage::config::read_json;
    use crate::storage::state::{Lock, atomic_json, private_dir, reject_links};

    const FILE_NAME: &str = "credentials.json";
    const LOCK_NAME: &str = "credentials.lock";
    const MAX_BYTES: usize = 1024 * 1024;
    const LOCK_TIMEOUT: Duration = Duration::from_secs(5);

    #[derive(Default, Serialize, Deserialize)]
    #[serde(deny_unknown_fields, rename_all = "camelCase")]
    struct Vault {
        schema_version: u8,
        entries: BTreeMap<String, String>,
    }

    impl Vault {
        fn empty() -> Self {
            Self {
                schema_version: 1,
                entries: BTreeMap::new(),
            }
        }
    }

    fn validate_key(key: &str) -> Result<()> {
        if key.is_empty() || key.len() > 256 || key.chars().any(char::is_control) {
            return Err(AppError::invalid());
        }
        Ok(())
    }

    impl SystemCredentials {
        fn file_path(&self) -> PathBuf {
            self.root.join(FILE_NAME)
        }
        fn read_vault(&self) -> Result<Option<Vault>> {
            let path = self.file_path();
            reject_links(&path)?;
            match read_json::<Vault>(&path, MAX_BYTES) {
                Ok(vault) if vault.schema_version == 1 => Ok(Some(vault)),
                Ok(_) => Err(AppError::storage()),
                Err(error) if error.code == "FILE_NOT_FOUND" => Ok(None),
                Err(_) => Err(AppError::new(
                    "CREDENTIAL_UNAVAILABLE",
                    "Private credential file is unreadable or corrupted.",
                    4,
                )),
            }
        }
    }

    impl Credentials for SystemCredentials {
        fn get(&self, key: &str) -> Result<String> {
            validate_key(key)?;
            let Some(vault) = self.read_vault()? else {
                return Err(AppError::new(
                    "CREDENTIAL_NOT_FOUND",
                    "Private credentials have not been provisioned.",
                    4,
                ));
            };
            vault.entries.get(key).cloned().ok_or_else(|| {
                AppError::new(
                    "CREDENTIAL_NOT_FOUND",
                    "Private credentials have not been provisioned.",
                    4,
                )
            })
        }

        fn set(&self, key: &str, value: &str) -> Result<()> {
            validate_key(key)?;
            private_dir(&self.root)?;
            let _lock = Lock::acquire(
                &self.root,
                LOCK_NAME,
                Instant::now() + LOCK_TIMEOUT,
                "CREDENTIAL_STORAGE",
            )?;
            let mut vault = self.read_vault()?.unwrap_or_else(Vault::empty);
            vault.entries.insert(key.to_owned(), value.to_owned());
            atomic_json(&self.file_path(), &vault).map_err(|_| {
                AppError::new(
                    "CREDENTIAL_STORAGE",
                    "Credentials could not be saved to private storage.",
                    6,
                )
            })
        }

        fn delete(&self, key: &str) -> Result<()> {
            validate_key(key)?;
            if !self.file_path().exists() {
                return Ok(());
            }
            let _lock = Lock::acquire(
                &self.root,
                LOCK_NAME,
                Instant::now() + LOCK_TIMEOUT,
                "CREDENTIAL_STORAGE",
            )?;
            let Some(mut vault) = self.read_vault()? else {
                return Ok(());
            };
            if vault.entries.remove(key).is_some() {
                atomic_json(&self.file_path(), &vault)?;
            }
            Ok(())
        }
    }
}

#[cfg(windows)]
impl Credentials for SystemCredentials {
    fn get(&self, key: &str) -> Result<String> {
        let _access = crate::native::credential_lock::acquire()?;
        keyring::Entry::new(&self.service, key)
            .and_then(|entry| entry.get_password())
            .map_err(|error| match error {
                keyring::Error::NoEntry => AppError::new(
                    "CREDENTIAL_NOT_FOUND",
                    "Private credentials have not been provisioned.",
                    4,
                ),
                _ => AppError::new(
                    "CREDENTIAL_UNAVAILABLE",
                    "Private backend credentials are unavailable.",
                    4,
                ),
            })
    }
    fn set(&self, key: &str, value: &str) -> Result<()> {
        let _access = crate::native::credential_lock::acquire()?;
        keyring::Entry::new(&self.service, key)
            .and_then(|entry| entry.set_password(value))
            .map_err(|_| {
                AppError::new(
                    "CREDENTIAL_STORAGE",
                    "Credentials could not be protected by the operating system.",
                    6,
                )
            })
    }
    fn delete(&self, key: &str) -> Result<()> {
        let _access = crate::native::credential_lock::acquire()?;
        let entry = keyring::Entry::new(&self.service, key).map_err(|_| AppError::storage())?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(_) => Err(AppError::storage()),
        }
    }
}

#[cfg(not(any(unix, windows)))]
impl Credentials for SystemCredentials {
    fn get(&self, _key: &str) -> Result<String> {
        Err(AppError::new(
            "PLATFORM_UNSUPPORTED",
            "Protected credential storage is unsupported on this platform.",
            4,
        ))
    }
    fn set(&self, _key: &str, _value: &str) -> Result<()> {
        self.get("").map(|_| ())
    }
    fn delete(&self, _key: &str) -> Result<()> {
        self.get("").map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::{Credentials, SystemCredentials};

    #[cfg(unix)]
    #[test]
    fn unix_private_file_credentials_roundtrip_permissions_and_isolation() {
        use std::os::unix::fs::PermissionsExt;
        let temp = tempfile::tempdir().unwrap();
        let first_dir = temp.path().join("first");
        let second_dir = temp.path().join("second");
        let first = SystemCredentials::new(&first_dir).unwrap();
        let second = SystemCredentials::new(&second_dir).unwrap();
        assert!(!first_dir.exists());
        assert_eq!(
            first.get("synthetic-key").unwrap_err().code,
            "CREDENTIAL_NOT_FOUND"
        );
        assert!(!first_dir.exists());
        first.set("synthetic-key", "synthetic-value-one").unwrap();
        assert_eq!(first.get("synthetic-key").unwrap(), "synthetic-value-one");
        let mode = std::fs::metadata(first_dir.join("credentials.json"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
        assert_eq!(
            second.get("synthetic-key").unwrap_err().code,
            "CREDENTIAL_NOT_FOUND"
        );
        first.set("synthetic-key", "synthetic-value-two").unwrap();
        assert_eq!(first.get("synthetic-key").unwrap(), "synthetic-value-two");
        first.delete("synthetic-key").unwrap();
        first.delete("synthetic-key").unwrap();
        assert_eq!(
            first.get("synthetic-key").unwrap_err().code,
            "CREDENTIAL_NOT_FOUND"
        );
        for key in ["", "bad\nkey", "bad\0key", &"a".repeat(257)] {
            assert!(first.set(key, "value").is_err());
        }
    }
}
