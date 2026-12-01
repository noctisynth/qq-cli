//! OneBot protocol adapter over single-stack loopback `reqwest` HTTP transport,
//! verifying the recorded backend process identity before issuing requests.
use crate::core::error::{AppError, Result};
#[cfg(windows)]
use crate::native::job::Job;
use crate::native::process::Pinned;
use crate::storage::config::Config;
use crate::transport::client::{Action, Backend, LoopbackHttp, authorization_header};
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

pub struct OwnedOneBot<'a> {
    guard: ProcessGuard<'a>,
    wire: LoopbackHttp,
    token: String,
    limit: usize,
}

impl<'a> OwnedOneBot<'a> {
    /// No network or credentials are sent by construction.
    #[cfg(windows)]
    pub fn new(
        job: &'a Job,
        owner: &'a Pinned,
        endpoint: &str,
        token: &str,
        config: &Config,
    ) -> Result<Self> {
        Self::with_guard(ProcessGuard::Windows(job, owner), endpoint, token, config)
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    pub fn for_process(
        owner: &'a Pinned,
        endpoint: &str,
        token: &str,
        config: &Config,
    ) -> Result<Self> {
        Self::with_guard(ProcessGuard::Macos(owner), endpoint, token, config)
    }

    fn with_guard(
        guard: ProcessGuard<'a>,
        endpoint: &str,
        token: &str,
        config: &Config,
    ) -> Result<Self> {
        let wire = LoopbackHttp::new(endpoint, config)?;
        authorization_header(token)?;
        Ok(Self {
            guard,
            wire,
            token: token.into(),
            limit: config.response_bytes,
        })
    }
}

impl Backend for OwnedOneBot<'_> {
    fn call_stream(
        &self,
        action: &crate::core::input::ActionName,
        payload: &Value,
        deadline: Instant,
        receive: &mut dyn FnMut(Value) -> Result<()>,
    ) -> Result<()> {
        self.guard.verify(deadline)?;
        let mut decoder = crate::transport::stream::Decoder::new(self.limit);
        self.wire.post_chunks(
            &format!("/{action}"),
            Some(&self.token),
            payload,
            deadline,
            crate::transport::stream::MAX_WIRE_BYTES,
            &mut |bytes| decoder.feed(bytes, receive),
        )?;
        self.guard.verify(deadline)?;
        decoder.finish()
    }

    fn call_raw(
        &self,
        action: &crate::core::input::ActionName,
        payload: &Value,
        deadline: Instant,
    ) -> Result<Value> {
        self.guard.verify(deadline)?;
        let bytes = self.wire.post(
            &format!("/{action}"),
            Some(&self.token),
            payload,
            deadline,
            self.limit,
        )?;
        self.guard.verify(deadline)?;
        let value: Value = serde_json::from_slice(&bytes).map_err(|_| AppError::protocol())?;
        if value.get("status").and_then(Value::as_str).is_none()
            || value.get("retcode").and_then(Value::as_i64).is_none()
        {
            return Err(AppError::protocol());
        }
        Ok(value)
    }

    fn call(&self, action: Action, payload: &Value, deadline: Instant) -> Result<Value> {
        self.guard.verify(deadline)?;
        let bytes = self.wire.post(
            &format!("/{}", action.name()),
            Some(&self.token),
            payload,
            deadline,
            self.limit,
        )?;
        self.guard.verify(deadline)?;
        let value = crate::transport::client::parse_envelope(&bytes)?;
        crate::core::deadline::check(deadline)?;
        Ok(value)
    }

    fn media_bytes(
        &self,
        action: Action,
        payload: &Value,
        deadline: Instant,
    ) -> Result<crate::transport::media::Bytes> {
        if !matches!(action, Action::Image | Action::File | Action::Record) {
            return Err(AppError::invalid());
        }
        self.guard.verify(deadline)?;
        let bytes = self.wire.post(
            &format!("/{}", action.name()),
            Some(&self.token),
            payload,
            deadline,
            crate::transport::media::MAX_BASE64_BYTES + self.limit,
        )?;
        self.guard.verify(deadline)?;
        crate::transport::media::from_value(crate::transport::client::parse_envelope(&bytes)?)
    }
}
