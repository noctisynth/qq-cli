---
qq-cli: "minor:refactor"
---

Simplify local state, credentials, handles, and attachment staging: store Unix/macOS instance credentials in a `0600` private file (`credentials.json`) instead of macOS Keychain and remove `--authorize-keychain` and its self-worker; remove HMAC signing (`hmac` dependency) and the macOS-only `durable` storage layer; allow ancestor symlinks such as `/tmp` and remove Windows `whoami.exe`/`icacls.exe` calls; encode public message/media/cursor handles as self-contained base64url tokens (avoiding unbounded disk growth) with bounded retention for `w1` watch checkpoints; and drop `a1` attachment signing and `attachment-removals` journals while supporting pruning of unkeyed expired snapshots.
