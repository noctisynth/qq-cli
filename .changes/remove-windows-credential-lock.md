---
qq-cli: "patch:refactor"
---

Remove the redundant Windows global named mutex (`src/native/windows/credential_lock/`) around Windows Credential Manager (`keyring`) calls, keeping Windows Credential Manager itself while avoiding unnecessary cross-process serialization and false `WAIT_ABANDONED` failures.
