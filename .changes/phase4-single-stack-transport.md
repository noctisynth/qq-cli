---
qq-cli: "minor:refactor"
---

Unify loopback HTTP transport on single-stack `reqwest` and simplify macOS process termination to pure Rust: remove `hyper`, `hyper-util`, `http-body-util`, `tokio`, `cc`, `build.rs`, `transport/owned_wire.rs`, `transport/ownership.rs`, and the remaining macOS C adapters (`census.c`, `socket.c`, `terminate.c`); replace macOS `SIGSTOP`/census/`audit_token` stop orchestration with verified PID + start-time process-group `SIGTERM` -> `SIGKILL` termination; and update `README.md`, `CONTRIBUTING.md`, and macOS skill references to match the simplified runtime.
