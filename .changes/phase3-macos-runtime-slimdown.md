---
qq-cli: "minor:refactor"
---

Simplify Apple Silicon macOS runtime preparation, re-signing, and launch: prefer cloning local `/Applications/QQ.app` (with `QQ_CLI_QQ_APP` override) or mounting a local/official DMG via standard `hdiutil attach/detach` RAII guards instead of the custom `m2` mount journal and `disk.c`; remove the single-version `QQ 7.0.2-53644` full-tree hash and 43-role hardcoded bundle list; clone copies with `cp -cR` / `ditto` and dynamically re-sign Mach-O binaries and nested bundles inside-out directly via `/usr/bin/codesign`; remove deprecated `sandbox-exec`, all remaining `--internal-macos-*` self-workers, and the standalone assembly probe binary; and reduce default macOS startup timeouts from 900s/1800s to 120s/600s.
