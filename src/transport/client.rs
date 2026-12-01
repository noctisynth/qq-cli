use std::io::{ErrorKind, Read, Write};
use std::time::{Duration, Instant};

use reqwest::blocking::Client;
use reqwest::header::{
    ACCEPT, ACCEPT_ENCODING, AUTHORIZATION, CONNECTION, CONTENT_ENCODING, CONTENT_TYPE, HeaderMap,
    HeaderValue,
};
use serde_json::{Value, json};

use crate::core::domain::{decimal_id, identifier};
use crate::core::error::{AppError, Result};
use crate::storage::config::Config;

pub(crate) const MAX_REQUEST_BYTES: usize = 4 * 1024 * 1024;

pub(crate) fn authorization_header(token: &str) -> Result<HeaderValue> {
    if token.is_empty() || token.len() > 4096 || !token.bytes().all(|b| (33..127).contains(&b)) {
        return Err(AppError::new(
            "CREDENTIAL_INVALID",
            "Backend credentials are invalid.",
            2,
        ));
    }
    let mut value = HeaderValue::from_str(&format!("Bearer {token}"))
        .map_err(|_| AppError::new("CREDENTIAL_INVALID", "Backend credentials are invalid.", 2))?;
    value.set_sensitive(true);
    Ok(value)
}

/// Shared single-stack loopback HTTP/1.1 transport backed by `reqwest::blocking::Client`.
/// Enforces literal loopback endpoints, no proxies, no redirects, no retries,
/// explicit request/response byte limits, and per-call total deadlines.
pub(crate) struct LoopbackHttp {
    client: Client,
    endpoint: Endpoint,
    timeout: Duration,
}

impl LoopbackHttp {
    pub(crate) fn new(endpoint: &str, config: &Config) -> Result<Self> {
        let endpoint = Endpoint::parse(endpoint)?;
        if !(1024..=MAX_REQUEST_BYTES).contains(&config.response_bytes)
            || !(1..=60).contains(&config.request_timeout_seconds)
        {
            return Err(AppError::new(
                "CONFIG_INVALID",
                "Backend transport limits are outside the supported range.",
                2,
            ));
        }
        let timeout = Duration::from_secs(u64::from(config.request_timeout_seconds));
        let client = Client::builder()
            .http1_only()
            .pool_max_idle_per_host(0)
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .timeout(timeout)
            .connect_timeout(timeout.min(Duration::from_secs(5)))
            .build()
            .map_err(|_| {
                AppError::new(
                    "HTTP_INIT",
                    "Local backend transport could not be initialized.",
                    6,
                )
            })?;
        Ok(Self {
            client,
            endpoint,
            timeout,
        })
    }

    pub(crate) fn post(
        &self,
        path: &str,
        credential: Option<&str>,
        payload: &Value,
        deadline: Instant,
        limit: usize,
    ) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        self.post_chunks(path, credential, payload, deadline, limit, &mut |chunk| {
            bytes.extend_from_slice(chunk);
            Ok(())
        })?;
        Ok(bytes)
    }

    pub(crate) fn post_chunks(
        &self,
        path: &str,
        credential: Option<&str>,
        payload: &Value,
        deadline: Instant,
        limit: usize,
        receive: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        crate::core::deadline::check(deadline)?;
        if !path.starts_with('/')
            || path.contains("//")
            || !path
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'_' | b'.'))
            || path.split('/').any(|part| matches!(part, "." | ".."))
        {
            return Err(AppError::invalid());
        }
        let auth = credential.map(authorization_header).transpose()?;
        let deadline = deadline.min(Instant::now() + self.timeout);
        let mut body = BoundedPayload(Vec::new());
        serde_json::to_writer(&mut body, payload).map_err(|_| {
            AppError::new(
                "REQUEST_LIMIT",
                "Backend request payload exceeds its size limit.",
                2,
            )
        })?;
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .ok_or_else(|| AppError::new("DEADLINE", "Operation deadline exceeded.", 3))?;

        let url = format!("{}{}", self.endpoint.as_str(), path.trim_start_matches('/'));
        let mut request = self
            .client
            .post(url)
            .header(ACCEPT, "application/json")
            .header(ACCEPT_ENCODING, "identity")
            .header(CONTENT_TYPE, "application/json")
            .header(CONNECTION, "close")
            .timeout(remaining)
            .body(body.0);
        if let Some(auth) = auth {
            request = request.header(AUTHORIZATION, auth);
        }

        let mut response = request.send().map_err(|error| {
            if is_timeout_error(&error, deadline) {
                AppError::new("DEADLINE", "Operation deadline exceeded.", 3)
            } else if is_connection_refused(&error) {
                AppError::new(
                    "BACKEND_NOT_LISTENING",
                    "Backend refused the connection before any request was sent.",
                    3,
                )
            } else {
                AppError::new(
                    "BACKEND_TRANSPORT",
                    "Backend request or response failed; no automatic retry was attempted.",
                    3,
                )
            }
        })?;

        let header_bytes: usize = response
            .headers()
            .iter()
            .map(|(k, v)| k.as_str().len() + v.len() + 4)
            .sum();
        if header_bytes > 32 * 1024 {
            return Err(AppError::new(
                "BACKEND_TRANSPORT",
                "Backend response headers exceed the supported size limit.",
                3,
            ));
        }
        if matches!(response.status().as_u16(), 401 | 403) {
            return Err(AppError::new(
                "BACKEND_AUTH",
                "Backend rejected authentication.",
                3,
            ));
        }
        if !response.status().is_success() {
            return Err(AppError::new(
                "BACKEND_HTTP",
                "Backend returned an unsuccessful HTTP status.",
                3,
            ));
        }
        if response
            .headers()
            .get(CONTENT_ENCODING)
            .is_some_and(|v| v.to_str().ok() != Some("identity"))
        {
            return Err(AppError::protocol());
        }
        if response
            .content_length()
            .is_some_and(|size| size > limit as u64)
        {
            return Err(AppError::new(
                "RESPONSE_LIMIT",
                "Backend response exceeds its size limit.",
                3,
            ));
        }

        let mut total = 0usize;
        let mut buffer = [0u8; 16384];
        loop {
            crate::core::deadline::check(deadline)?;
            let count = response.read(&mut buffer).map_err(|error| {
                if Instant::now() >= deadline
                    || matches!(error.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock)
                {
                    AppError::new("DEADLINE", "Operation deadline exceeded.", 3)
                } else {
                    AppError::new(
                        "BACKEND_TRANSPORT",
                        "Backend request or response failed; no automatic retry was attempted.",
                        3,
                    )
                }
            })?;
            if count == 0 {
                break;
            }
            total = total.checked_add(count).ok_or_else(|| {
                AppError::new(
                    "RESPONSE_LIMIT",
                    "Backend response exceeds its size limit.",
                    3,
                )
            })?;
            if total > limit {
                return Err(AppError::new(
                    "RESPONSE_LIMIT",
                    "Backend response exceeds its size limit.",
                    3,
                ));
            }
            receive(&buffer[..count])?;
        }
        crate::core::deadline::check(deadline)
    }
}

struct BoundedPayload(Vec<u8>);
impl Write for BoundedPayload {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        if self.0.len().saturating_add(data.len()) > MAX_REQUEST_BYTES {
            return Err(std::io::Error::new(
                ErrorKind::InvalidInput,
                "request payload limit",
            ));
        }
        self.0.extend_from_slice(data);
        Ok(data.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn is_connection_refused(error: &(dyn std::error::Error + 'static)) -> bool {
    let mut current: Option<&(dyn std::error::Error + 'static)> = Some(error);
    while let Some(err) = current {
        if let Some(io) = err.downcast_ref::<std::io::Error>()
            && io.kind() == ErrorKind::ConnectionRefused
        {
            return true;
        }
        current = err.source();
    }
    false
}

fn is_timeout_error(error: &reqwest::Error, deadline: Instant) -> bool {
    if Instant::now() >= deadline || error.is_timeout() {
        return true;
    }
    let mut current: Option<&(dyn std::error::Error + 'static)> = Some(error);
    while let Some(err) = current {
        if let Some(io) = err.downcast_ref::<std::io::Error>()
            && matches!(io.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock)
        {
            return true;
        }
        current = err.source();
    }
    false
}

#[derive(Clone, Copy, Debug)]
pub enum Action {
    Status,
    LoginInfo,
    VersionInfo,
    FriendList,
    GroupList,
    GroupInfo,
    GroupMembers,
    RecentContacts,
    Message,
    FriendHistory,
    GroupHistory,
    Forward,
    SendPrivate,
    SendGroup,
    UploadPrivateFile,
    UploadGroupFile,
    Image,
    File,
    Record,
}

impl Action {
    pub fn name(self) -> &'static str {
        match self {
            Self::Status => "get_status",
            Self::LoginInfo => "get_login_info",
            Self::VersionInfo => "get_version_info",
            Self::FriendList => "get_friend_list",
            Self::GroupList => "get_group_list",
            Self::GroupInfo => "get_group_info",
            Self::GroupMembers => "get_group_member_list",
            Self::RecentContacts => "get_recent_contact",
            Self::Message => "get_msg",
            Self::FriendHistory => "get_friend_msg_history",
            Self::GroupHistory => "get_group_msg_history",
            Self::Forward => "get_forward_msg",
            Self::SendPrivate => "send_private_msg",
            Self::SendGroup => "send_group_msg",
            Self::UploadPrivateFile => "upload_private_file",
            Self::UploadGroupFile => "upload_group_file",
            Self::Image => "get_image",
            Self::File => "get_file",
            Self::Record => "get_record",
        }
    }
    pub fn is_write(self) -> bool {
        matches!(
            self,
            Self::SendPrivate | Self::SendGroup | Self::UploadPrivateFile | Self::UploadGroupFile
        )
    }
}

#[derive(Clone, Debug)]
pub struct Endpoint(String);

impl Endpoint {
    pub fn parse(input: &str) -> Result<Self> {
        let bad = || {
            AppError::new(
                "ENDPOINT_INVALID",
                "Only explicit-port literal loopback HTTP endpoints are allowed.",
                2,
            )
        };
        let rest = input.strip_prefix("http://").ok_or_else(bad)?;
        let authority = rest.strip_suffix('/').unwrap_or(rest);
        let port = authority
            .strip_prefix("127.0.0.1:")
            .or_else(|| authority.strip_prefix("[::1]:"))
            .ok_or_else(bad)?;
        if port.is_empty()
            || !port.bytes().all(|b| b.is_ascii_digit())
            || port.parse::<u16>().ok().is_none_or(|p| p == 0)
        {
            return Err(bad());
        }
        let host = if authority.starts_with('[') {
            "[::1]"
        } else {
            "127.0.0.1"
        };
        let port: u16 = port.parse().map_err(|_| bad())?;
        Ok(Self(format!("http://{host}:{port}/")))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

pub trait Backend {
    /// Explicit streaming API boundary; callbacks run synchronously and must not call this runtime recursively.
    fn call_stream(
        &self,
        _action: &crate::core::input::ActionName,
        _payload: &Value,
        _deadline: Instant,
        _receive: &mut dyn FnMut(Value) -> Result<()>,
    ) -> Result<()> {
        Err(AppError::new(
            "STREAM_TRANSPORT_UNAVAILABLE",
            "This transport cannot consume native stream packets.",
            3,
        ))
    }

    /// Explicit API protocol boundary; production uses the same owned connection guard.
    fn call_raw(
        &self,
        _action: &crate::core::input::ActionName,
        _payload: &Value,
        _deadline: Instant,
    ) -> Result<Value> {
        Err(AppError::new(
            "API_TRANSPORT_UNAVAILABLE",
            "This transport does not support explicit API calls.",
            3,
        ))
    }
    fn call(&self, action: Action, payload: &Value, deadline: Instant) -> Result<Value>;
    fn media_bytes(
        &self,
        action: Action,
        payload: &Value,
        deadline: Instant,
    ) -> Result<crate::transport::media::Bytes> {
        if !matches!(action, Action::Image | Action::File | Action::Record) {
            return Err(AppError::invalid());
        }
        crate::transport::media::from_value(self.call(action, payload, deadline)?)
    }
}

pub struct OneBotClient {
    client: Client,
    endpoint: Endpoint,
    timeout: Duration,
    limit: usize,
}

impl OneBotClient {
    pub fn new(endpoint: &str, token: &str, config: &Config) -> Result<Self> {
        let endpoint = Endpoint::parse(endpoint)?;
        if !(1024..=4 * 1024 * 1024).contains(&config.response_bytes)
            || !(1..=60).contains(&config.request_timeout_seconds)
        {
            return Err(AppError::new(
                "CONFIG_INVALID",
                "Backend transport limits are outside the supported range.",
                2,
            ));
        }
        if token.is_empty() || token.len() > 4096 {
            return Err(AppError::new(
                "CREDENTIAL_INVALID",
                "Backend credentials are invalid.",
                2,
            ));
        }
        let mut authorization =
            HeaderValue::from_str(&format!("Bearer {token}")).map_err(|_| {
                AppError::new("CREDENTIAL_INVALID", "Backend credentials are invalid.", 2)
            })?;
        authorization.set_sensitive(true);
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, authorization);
        let timeout = Duration::from_secs(u64::from(config.request_timeout_seconds));
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .timeout(timeout)
            .connect_timeout(timeout.min(Duration::from_secs(5)))
            .default_headers(headers)
            .build()
            .map_err(|_| {
                AppError::new(
                    "HTTP_INIT",
                    "Local backend transport could not be initialized.",
                    6,
                )
            })?;
        Ok(Self {
            client,
            endpoint,
            timeout,
            limit: config.response_bytes,
        })
    }
}

impl OneBotClient {
    pub(crate) fn response_limit(&self) -> usize {
        self.limit
    }
    pub(crate) fn response(
        &self,
        action: Action,
        payload: &Value,
        deadline: Instant,
    ) -> Result<reqwest::blocking::Response> {
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .ok_or_else(|| AppError::new("DEADLINE", "Operation deadline exceeded.", 3))?;
        let response = self
            .client
            .post(format!("{}{}", self.endpoint.as_str(), action.name()))
            .json(payload)
            .timeout(remaining.min(self.timeout))
            .send()
            .map_err(|_| {
                AppError::new(
                    "BACKEND_TRANSPORT",
                    "Backend request failed or timed out.",
                    3,
                )
            })?;
        let header_bytes: usize = response
            .headers()
            .iter()
            .map(|(k, v)| k.as_str().len() + v.len() + 4)
            .sum();
        if header_bytes > 32 * 1024 {
            return Err(AppError::new(
                "BACKEND_TRANSPORT",
                "Backend response headers exceed the supported size limit.",
                3,
            ));
        }
        if matches!(response.status().as_u16(), 401 | 403) {
            return Err(AppError::new(
                "BACKEND_AUTH",
                "Backend rejected authentication.",
                3,
            ));
        }
        if !response.status().is_success() {
            return Err(AppError::new(
                "BACKEND_HTTP",
                "Backend returned an unsuccessful HTTP status.",
                3,
            ));
        }
        Ok(response)
    }
}

impl Backend for OneBotClient {
    fn media_bytes(
        &self,
        action: Action,
        payload: &Value,
        deadline: Instant,
    ) -> Result<crate::transport::media::Bytes> {
        crate::transport::media::fetch(self, action, payload, deadline)
    }
    fn call(&self, action: Action, payload: &Value, deadline: Instant) -> Result<Value> {
        let response = self.response(action, payload, deadline)?;
        if response
            .content_length()
            .is_some_and(|size| size > self.limit as u64)
        {
            return Err(AppError::new(
                "RESPONSE_LIMIT",
                "Backend response exceeds its size limit.",
                3,
            ));
        }
        let mut bytes = Vec::new();
        response
            .take(self.limit as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| {
                AppError::new("BACKEND_TRANSPORT", "Backend response was interrupted.", 3)
            })?;
        if bytes.len() > self.limit {
            return Err(AppError::new(
                "RESPONSE_LIMIT",
                "Backend response exceeds its size limit.",
                3,
            ));
        }
        parse_envelope(&bytes)
    }
}

pub(crate) fn parse_envelope(bytes: &[u8]) -> Result<Value> {
    parse_raw_envelope(serde_json::from_slice(bytes).map_err(|_| AppError::protocol())?)
}
pub(crate) fn parse_raw_envelope(mut envelope: Value) -> Result<Value> {
    let status = envelope
        .get("status")
        .and_then(Value::as_str)
        .ok_or_else(AppError::protocol)?;
    let code = envelope
        .get("retcode")
        .and_then(Value::as_i64)
        .ok_or_else(AppError::protocol)?;
    final_status(status, code)?;
    envelope
        .get_mut("data")
        .map(Value::take)
        .ok_or_else(AppError::protocol)
}

pub(crate) fn final_status(status: &str, code: i64) -> Result<()> {
    if status != "ok" || code != 0 {
        if status == "async" {
            return Err(AppError::new(
                "BACKEND_ASYNC",
                "Backend did not return a final result.",
                3,
            ));
        }
        return Err(
            AppError::new("BACKEND_REJECTED", "Backend rejected the operation.", 4)
                .with_details(crate::core::contracts::failure::Details::Retcode { retcode: code }),
        );
    }
    Ok(())
}

pub struct SessionInfo {
    pub account: String,
    pub nickname: Option<String>,
    pub online: bool,
    pub version: String,
}

pub fn inspect(backend: &impl Backend, deadline: Instant) -> Result<SessionInfo> {
    inspect_with_version_guard(backend, deadline, |_| Ok(()))
}

/// Apply a caller-owned version policy before reading identity or online status.
pub fn inspect_with_version_guard(
    backend: &impl Backend,
    deadline: Instant,
    guard: impl FnOnce(&str) -> Result<()>,
) -> Result<SessionInfo> {
    let version = backend.call(Action::VersionInfo, &json!({}), deadline)?;
    let version = version
        .get("app_version")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(AppError::protocol)?
        .to_owned();
    guard(&version)?;
    let login = backend.call(Action::LoginInfo, &json!({}), deadline)?;
    let object = login.as_object().ok_or_else(AppError::protocol)?;
    let value = object.get("user_id");
    if value.is_none_or(|v| {
        v.is_null() || v.as_str().is_some_and(|s| s.is_empty() || s == "0") || v.as_u64() == Some(0)
    }) {
        return Err(AppError::new(
            "AUTH_REQUIRED",
            "The selected instance has no verified login identity.",
            4,
        ));
    }
    let account = value
        .and_then(identifier)
        .and_then(|s| decimal_id(&s).ok())
        .ok_or_else(AppError::protocol)?;
    let status = backend.call(Action::Status, &json!({}), deadline)?;
    let online = status
        .get("online")
        .and_then(Value::as_bool)
        .ok_or_else(AppError::protocol)?;
    Ok(SessionInfo {
        account,
        nickname: login
            .get("nickname")
            .and_then(Value::as_str)
            .map(str::to_owned),
        online,
        version,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_identity_is_distinct_from_a_malformed_contract_and_version_refuses_first() {
        use std::cell::Cell;
        struct Fake {
            login: Value,
            calls: Cell<usize>,
        }
        impl Backend for Fake {
            fn call(&self, action: Action, _: &Value, _: Instant) -> Result<Value> {
                self.calls.set(self.calls.get() + 1);
                match action {
                    Action::VersionInfo => Ok(json!({"app_version":"4.18.38"})),
                    Action::LoginInfo => Ok(self.login.clone()),
                    _ => panic!("invalid identity must stop before status"),
                }
            }
        }
        for (login, code) in [
            (json!({}), "AUTH_REQUIRED"),
            (json!({"user_id":null}), "AUTH_REQUIRED"),
            (json!({"user_id":""}), "AUTH_REQUIRED"),
            (json!({"user_id":"0"}), "AUTH_REQUIRED"),
            (json!({"user_id":0}), "AUTH_REQUIRED"),
            (json!({"user_id":"private-invalid"}), "BACKEND_PROTOCOL"),
            (json!({"user_id":false}), "BACKEND_PROTOCOL"),
            (json!({"user_id":-1}), "BACKEND_PROTOCOL"),
            (json!({"user_id":1.5}), "BACKEND_PROTOCOL"),
            (json!({"user_id":{}}), "BACKEND_PROTOCOL"),
            (json!([]), "BACKEND_PROTOCOL"),
        ] {
            let backend = Fake {
                login,
                calls: Cell::new(0),
            };
            let error = inspect(&backend, Instant::now() + Duration::from_secs(1))
                .err()
                .unwrap();
            assert_eq!(error.code, code);
            assert_eq!(backend.calls.get(), 2);
            assert!(
                !serde_json::to_string(&error)
                    .unwrap()
                    .contains("private-invalid")
            );
        }
        let backend = Fake {
            login: json!({"user_id":"0"}),
            calls: Cell::new(0),
        };
        let error =
            inspect_with_version_guard(&backend, Instant::now() + Duration::from_secs(1), |_| {
                Err(AppError::new(
                    "ORIGINAL_VERSION_REFUSAL",
                    "Original version refusal.",
                    3,
                ))
            })
            .err()
            .unwrap();
        assert_eq!(error.code, "ORIGINAL_VERSION_REFUSAL");
        assert_eq!(backend.calls.get(), 1);
    }
    #[test]
    fn loopback_validation_does_not_normalize_unsafe_inputs_into_valid_endpoints() {
        for bad in [
            "http://localhost:80",
            "http://127.0.0.1",
            "http://127.0.0.1:0",
            "http://127.0.0.1:80/a/..",
            "http://127.0.0.1:80?token=secret",
            "http://127.0.0.1:80/#",
            "https://127.0.0.1:80",
            "http://user@127.0.0.1:80",
        ] {
            assert!(Endpoint::parse(bad).is_err(), "{bad}");
        }
        assert_eq!(
            Endpoint::parse("http://[::1]:16000").unwrap().as_str(),
            "http://[::1]:16000/"
        );
        assert!(Endpoint::parse("http://127.0.0.1:80/").is_ok());
    }
}
