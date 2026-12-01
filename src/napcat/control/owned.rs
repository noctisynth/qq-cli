//! Fixed-route management protocol adapter over single-stack loopback `reqwest`.
use super::{Backend, RESPONSE_LIMIT, Route};
use crate::core::error::{AppError, Result};
#[cfg(windows)]
use crate::native::job::Job;
use crate::native::process::Pinned;
use crate::storage::config::Config;
use crate::transport::client::LoopbackHttp;
use serde_json::Value;
use std::time::Instant;

enum ProcessGuard<'a> {
    #[cfg(windows)]
    Windows(&'a Job, &'a Pinned),
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    Macos(&'a Pinned),
}

impl ProcessGuard<'_> {
    fn verify(&self, deadline: Instant) -> Result<()> {
        match self {
            #[cfg(windows)]
            Self::Windows(job, owner) => {
                owner.verify(deadline)?;
                if !job.contains(owner, deadline)? {
                    return Err(AppError::new(
                        "ENDPOINT_OWNER_MISMATCH",
                        "Backend process no longer matches its run.",
                        4,
                    ));
                }
                Ok(())
            }
            #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
            Self::Macos(owner) => owner.verify(deadline),
        }
    }
}

pub struct OwnedControl<'a> {
    guard: ProcessGuard<'a>,
    wire: LoopbackHttp,
    limit: usize,
}

impl<'a> OwnedControl<'a> {
    #[cfg(windows)]
    pub fn new(job: &'a Job, owner: &'a Pinned, endpoint: &str, config: &Config) -> Result<Self> {
        Self::with_guard(ProcessGuard::Windows(job, owner), endpoint, config)
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    pub fn for_process(owner: &'a Pinned, endpoint: &str, config: &Config) -> Result<Self> {
        Self::with_guard(ProcessGuard::Macos(owner), endpoint, config)
    }

    fn with_guard(guard: ProcessGuard<'a>, endpoint: &str, config: &Config) -> Result<Self> {
        Ok(Self {
            guard,
            wire: LoopbackHttp::new(endpoint, config)?,
            limit: RESPONSE_LIMIT.min(config.response_bytes),
        })
    }
}

impl Backend for OwnedControl<'_> {
    fn post(
        &self,
        route: Route,
        payload: &Value,
        credential: Option<&str>,
        deadline: Instant,
    ) -> Result<Vec<u8>> {
        let valid = match route {
            Route::Authenticate => {
                credential.is_none()
                    && payload.as_object().is_some_and(|o| o.len() == 1)
                    && payload["hash"].as_str().is_some_and(|hash| {
                        hash.len() == 64
                            && hash
                                .bytes()
                                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                    })
            }
            Route::LoginStatus => {
                credential.is_some() && payload.as_object().is_some_and(|o| o.is_empty())
            }
        };
        if !valid {
            return Err(AppError::invalid());
        }
        self.guard.verify(deadline)?;
        let bytes = self
            .wire
            .post(route.path(), credential, payload, deadline, self.limit)?;
        self.guard.verify(deadline)?;
        Ok(bytes)
    }
}
