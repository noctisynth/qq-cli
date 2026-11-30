---
qq-cli: "minor:feat"
---

Relax overly strict CLI and runtime gates (RFC-0010 Phase 1): make `--request-id` optional across write commands and `napcat start --new`, release `state.lock` before network I/O in the request ledger, remove `COMPATIBILITY_UNKNOWN` startup blocking (keeping `--verify-compatibility` as a hidden no-op), allow explicit semver versions and local `--from` archives in `napcat install` while keeping pinned SHA-256 verification for recommended versions, simplify attachment input schemas and macOS package/installer directory allowlists, remove brittle regex gate scripts, and enable parallel test execution.
