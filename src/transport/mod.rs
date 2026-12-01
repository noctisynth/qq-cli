//! OneBot protocol and loopback HTTP/WebSocket connections; no CLI routing.
pub mod catalog;
pub mod client;
pub mod media;
#[cfg(any(windows, all(target_os = "macos", target_arch = "aarch64")))]
pub mod owned_http;
pub mod stream;
pub mod websocket;
