---
qq-cli: "patch:fix"
---

Fix macOS `napcat restart`, `napcat update`, and `napcat rollback` preflight to verify the running service via `run::reopen_service` instead of requiring the previous run's on-disk adapter files to match the upgraded CLI binary's embedded adapter bytes.
