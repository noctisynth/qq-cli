# Changelog

<!-- semifold:release version=0.3.1 -->
## v0.3.1

### Bug Fixes

- [`3fe2374`](https://github.com/noctisynth/qq-cli/commit/3fe2374233f8223e5e3c4232de11eebbe7fdb5d3): Fix three issues found during live Apple Silicon macOS verification: accept `errCode` in addition to `result` for `contact card` (`ArkSharePeer`) responses, fix the macOS adapter path to `napcat-data/config/onebot11.json` so `contact friend-requests` installs properly, and fall back to NapCat `get_image` base64 when verified direct CDN HTTPS image downloads fail with `MEDIA_TRANSPORT`.
- [`0eaac11`](https://github.com/noctisynth/qq-cli/commit/0eaac116ef396c62e3d7dd525651c9f2ab414b45): Fix `conversation list` against real QQ accounts: raise the default per-request HTTP timeout from 10s to 30s to align with the CLI's 30s default budget (preventing premature `DEADLINE` aborts when NapCat's internal 10s timeout triggers on system chats), bound `get_recent_contact` count by `page_limit`, and skip unsupported system conversation types (such as `chatType: 45` / `peerUin: "0"`) instead of failing the entire page.
- [`de91ffd`](https://github.com/noctisynth/qq-cli/commit/de91ffd52f879c3099487307ef4d88bc0fd299cd): Fix macOS `napcat restart`, `napcat update`, and `napcat rollback` preflight to verify the running service via `run::reopen_service` instead of requiring the previous run's on-disk adapter files to match the upgraded CLI binary's embedded adapter bytes.

### Refactors

- [`3317f37`](https://github.com/noctisynth/qq-cli/commit/3317f37d053a5fa8ca962fb3ff1c6a0b3b3e3260): Remove the redundant Windows global named mutex (`src/native/windows/credential_lock/`) around Windows Credential Manager (`keyring`) calls, keeping Windows Credential Manager itself while avoiding unnecessary cross-process serialization and false `WAIT_ABANDONED` failures.
- [`dd9e344`](https://github.com/noctisynth/qq-cli/commit/dd9e3441d1339edf7ba13cc871106c1b915b14e1): Remove Windows kernel TCP table socket ownership lookup (`src/native/windows/job/tcp.rs`, `BoundStream`, `Win32_NetworkManagement_IpHelper`, and `Win32_Networking_WinSock`); simplify `run_job` pre-login and service binding to verify the loopback endpoint liveness and match the target process directly inside the owned Windows Job.
<!-- semifold:release:end -->

<!-- semifold:release version=0.3.0 -->
## v0.3.0

### Bug Fixes

- [`4856e5a`](https://github.com/noctisynth/qq-cli/commit/4856e5a9976f02bd1a13b54b1ea9fb8d84bc922b): Pin NapCat Framework `v4.18.42` from the maintained `noctisynth/NapCatQQ` mirror as the default release, allow `napcat install` external downloads to respect system/environment proxy settings, and accept any explicit semantic backend version matching the registered installation during post-login session checks.

### Chores

- [`5bf7cec`](https://github.com/noctisynth/qq-cli/commit/5bf7cec6da0047d68c76e20b835cd03161f38e0b): Update internal project context links in `CONTRIBUTING.md` to point directly to `AGENTS.md`, `.agents/architecture.md`, and `.agents/TODO.md`.

### New Features

- [`64fb27f`](https://github.com/noctisynth/qq-cli/commit/64fb27f342a71a2c1b3422ac3c45eaa4b950268b): Relax overly strict CLI and runtime gates (RFC-0010 Phase 1): make `--request-id` optional across write commands and `napcat start --new`, release `state.lock` before network I/O in the request ledger, remove `COMPATIBILITY_UNKNOWN` startup blocking (keeping `--verify-compatibility` as a hidden no-op), allow explicit semver versions and local `--from` archives in `napcat install` while keeping pinned SHA-256 verification for recommended versions, simplify attachment input schemas and macOS package/installer directory allowlists, remove brittle regex gate scripts, and enable parallel test execution.

### Refactors

- [`ba316a2`](https://github.com/noctisynth/qq-cli/commit/ba316a2e064ae519c2e48bd972db5098537ca3f1): Simplify local state, credentials, handles, and attachment staging: store Unix/macOS instance credentials in a `0600` private file (`credentials.json`) instead of macOS Keychain and remove `--authorize-keychain` and its self-worker; remove HMAC signing (`hmac` dependency) and the macOS-only `durable` storage layer; allow ancestor symlinks such as `/tmp` and remove Windows `whoami.exe`/`icacls.exe` calls; encode public message/media/cursor handles as self-contained base64url tokens (avoiding unbounded disk growth) with bounded retention for `w1` watch checkpoints; and drop `a1` attachment signing and `attachment-removals` journals while supporting pruning of unkeyed expired snapshots.
- [`79eb87c`](https://github.com/noctisynth/qq-cli/commit/79eb87c1888c5f022be73849462d626b03ba550b): Simplify Apple Silicon macOS runtime preparation, re-signing, and launch: prefer cloning local `/Applications/QQ.app` (with `QQ_CLI_QQ_APP` override) or mounting a local/official DMG via standard `hdiutil attach/detach` RAII guards instead of the custom `m2` mount journal and `disk.c`; remove the single-version `QQ 7.0.2-53644` full-tree hash and 43-role hardcoded bundle list; clone copies with `cp -cR` / `ditto` and dynamically re-sign Mach-O binaries and nested bundles inside-out directly via `/usr/bin/codesign`; remove deprecated `sandbox-exec`, all remaining `--internal-macos-*` self-workers, and the standalone assembly probe binary; and reduce default macOS startup timeouts from 900s/1800s to 120s/600s.
- [`cac2545`](https://github.com/noctisynth/qq-cli/commit/cac2545f801bc2515440859dbb1a1468a648842e): Unify loopback HTTP transport on single-stack `reqwest` and simplify macOS process termination to pure Rust: remove `hyper`, `hyper-util`, `http-body-util`, `tokio`, `cc`, `build.rs`, `transport/owned_wire.rs`, `transport/ownership.rs`, and the remaining macOS C adapters (`census.c`, `socket.c`, `terminate.c`); replace macOS `SIGSTOP`/census/`audit_token` stop orchestration with verified PID + start-time process-group `SIGTERM` -> `SIGKILL` termination; and update `README.md`, `CONTRIBUTING.md`, and macOS skill references to match the simplified runtime.
<!-- semifold:release:end -->

<!-- semifold:release version=0.2.3 -->
## v0.2.3

### Bug Fixes

- [`f8de740`](https://github.com/noctisynth/qq-cli/commit/f8de74035a8c82b6b169c6dab6193c5a84c8900b): Fix Windows installation path aliases and reconcile exited pre-boot NapCat runs through the existing stop/remove workflow. ([#7](https://github.com/noctisynth/qq-cli/pull/7) by @fu050409)
<!-- semifold:release:end -->

<!-- semifold:release version=0.2.2 -->
## v0.2.2

### Bug Fixes

- [`3db2a9d`](https://github.com/noctisynth/qq-cli/commit/3db2a9d79ebe5f16c29770cf01bb2cd807be7259): Export a generic agent skill that reads task guidance from the installed CLI to avoid version mismatches. ([#5](https://github.com/noctisynth/qq-cli/pull/5) by @fu050409)

### New Features

- [`3db2a9d`](https://github.com/noctisynth/qq-cli/commit/3db2a9d79ebe5f16c29770cf01bb2cd807be7259): Send local audio as QQ voice messages. ([#5](https://github.com/noctisynth/qq-cli/pull/5) by @fu050409)
<!-- semifold:release:end -->

<!-- semifold:release version=0.2.1 -->
## v0.2.1

### Chores

- [`c79c5f9`](https://github.com/noctisynth/qq-cli/commit/c79c5f9238d3c7aa3de13316051418b724d9e686): Normalize Windows launcher fixture paths and verify the complete macOS adapter bundle in CI

### New Features

- [`f5f42d1`](https://github.com/noctisynth/qq-cli/commit/f5f42d1871ab464de080c235649e5129d251a915): Add explicit continuous event observation with bounded I/O, output, deduplication and identity checks
- [`a53555e`](https://github.com/noctisynth/qq-cli/commit/a53555e17ae5ca4de4af43fd4ca330ceac771bd0): List pending ordinary friend requests with exact approval flags through a bounded managed runtime adapter
<!-- semifold:release:end -->

<!-- semifold:release version=0.2.0 -->
## v0.2.0

### Bug Fixes

- [`e9967ae`](https://github.com/noctisynth/qq-cli/commit/e9967aeecec91d3b56dc4e73c880575703f279bd): Preserve empty native names when inspecting unnamed flash file sets
- [`ad16663`](https://github.com/noctisynth/qq-cli/commit/ad1666325a6d235002ee4e6f125100e06b973cc7): Include expanded task guides in macOS packages and accept complete legacy or current installer layouts

### Chores

- [`58765ff`](https://github.com/noctisynth/qq-cli/commit/58765ff3c0f32fe1b1495fe9158b88f0c2524a85): Use a small structural Mach-O fixture for signing synchronization tests
- [`5d84aa5`](https://github.com/noctisynth/qq-cli/commit/5d84aa5943b337014764db496565ec3a03e214b3): Preserve plist fixture scalar types and separate journal teardown from raw-device eject tests
- [`d43f365`](https://github.com/noctisynth/qq-cli/commit/d43f36563b41066abc2cdc5023c5d983cd94ff61): Fix platform scoping for test-only JSON imports and response fixtures

### New Features

- [`328654a`](https://github.com/noctisynth/qq-cli/commit/328654a3aa93ef4e520e3633560787df9a45924e): Add typed account profile, avatar and presence tasks with shared API request recovery and reviewed payload schemas

    Recognize explicit profile failures inside native result data and mark fixed upstream online-device/model compatibility stubs.

- [`9e48e23`](https://github.com/noctisynth/qq-cli/commit/9e48e23a93fb74d0b7cb7492cbd87ca34ab3753d): Call arbitrary backend actions through verified instances with durable request deduplication and secret-free offline receipts
- [`86c8717`](https://github.com/noctisynth/qq-cli/commit/86c8717683ff5962bdf5c52f3d4a38f03b9f82e0): Add offline NapCat API catalog and action descriptions with explicit review boundaries
- [`49857ba`](https://github.com/noctisynth/qq-cli/commit/49857ba83e51f7fbc9e202df155e6bba275bc73d): Add explicit once-only upstream cache cleanup with honest receipts
- [`2aa3b0d`](https://github.com/noctisynth/qq-cli/commit/2aa3b0d3cbb33a8374f7af39357d7a0f33ab65c4): Add reviewed credential and native packet tool contracts and policies
- [`52362ae`](https://github.com/noctisynth/qq-cli/commit/52362ae7194e2ed431e62e93fd57d7c77176f496): Add contact and group card generation, source-bound buttons and reviewed Ark tools
- [`b9167e8`](https://github.com/noctisynth/qq-cli/commit/b9167e8d689158934442d27a5b17da9c271e3a99): Add bounded contact profiles, categorized and one-way friend snapshots, remarks, deletion and explicit request decisions
- [`1d1940d`](https://github.com/noctisynth/qq-cli/commit/1d1940dac6a496965be6229272bae335b4a45ad7): Import local custom emojis with durable content-bound snapshots
- [`e3a5be1`](https://github.com/noctisynth/qq-cli/commit/e3a5be159212b83ade74e9a76df48d69ed62a14c): Add own-account favorite summaries and explicit emoji metadata management
- [`a65fdf3`](https://github.com/noctisynth/qq-cli/commit/a65fdf38d6672f0b3c90e5af1095819bdd6adb1e): Add scoped file directories, owned uploads and source-verified file URLs
- [`0619bc6`](https://github.com/noctisynth/qq-cli/commit/0619bc636d75fc5ee1f742c0c9db6e2a2585670b): Add explicit flash transfers and bounded persistent directory snapshots
- [`f7817f3`](https://github.com/noctisynth/qq-cli/commit/f7817f33d8018fd0c4081068ed7efaaa32e44bee): Add bounded group album queries and explicit resource uploads and interactions
- [`2bac75b`](https://github.com/noctisynth/qq-cli/commit/2bac75bf3333a44689fb0f582a0423f81bdd7eb8): Add group announcements, bounded essence snapshots and exact tuple removal
- [`1d8143e`](https://github.com/noctisynth/qq-cli/commit/1d8143e5cebcf73867ddd5b2686b4823338457be): Add explicit group management commands with typed payload schemas and scoped durable request keys
- [`6d01ed0`](https://github.com/noctisynth/qq-cli/commit/6d01ed02ea23ac1eea01931d262c16bc02e1cafb): Add source-bound group essence, todo states and explicit group sign-in tasks
- [`44163ba`](https://github.com/noctisynth/qq-cli/commit/44163bad242bcac66fc423bc9f07dc2ba82e9530): Add typed group member, detail, extension, share, honor, mute and mention quota queries
- [`3e1f592`](https://github.com/noctisynth/qq-cli/commit/3e1f59259443aed0ff017752801f4961b830c147): Add bounded group request sources and explicit durable decisions with safe request flag projection
- [`1c0ea4e`](https://github.com/noctisynth/qq-cli/commit/1c0ea4ef91d1ffb15e5ed60b8317eb944947f25e): Add signed single and merged forwards with explicit self-copy scope and recoverable minimal message receipts
- [`1712deb`](https://github.com/noctisynth/qq-cli/commit/1712deb66b1b504e31f2918ac84e147785c84102): Add explicit message reactions, bounded reactor lists, pokes and input-status tasks
- [`96cc959`](https://github.com/noctisynth/qq-cli/commit/96cc959a1bee5c318c5c9f0f8f46007d47b9d40a): Add verified message recall and explicit read marking with source-bound request keys and raw reference permissions
- [`d1fe64d`](https://github.com/noctisynth/qq-cli/commit/d1fe64d7727d822894f0f0a7f9c5ccaa73df0955): Add bounded native API streams and verified chunked file transfers
- [`81aa935`](https://github.com/noctisynth/qq-cli/commit/81aa935c49a7aca0e13ea81393686c0ad3f9dbee): Add explicit private online file and directory transfer workflows
- [`0e4a2ab`](https://github.com/noctisynth/qq-cli/commit/0e4a2ab1dc8402e1d99c65b58e66b386fda9c623): Add profile likes and user presence tasks with expected UID checks and complete reviewed account payload schemas
- [`f1cd02a`](https://github.com/noctisynth/qq-cli/commit/f1cd02a034c007c45b4e292781b5c66de4a423c7): Add explicit QQ-space publishing and document channel compatibility stubs
- [`29d6ac5`](https://github.com/noctisynth/qq-cli/commit/29d6ac56bebb65b02f233beb58fb37d97238fd8e): Add scoped voice downloads and explicit once-only speech transcription
<!-- semifold:release:end -->

<!-- semifold:release version=0.1.1 -->
## v0.1.1

### Bug Fixes

- [`b19f3ec`](https://github.com/noctisynth/qq-cli/commit/b19f3ecffc30b4e17f94b24d4f9327009c8ef1fa): Resolve Electron entries relative to the application, restore QQ launcher metadata after initialization, and audit physical adapter paths through Electron original-fs. Resolve private workers from the running kernel image so command-link upgrades cannot redirect them.

    Check authenticated pending runs before reporting login status and verify private-state and lifecycle-lock ACLs. Add explicit bounded Keychain system authorization while keeping default credential access noninteractive.


### New Features

- [`bff96bc`](https://github.com/noctisynth/qq-cli/commit/bff96bc5b1e5201637a14a821ac184804f1ddd4a): Add the original macOS Framework adapter, validated entry orchestration, isolated launch inputs and complete adapter resource generations. Prepare reviewed package entry changes without modifying the original QQ installation.

    Inspect native payloads and publisher signatures, inventory application trees and Framework links, and verify ACLs, filesystem flags, extended attributes, resource forks and compressed metadata. Stage, harden and exclusively publish verified private copies using bounded owned workers.

    Verify empty extended attributes through the controlled application copier, retaining strict missing-attribute rejection without relying on macOS-version-dependent ditto fixture behavior.

- [`75451d6`](https://github.com/noctisynth/qq-cli/commit/75451d6cbd44e8f7d789721e97f1374704534be5): Pin Framework v4.18.41 and its Apple Silicon native payloads, authenticate the fixed official QQ source, and bind its reviewed signing roles to deployment plans. Plan entry and adapter bytes before publication.

    Assemble private applications, runtime layouts, credentials and fixed configuration under authenticated durable intents. Reserve instances through the shared creation protocol and retain unknown outcomes without replaying deployment effects.

- [`cdf9ecd`](https://github.com/noctisynth/qq-cli/commit/cdf9ecde73734515939cc036c40d56e021536c9f): Add native Apple Silicon CI configuration and reproducible allowlisted development archives with checksums. Provide a macOS user installer with validated archives, retained version slots, atomic command switching and non-destructive uninstall.

    Support reviewed Framework v4.18.41 and v4.18.38 profiles, authenticated update and rollback while preserving instance data and recovery intent. Bound source finalization within startup deadlines and preserve the original failure during cleanup.

    Include both Windows and macOS packages in GitHub Release assets. Collect packages from the same quality run, verify their versions and original checksums, and generate a shared checksum manifest for automatic installation on both platforms.

- [`d26e24b`](https://github.com/noctisynth/qq-cli/commit/d26e24b2ea670ddb95e4933b4c4087902a9c8835): Acquire authenticated QQ disk images into a private cache while preserving quarantine. Verify read-only mounts, metadata transitions and boot-scoped media identities.

    Journal and supervise one-shot attachment and release, pin original disk devices, reconcile media disappearance, and recover owned mount-directory cleanup for subsequent requests without replaying unknown effects. Align bounded TLS fixture deadlines while retaining timeout coverage.

    Read system mount and media property lists directly, allowing opaque binary/date metadata without weakening required device, ownership, read-only or generation checks. Avoid JSON conversion failures caused by unrelated metadata in system reports.

    Allow unrelated system image entries to omit the optional encryption field while still requiring an explicit unencrypted declaration for the selected managed image.

    Keep positive release fixtures bounded while waiting for authenticated device disappearance through read-only recovery. Assert actual unmount/eject success and reject any redispatch, instead of assuming eject completion synchronously removes all system observations.

- [`472f90f`](https://github.com/noctisynth/qq-cli/commit/472f90f837bad6d64a03d466368d255551861d48): Connect macOS CLI startup, read-only preparation diagnostics and exact software/startup compatibility evidence. Group platform and worker responsibilities and separate runtime-material persistence, recovery and orchestration.

    Support authenticated stop, removal, restart and stopped-instance startup. Verify original process generations and completed stop proofs, preserve data, and prevent retired creation requests from resurrecting removed instances.

- [`1878b58`](https://github.com/noctisynth/qq-cli/commit/1878b58ddfcc11df7b090a7f461aedf1264ac0ab): Add Apple Silicon process identity, executable discovery, generation-bound stop/suspend/resume, and exact backend socket ownership checks. Recover authenticated services into guarded HTTP and WebSocket transports.

    Store credentials in macOS Keychain and durably publish state through pinned directories, revalidating original state and lifecycle locks around startup dispatch.

- [`21710d3`](https://github.com/noctisynth/qq-cli/commit/21710d37ea34d19c32c6bc59e18b6cbfdb963b1f): Reuse authenticated QQ profile data across same-instance runs and keep outgoing attachment snapshots readable by the current run and authenticated stopped ancestors. Reject unrelated instances, unproven runs, path escapes and writes.

    Honor the explicit Keychain authorization timeout, with a maximum 1800-second budget, and support password-based authorization recovery across CLI upgrades while preserving existing credentials.

    Present Windows and macOS in one installation and maintenance flow. Provide release installers with automatic download and verification on both platforms; users need no source checkout, compiler or manual hash verification. Keep development instructions in the contributor guide and acceptance records in internal context.

- [`80c2533`](https://github.com/noctisynth/qq-cli/commit/80c25334458151507f2efbe1ee7d2b9fc1dd4ea4): Build exhaustive inside-out macOS signing plans with fixed role entitlements and ad-hoc signing of isolated QQ copies. Verify Mach-O payload preservation and bounded tree transitions.

    Isolate policy checks and supervise signing independently of CLI lifetime, reuse unchanged inventory reads, and synchronize signed files and replacement directories before reporting completion.


### Refactors

- [`80ed406`](https://github.com/noctisynth/qq-cli/commit/80ed40610c6d4865bea784195fca038933e0ecc2): Isolate Windows native capabilities behind platform modules and fix non-Windows compilation while preserving existing Windows behavior. Add native Apple Silicon offline checks and ephemeral TLS fixtures.

    Keep test-only creation helpers out of production builds and remove an unused Windows startup method so native warning-as-error checks remain clean.

    Give ephemeral TLS test certificates distinct CA/server identities and an explicit authority key identifier so Windows can verify the synthetic certificate chain without changing system trust or production validation.

    Start synthetic HTTP request deadlines only after managed fixture setup, avoiding preparation-time races in native Windows CLI tests while retaining bounded request checks.
<!-- semifold:release:end -->

<!-- semifold:release version=0.1.0 -->
## v0.1.0

### Bug Fixes

- [`0303487`](https://github.com/noctisynth/qq-cli/commit/0303487928c679bfd329b477dad54daf25c53d0e): Accept explicit slash-prefixed UUIDs as opaque group-file identifiers so verified file messages can produce download references, without allowing local paths or changing byte-only downloads.
- [`a5af76b`](https://github.com/noctisynth/qq-cli/commit/a5af76b9dc3f85a60ca9f23cf2c8a9b50438c627): Handle NapCat typing notifications with a zero group sentinel without stopping event subscriptions.
- [`f2eb699`](https://github.com/noctisynth/qq-cli/commit/f2eb699d6c5adf5f25226bcc7c76c663a434c5b3): Recognize a revalidated, identity-matching anchor-only history page as the accessible backend boundary; retain partial results for other repeated pages.
- [`be8a4d7`](https://github.com/noctisynth/qq-cli/commit/be8a4d70e7795aa6ae6675f39248e9988c19f09c): Revalidate the complete instance and installation snapshots before acknowledging stopped state. Preserve concurrent registration changes and the completion proof, and report an unknown outcome without repeating native stop effects when acknowledgement no longer matches.
- [`697ad8e`](https://github.com/noctisynth/qq-cli/commit/697ad8e751826a1fa6ee93d1b1ddd1976b0ec0ff): Launch the native loader from its verified per-run working directory instead of the fixed installation, preserving absolute loader arguments and launch-input binding.
- [`dea5378`](https://github.com/noctisynth/qq-cli/commit/dea5378119ff145f785ae1f914112b9a285b8a81): Remove runtime refusal based solely on unresolved NapCat licensing scope. Keep license review informational and retain artifact integrity, compatibility, process ownership and account checks. Allow installation manifests without an authorization annotation while accepting existing signed annotations.
- [`e5bd8fc`](https://github.com/noctisynth/qq-cli/commit/e5bd8fce6bd3b48961b86c05cea8fd5a53b0836a): Recover the original credential namespace after packaged-host directory redirection, verify QQ entries embedded in ASAR archives, accept standard Windows environment names, and pass ordinary drive paths to the upstream launcher. Validate native inputs before committing dispatch intent.
- [`bd640a3`](https://github.com/noctisynth/qq-cli/commit/bd640a3e1d36150984cf5055d9fa56d20788ba22): Coordinate native credential calls across CLI processes with a bounded, noninheritable, thread-bound mutex. Preserve credential targets and persistence, reject unavailable or abandoned coordination, and retain concurrent recovery coverage without credential or effect retries.
- [`c7f1317`](https://github.com/noctisynth/qq-cli/commit/c7f131766352e860565fedcd0df54e58cd0fd051): 加入单源契约防回退门禁及完整帮助核对，保留旧集合游标的规范化快照摘要；补齐文本标准长度约束并收敛响应分派维护点。
- [`26353ec`](https://github.com/noctisynth/qq-cli/commit/26353ec075b5686537aa2b32f6c56a527c13296f): Reject stale successor-preparation retries after the successor was explicitly stopped, instead of starting another run through restart or update recovery.
- [`9072544`](https://github.com/noctisynth/qq-cli/commit/907254469e708977a3fe04df18e8bcc750105d2c): Include the offline not_started status in the response schema and explicitly mark its identity unverified. Keep empty-state status free of credential access, state creation and application probes.
- [`43bfee9`](https://github.com/noctisynth/qq-cli/commit/43bfee927008e2f21be07e512d4db436a86a8ce8): 输入 Schema 按 Clap 实际解析类型派生，必选、互斥和附件组合预算复用实际校验规则；非法标识、时间与范围在访问状态前拒绝。
- [`9b49ee8`](https://github.com/noctisynth/qq-cli/commit/9b49ee8c099a794a8a5dcba0a0088b1fdcb91465): Skill与命令自省从实际输出类型生成契约，删除通用JSON响应迁移桥，恢复已确认账号结果的必需作用域约束。
- [`aa5c6cd`](https://github.com/noctisynth/qq-cli/commit/aa5c6cdd798fbccef72622ee3fdc00358c4b6acc): 事件流、通知和恢复统计改用实际 Rust 枚举派生 Schema，预流错误复用实际错误类型，删除最后手写输出契约。
- [`2a6e5fb`](https://github.com/noctisynth/qq-cli/commit/2a6e5fbfcf34373462deb5098d142644b374f81a): 安装管理命令从实际 Rust 输出类型派生 JSON Schema，统一响应常量和容器，补充严格契约验证；保留现有 JSON 字段和退出行为。
- [`75e9d30`](https://github.com/noctisynth/qq-cli/commit/75e9d3049fab2af79c2d489024463fee7c50e8bc): 实例状态、生命周期和诊断输出改用实际 Rust 类型生成 Schema，删除对应手写响应契约并保留现有字段。
- [`a24d900`](https://github.com/noctisynth/qq-cli/commit/a24d90093922d605d8db7c37f2925eedb9a8a4fd): 消息、递归转发和媒体读取使用实际类型生成 Schema；历史和导出共享类型化分页及部分结果容器，移除对应手写输出定义。
- [`a1c78cd`](https://github.com/noctisynth/qq-cli/commit/a1c78cd053bee33ea313cc8a4039c95e8005dc21): 联系人、群、成员和最近会话改用类型化输出与派生 Schema，集合分页精确区分结束页和续页，移除对应手写响应定义。
- [`68c8845`](https://github.com/noctisynth/qq-cli/commit/68c88455d24f6182e8abbe216536b41c388c0e30): 发送、回复、请求查询和附件结果从实际类型生成 Schema，统一附件指纹与状态；公共错误详情和下一步提示使用封闭类型，保留账本兼容与防重行为。
- [`61dea2f`](https://github.com/noctisynth/qq-cli/commit/61dea2fa02e192b8cd0c3f94d2a7fe3403de1fbf): Validate the running NapCat version before status reports readiness or acknowledges a changed account, using the same compatibility guard as domain operations.

### Chores

- [`c1d86f7`](https://github.com/noctisynth/qq-cli/commit/c1d86f76c679a2b21b90a663ed3b2d1000df4f77): Add Windows quality checks and Semifold-managed GitHub releases with validated CLI assets and workspace lock synchronization.
- [`38f4d4f`](https://github.com/noctisynth/qq-cli/commit/38f4d4fd00fb8832ac06cad385a3d8813dfff905): Make agent-assisted setup the README entry point and separate confirmed user-facing issues from internal verification notes.
- [`de7cde7`](https://github.com/noctisynth/qq-cli/commit/de7cde7b2df494b56bf97c806090357071742754): Prepare the initial stable 0.1.0 release through Semifold prerelease graduation.
- [`526dfbc`](https://github.com/noctisynth/qq-cli/commit/526dfbc3fc48377043179303c9a0b02a060f2b4e): Clarify backend member-role snapshot freshness in command help, discovery skill and usage documentation.
- [`3c06226`](https://github.com/noctisynth/qq-cli/commit/3c06226d6e4e1788fdadc379ba69526a264c6bbb): Use QQ CLI as the display name, guide GitHub visitors through agent-assisted installation from a repository URL, and credit NapCat.
- [`feffbda`](https://github.com/noctisynth/qq-cli/commit/feffbdad0f500aeace64123a4dfbb0e0d3897ab1): Remove the Semifold setup action's temporary installer before release staging, reject unexpected workspace changes, and reuse the checked Windows target when packaging.
- [`9898582`](https://github.com/noctisynth/qq-cli/commit/98985827727658c9f573bf8f52d43af3fd8a9285): Document the shared private HTTP transport and separate OneBot, management protocol and runtime ownership responsibilities; correct the obsolete installation license gate description.
- [`c32680a`](https://github.com/noctisynth/qq-cli/commit/c32680ac622818e53888e84d3ebc2f83f4a715e5): Document code ownership and maintenance entry points, separate large unit-test modules, and add architecture boundary checks to the standard development validation workflow.
- [`d0db044`](https://github.com/noctisynth/qq-cli/commit/d0db044328098a81b1af5551e25366d9ef9d9ee9): Define the complete coding-agent CLI contract for profiles, conversations, history, messaging, media, events, discovery, recovery, and delivery acceptance; align project guidance and implementation tracking.
- [`9a873f6`](https://github.com/noctisynth/qq-cli/commit/9a873f69878be52510d79e855dd1baa1c9a00a15): Document task-focused QQ guidance and provide a portable skill package with recipient discovery, bounded reads, replay-safe writes, media, events and runtime instructions. Document event streaming output, bounded stdout behavior and remaining real-session acceptance limits. Explain event schema discovery and pre-ready errors separately from stream records. Document offline self-owned attachment cleanup, retention and preserved unknown outcomes. Explain attachment input limits and unobservable transfer receipts without authorizing resend. Document conditional file-byte downloads, ambiguous image aliases and missing backend-byte capability without retry guidance that could change sources. Explain scoped image HTTPS downloads and URL-suppressed history references without exposing raw URLs or suggesting alternate sources. Explain unverified preparation phases and offline stopped-instance receipt lookup without treating planned endpoints as live APIs. Document verified transport kernels as separate from managed startup acceptance and specify the WebSocket handshake receive budget. Document signed-runtime-only transport selection, synthetic CLI coverage and remaining startup, login recovery and real protocol acceptance.
- [`cc25695`](https://github.com/noctisynth/qq-cli/commit/cc25695c8dc257ce5f3886a9a5c6b834c8b74b53): Document the planned NapCat HTTP CLI commands, configuration, JSON output, guarded text sending, and implementation scope; update user-facing project and contribution guidance.
- [`4fbbf7a`](https://github.com/noctisynth/qq-cli/commit/4fbbf7adbc7bdb59ee7f9828008dbbcffb0d9b7f): Explain local checkpoint ownership, replay limits and verified message/recall/recovery behavior in the runtime guides.
- [`3bb3b5c`](https://github.com/noctisynth/qq-cli/commit/3bb3b5ce90da48dab3c4fc8f0b7b90c09e5cdd5c): Clarify that expanded forwarded messages contain backend-returned nodes and may omit messages visible in QQ; record the observed upstream completeness limit.
- [`a62991f`](https://github.com/noctisynth/qq-cli/commit/a62991f42d4e322e8187e4542ac9d286182699e0): Document verified contact/group/recent-conversation discovery and detail reads, including the display-field filtering scope of recent conversations.
- [`d20fec8`](https://github.com/noctisynth/qq-cli/commit/d20fec87bad3b2b46229446bcf4ac260549d5079): Document verified group details and member pagination, text send/reply, incoming events, history, search and export.
- [`4b57e00`](https://github.com/noctisynth/qq-cli/commit/4b57e0024e9c2a6f0b09eb2bded9cc576d807417): Document verified private image and file downloads with byte-for-byte matching source attachments.
- [`1d829e4`](https://github.com/noctisynth/qq-cli/commit/1d829e4c7d13715e189aa6145cff00c1e8dd7852): Document verified NDJSON export, checkpoint continuation, completed resume and filtered export.
- [`6a5d0a3`](https://github.com/noctisynth/qq-cli/commit/6a5d0a3e0146b36f9d8b21eb3e7e6d036e00a9c7): Document verified text, image and file message reads and distinguish ordinary expansion from unverified real forwarded-message expansion.
- [`ed50d3f`](https://github.com/noctisynth/qq-cli/commit/ed50d3fa776f376a08fdf6116405f54accddc28a): Document verified scoped text search, cursor continuation, time filtering and empty results.
- [`f2eb699`](https://github.com/noctisynth/qq-cli/commit/f2eb699d6c5adf5f25226bcc7c76c663a434c5b3): Document the verified private history continuation and image/file sending workflow without claiming full archives or observable transfer completion.
- [`242eee1`](https://github.com/noctisynth/qq-cli/commit/242eee1439f214cfee715df7c0636d09fa92b585): Document installation acquisition limits, current authorization refusal, and the remaining real download verification.
- [`9a873f6`](https://github.com/noctisynth/qq-cli/commit/9a873f69878be52510d79e855dd1baa1c9a00a15): Define CLI resource and task boundaries, retaining distinct contacts, groups, conversations, replies and exports; clarify automatic instance selection, recoverable installation ownership and removal, concise output and safe retries.
- [`e7c20a8`](https://github.com/noctisynth/qq-cli/commit/e7c20a825d4745f66dca45019850eec0d9c57f3a): Document stopped-instance unregistration, preserved runtime data and removal result semantics.
- [`746eb8c`](https://github.com/noctisynth/qq-cli/commit/746eb8c46edc76b2ec507d3509bcc8090676ff0c): Document verified stopped-instance removal, idempotent completion and preservation of installation/runtime/request data; keep the runtime task guide within its existing agent text budget.
- [`cb4dae9`](https://github.com/noctisynth/qq-cli/commit/cb4dae99b74ddf80958db4fe0ac20419f364590e): Document verified restart and stop/start recovery, local compatibility evidence and the need to follow status after login-required or uncertain startup results.
- [`f94182d`](https://github.com/noctisynth/qq-cli/commit/f94182d9a1f8a2f7e7cd46da69da57d4d1a3dc1d): Document the verified private text send, receive event and recent-history workflow, including the remaining no-progress pagination boundary.
- [`dcc390c`](https://github.com/noctisynth/qq-cli/commit/dcc390c35d3fe064bd4f79d773977982ceeb6a90): Document bound-service login confirmation and the remaining initial discovery, QR and startup lifecycle work.
- [`8ab8eb6`](https://github.com/noctisynth/qq-cli/commit/8ab8eb61c6307673dddd6c43bd1f4d6bf9275eab): Extend the CLI design with agent-managed NapCat preparation, configuration, startup, readiness and recovery, including login challenges and shared-window lifecycle constraints.
- [`573b845`](https://github.com/noctisynth/qq-cli/commit/573b84575c4512e6c053dec5eb37d4137eea185f): Document verified simultaneous login and reuse of two distinct experimental accounts, explicit selection, and shared QQ data limitations.
- [`bd640a3`](https://github.com/noctisynth/qq-cli/commit/bd640a3e1d36150984cf5055d9fa56d20788ba22): Document the separate native credential synchronization boundary and keep unsafe allowances scoped to explicitly audited capability modules.
- [`5730d89`](https://github.com/noctisynth/qq-cli/commit/5730d898357c111bfa3862604fcde0c4ba2bc7c5): Document verified native Ctrl+C subscription cancellation, exit code 130 and continued QQ availability.
- [`4e9d83c`](https://github.com/noctisynth/qq-cli/commit/4e9d83c19c33ae3a7ebf7f214bec015d95f17f65): Document explicit stop effects on the shared QQ window, preserved state, completion reuse and unknown-outcome handling in user and agent guidance.
- [`0303487`](https://github.com/noctisynth/qq-cli/commit/0303487928c679bfd329b477dad54daf25c53d0e): Document live private replies, self-only group mentions, and byte-identical group image/file download checks, distinguishing API evidence from pending window confirmation.
- [`697ad8e`](https://github.com/noctisynth/qq-cli/commit/697ad8e751826a1fa6ee93d1b1ddd1976b0ec0ff): Document instance reuse verification, isolated launch working directories and remaining real lifecycle prerequisites.
- [`d9c1a68`](https://github.com/noctisynth/qq-cli/commit/d9c1a68adc6a5dbe3cc37ad110eadf0a73a252ff): Update the CLI technical plan and development guidance to use Rust and Cargo while preserving the existing NapCat HTTP command contracts.
- [`b0bebab`](https://github.com/noctisynth/qq-cli/commit/b0bebab2ebc1509d5eba5fb0a5a7fc94fae8677f): Document signed first-service discovery, its connection limits, and remaining real QQ compatibility and startup verification.
- [`e51d9c0`](https://github.com/noctisynth/qq-cli/commit/e51d9c011fabdfaf58014981067fdc889c9ef320): Document verified start reuse and distinguish it from the unfinished new instance lifecycle.
- [`451fc93`](https://github.com/noctisynth/qq-cli/commit/451fc938dc7248b1fb61b7b2a84b94ed3530b089): Document startup input check ordering, candidate limits, compatibility refusals and remaining dispatch verification.
- [`cfb8816`](https://github.com/noctisynth/qq-cli/commit/cfb881682f2aa6a191f28ad207f571aab88e1cbc): Document fixed-version live maintenance acceptance, explicit trial/deadline usage and the unresolved Windows protection observation.
- [`a844d25`](https://github.com/noctisynth/qq-cli/commit/a844d2565d0ffab80ad39c77c623c36954982fce): Document pending-maintenance start/restart guidance and original-material requirements before source-version recovery.
- [`da02b62`](https://github.com/noctisynth/qq-cli/commit/da02b628061518398cfde53d405f94bad3b87afc): Clarify explicit installation acquisition before startup or updates, and document verified cache reuse, referenced-installation protection, uninstall and reinstall behavior.
- [`0f52b15`](https://github.com/noctisynth/qq-cli/commit/0f52b15593c7ab1e4f48bd9220bd64b346f38093): Record the requested preserve bump policy for the initial release configuration.
- [`fece2cb`](https://github.com/noctisynth/qq-cli/commit/fece2cbc6bc2b43c02b9e8f74b5b76f1dafcdaad): Document the two fixed Framework artifact versions and distinguish static artifact review from real QQ compatibility.
- [`a0f6b9b`](https://github.com/noctisynth/qq-cli/commit/a0f6b9b083ca419ce889f6cb56fed3d7cb556110): Align stream scope, checkpoint selection and partial-exit instructions; audit every command schema/help entry and task route while documenting remaining response-schema precision limits.
- [`dea5378`](https://github.com/noctisynth/qq-cli/commit/dea5378119ff145f785ae1f914112b9a285b8a81): Clarify the distinction between an independent API client, local execution, official downloads and redistribution under NapCat's fixed custom license; remove documentation that describes unresolved licensing as a runtime gate.
- [`0356d93`](https://github.com/noctisynth/qq-cli/commit/0356d93348f4cc4fb0a93a13bad4032704cbf050): Link agent setup instructions and release downloads to the public noctisynth/qq-cli repository.
- [`e5bd8fc`](https://github.com/noctisynth/qq-cli/commit/e5bd8fce6bd3b48961b86c05cea8fd5a53b0836a): Document first-combination startup trials and preservation of the original operation key after uncertain results.
- [`9f6a929`](https://github.com/noctisynth/qq-cli/commit/9f6a9296a4089b9e66e2265e3c0801107e02c3d3): Explain status loginObservation hints, their separation from verified account identity, and management failure handling in the runtime skill and public CLI documentation.
- [`100b0c5`](https://github.com/noctisynth/qq-cli/commit/100b0c55d56b2e2b00483bca0528226bff88e94f): Preserve native launch failures in test diagnostics instead of masking them with an empty recovered handle.
- [`7234c1f`](https://github.com/noctisynth/qq-cli/commit/7234c1fe882c5eba07178ea420e043bf1b5b4dfb): Document restart recovery and distinguish an uncertain original operation from a new maintenance action on its successor.
- [`7c3a2d2`](https://github.com/noctisynth/qq-cli/commit/7c3a2d2defd88a9023304a5b11e59d34db2f3d2b): Rewrite the README as a user guide with setup, agent workflows, instance management and practical limitations.
- [`26353ec`](https://github.com/noctisynth/qq-cli/commit/26353ec075b5686537aa2b32f6c56a527c13296f): Document rollback selection, missing-history behavior and the distinction between recovery of an original action and a new maintenance action.
- [`66faee7`](https://github.com/noctisynth/qq-cli/commit/66faee7146c5491ecd076058d16c18b1b4e92a0a): Make the agent skill self-contained for CLI installation, PATH recovery, skill export destination requirements and first QQ login; remove stale development notes.
- [`786e44b`](https://github.com/noctisynth/qq-cli/commit/786e44b8675f97c596a52cd436438a91285c9f89): Move internal engineering context out of public documentation and exclude it from source distributions.
- [`83798b9`](https://github.com/noctisynth/qq-cli/commit/83798b90e0650bcb9a07f42823b329c15992858e): Document the phased migration to actual serialized Rust contracts with Schemars-generated output schemas and Clap-derived inputs.
- [`c5002f9`](https://github.com/noctisynth/qq-cli/commit/c5002f9aa69f8d6a8fdb1d689dd6673f0d560f23): Explain stopped-instance start, successor preparation recovery and the requirement to verify the account again after login.
- [`91a5d0e`](https://github.com/noctisynth/qq-cli/commit/91a5d0e4477d086d129f282322502ec17cf95e2b): Document installed-target update behavior, missing-installation actions and recovery without automatic restart retries.
- [`3a1cb0f`](https://github.com/noctisynth/qq-cli/commit/3a1cb0f5b9569bdf113a985ecd7081a44f81d6f9): Verify stable instance creation keys across four independent synchronized test processes, checking one fresh reservation, one registration and one shared run without runtime preparation or process dispatch.
- [`9d6ea85`](https://github.com/noctisynth/qq-cli/commit/9d6ea853e5f1c56b2e069b2a3c3c14c472d43388): Explain uninstall protection for authenticated rollback references and unpublished successor targets.

### New Features

- [`242eee1`](https://github.com/noctisynth/qq-cli/commit/242eee1439f214cfee715df7c0636d09fa92b585): Connect napcat install to lazy local import and fixed HTTPS acquisition with catalog and authorization checks before input access or credential initialization. Reuse verified cached installations without reopening sources. Keep the unresolved upstream authorization gate closed.
- [`87ade17`](https://github.com/noctisynth/qq-cli/commit/87ade17f658ed2cb891271b60464b71a226eccf9): Add automatic instance creation with a durable internal request key, resume only its matching signed preparation, and reselect instances under the startup lock. Ordinary start returns a precise account-free login checkpoint for a pending instance without dispatching or contacting its API. Preserve authorization and compatibility gates and refuse corrupt or removed creation state.
- [`c3acb9c`](https://github.com/noctisynth/qq-cli/commit/c3acb9cfd58a462a5cd9537a1480112577b34844): Bind verified startup inputs, prepared runtime material, original loader arguments and filtered environment to the persistent startup target before the once-only native dispatch. Reject changed complete inputs before allocating a job or creating a process.
- [`451fc93`](https://github.com/noctisynth/qq-cli/commit/451fc938dc7248b1fb61b7b2a84b94ed3530b089): Add bounded read-only startup input checks covering authorization, unique pinned installation integrity, QQ installation discovery and exact Framework compatibility evidence. Keep actual startup blocked until lifecycle verification is complete.
- [`dcc390c`](https://github.com/noctisynth/qq-cli/commit/dcc390c35d3fe064bd4f79d773977982ceeb6a90): Let status confirm login through an existing signed service binding, promoting only a matching online identity to ready. Preserve unverified status before service binding and reject concurrent instance or installation changes.
- [`b0bebab`](https://github.com/noctisynth/qq-cli/commit/b0bebab2ebc1509d5eba5fb0a5a7fc94fae8677f): Persist expected service image and endpoint before process creation, then discover the exact same-job service through one bounded zero-byte connection from pending status. Retain and sign its binding before API use; recover existing bindings without reconnecting or guessing legacy inputs.
- [`a844d25`](https://github.com/noctisynth/qq-cli/commit/a844d2565d0ffab80ad39c77c623c36954982fce): Persist authenticated version-maintenance intent before stopping its source run. Protect the target, block original-version start/restart, transfer the authority to generation publication atomically, and refuse signing-key replacement when a registry maintenance marker remains.
- [`4fbbf7a`](https://github.com/noctisynth/qq-cli/commit/4fbbf7adbc7bdb59ee7f9828008dbbcffb0d9b7f): Add scoped signed event checkpoints, bounded conversation history recovery on resume/reconnect, stable live/history deduplication and explicit recovery summaries without claiming continuous delivery.
- [`e5bd8fc`](https://github.com/noctisynth/qq-cli/commit/e5bd8fce6bd3b48961b86c05cea8fd5a53b0836a): Allow an explicitly requested new-instance compatibility trial bound to exact verified inputs, without recording unsupported combinations as successful evidence.
- [`9a873f6`](https://github.com/noctisynth/qq-cli/commit/9a873f69878be52510d79e855dd1baa1c9a00a15): Implement modular Rust command discovery, scoped configuration and credentials, bounded HTTP reads/history/export and guarded atomic media-byte decoding, durable text and attachment send/reply intents with strict receipt/schema validation and scoped unknown-result guidance and full synthetic send/reply CLI validation, signed attachment ownership with quota and journaled pruning, and event streaming with bounded stdout and typed output schemas.

    Add portable task skills, verified installation preparation/removal primitives and layered QQ/NapCat compatibility diagnostics. Runtime lifecycle, full media integration and complete product acceptance remain under development.

    Add a separately bounded media-byte transport and scoped file-download CLI with fail-closed filename aliases. Share message segment definitions across event, message get and history/search schemas, including partial-result pagination contracts. Carry one cooperative command deadline through preparation and domain operations instead of restarting its budget at each stage. Bind media references to message element positions and audited image resource identities without persisting URLs or rotating keys; reject ambiguous legacy filename references. Add dedicated certificate-verified image HTTPS streaming from fresh message elements, isolated from backend credentials, with guarded atomic output and synthetic TLS/account-change verification. Add fixed-release pre-login configuration rendering with loopback-only endpoint roles, separate random API/admin/JWT secrets and no account preset. Add signed private runtime preparation with protected credential recovery, claimed partial-file repair, explicit no-replace Win32 publication and phase-gated API access. Preserve offline write receipts while stopped; actual process startup and listener ownership remain pending. Add a signed at-most-once startup dispatch journal with durable intent before starting state, conflict checks and conservative interruption/receipt-failure recovery. Dispatch does not imply verified process or listener ownership. Reserve each instance/run before its request index and registry transition, preventing a different request key from dispatching the same run after interrupted persistence. Add query-only pinned process identity observations using exact creation ticks, image path and zero-time exit checks; ownership and listener binding remain pending. Add an isolated, documented Win32 job boundary using fixed Microsoft bindings, private random names, owner/System access and bounded member snapshots. Preserve processes when handles close; native-loader descendants and complete lifecycle integration remain under development. Add atomic root-process creation with a job attribute list, inheritance limited to a query-only job handle and explicit NUL streams, bounded Unicode command/environment encoding and identity capture from the original returned process handle. Root lifetime retention is verified with original test children; native-loader descendants and lifecycle integration remain pending. Add query-only job retention in a pinned, identity-checked job member, with a noninheritable target-owned handle and conservative unknown outcomes. Original loader/descendant controls verify retention after root exit; durable once-only orchestration and actual QQ compatibility remain pending. Add bounded native IPv4/IPv6 TCP ownership verification for the exact connected loopback stream, matching server tuples to pinned job members before any protocol data. Add an owned OneBot HTTP backend using hyper on the verified socket, shared envelope/media decoding, bounded framing and absolute deadlines. Independent synthetic services verify authentication gating, response limits and no automatic retries; full managed startup remains pending. Add owned WebSocket connection verification before Upgrade/Bearer on the same socket, sharing existing handshake/frame handling and rechecking native ownership afterward. Bound handshake reads to 32KiB before enabling the stream budget; full event recovery and real protocol acceptance remain pending. Add signed, once-only retention journals within the existing state transaction. Persist intent before handle duplication, bind the complete target, reuse historical results and preserve unknown outcomes after interruption; managed lifecycle integration remains pending. Connect fresh startup intents to native dispatch through signed per-run Job journals, persisting the random Job identity before process creation. Refuse repeat dispatch and reopen only the recorded original root with exact process identity and Job membership; full startup trust gates and real descendant compatibility remain pending. Discover only a connected loopback stream's server inside its authenticated Job, matching the exact expected image before reusing stream ownership verification. Add owned event Source connections and drop stale sockets before replacement attempts; full startup and login recovery remain pending. Persist verified service identity and endpoint in the signed run record after once-only Job retention. Recover against the selected run and installation digest, refuse service rebinding and never repeat retention to repair a missing established journal. This does not mark login/API readiness or replace startup trust gates. Route command, event and diagnostic transports through a shared instance-scoped factory. Native run records and managed credential keys cannot downgrade after verification failure; cached write receipts remain available offline. Synthetic CLI fixtures now use original Job-contained Rust relays; CLI traffic always requires signed runtime ownership. Refuse signing-key regeneration when reference or protected lifecycle/attachment namespaces already contain state, preserving original records after credential loss. Add independent managed CLI acceptance for signed service recovery after parent handles close, scoped contact reads, account-change rejection and corrupt/missing-record no-downgrade checks. Migrate send/reply/media/event fixtures to signed Job services and remove every unverified CLI transport fallback.

- [`25052e7`](https://github.com/noctisynth/qq-cli/commit/25052e7ad550173f3f5f480f2fb7e8ff420fe5f1): Add the Rust CLI command skeleton with offline help, version, validated arguments and structured errors; migrate Semifold to Cargo metadata and add locked offline checks. Backend actions remain unimplemented.
- [`c462cfd`](https://github.com/noctisynth/qq-cli/commit/c462cfd6359d37d27d13288503031c6002ab7454): Add a Windows one-command installer for the latest verified GitHub release and enable Semifold crates.io publishing under MIT OR Apache-2.0.
- [`86d8375`](https://github.com/noctisynth/qq-cli/commit/86d8375b542c973d260fe5ffc53feb644701e7d8): Share bounded three-port leases between instance reservation and native startup. Hold the exact planned endpoints through the signed dispatch journal and release immediately before creation; reject busy ports before allocating a job without changing the plan.
- [`cb4dae9`](https://github.com/noctisynth/qq-cli/commit/cb4dae99b74ddf80958db4fe0ac20419f364590e): Persist signed exact local Framework startup observations during explicit lifecycle preflight, requiring the original dispatch input hash and owned live process/identity, and reuse them in startup and read-only diagnostics.
- [`2b32a85`](https://github.com/noctisynth/qq-cli/commit/2b32a8525d76f4aa5c8183e842dec067591480be): Add a bounded, typed WebUI login observation protocol with separate management authentication, fixed routes, filtered phase hints and no automatic retries. This kernel does not initiate QQ login, expose credentials or identify an account; managed transport and CLI integration remain separate work.
- [`f701331`](https://github.com/noctisynth/qq-cli/commit/f7013312eaa6d5008bbcf721e2547bf221f248b7): Connect explicit instance creation to guarded runtime preparation, once-only native dispatch and verified prelogin retention. Preserve creation keys across retries, return an account-free login checkpoint with a precise status action, and refuse replay after an uncertain launch. Production authorization and compatibility gates remain required.
- [`9898582`](https://github.com/noctisynth/qq-cli/commit/98985827727658c9f573bf8f52d43af3fd8a9285): Add fixed-route management HTTP over verified process-owned sockets, sharing framing, byte budgets and identity checks with OneBot. Keep authentication and status credentials separate, reject redirects without retry, and refuse foreign endpoints before sending management data. Signed runtime recovery and CLI integration remain separate work.
- [`0fddad9`](https://github.com/noctisynth/qq-cli/commit/0fddad9a589a4eed93ba795e96f820686f1dcdec): Add the internal owned-instance stop kernel with a shared lifecycle lock, authenticated stop intent and completion records, prelaunch cancellation recovery, and a separate native Job termination capability. Public stop command integration and full lifecycle acceptance remain pending.
- [`26353ec`](https://github.com/noctisynth/qq-cli/commit/26353ec075b5686537aa2b32f6c56a527c13296f): Expose authenticated owned-instance rollback through the shared version-maintenance pipeline. Resolve and recheck the original intent or previous installation, resume pending rollback preparation without toggling versions, and refuse missing history or conflicting actions before stopping a run.
- [`9f6a929`](https://github.com/noctisynth/qq-cli/commit/9f6a9296a4089b9e66e2265e3c0801107e02c3d3): Expose bounded login progress in status through the original signed control binding while OneBot is not ready. Keep account identity unverified until OneBot confirms it; reject management failures and concurrent run changes without repairing missing material or retrying authentication. Add a strict status response schema.

    Check the backend version before identity queries, and distinguish connection refusal or an absent identity from malformed transport or identity responses so protocol failures cannot become login hints.

- [`7bd19e8`](https://github.com/noctisynth/qq-cli/commit/7bd19e87be0b21d122a59bc8eb921cf329fe05e6): Add the internal stopped-instance successor-run reservation and recovery protocol. Preserve instance identity and old material, use signed generation claims and existing creation records, protect internal operation keys and retain authenticated default-instance ancestry. Public startup and restart integration remain pending.
- [`4e9d83c`](https://github.com/noctisynth/qq-cli/commit/4e9d83c19c33ae3a7ebf7f214bec015d95f17f65): Connect napcat stop to authenticated owned-instance maintenance without entering the messaging API, with a strict response schema, deterministic instance selection and reusable completion proofs.
- [`1140739`](https://github.com/noctisynth/qq-cli/commit/11407397d9e30fe217e77c0488702e7f9894dbf1): Extend offline request lookup to signed instance creation and dispatch records, with original instance/run identity, explicit unverified registration state and precise next actions. Enforce shared request keys across message writes and startup, reject inconsistent or conflicting records, and preserve pending outcomes without provisioning credentials or repeating operations. Update response schemas and Agent task guidance.
- [`1773ca4`](https://github.com/noctisynth/qq-cli/commit/1773ca4f2285c0967882b656459099ffe8051bb2): Recover existing signed control process capabilities and original runtime management secrets without repairing missing records, retaining replacement handles or inspecting live logs/cache. Validate current instance, run, installation, endpoint and credential bindings before use. Public status integration remains separate work.
- [`e7c20a8`](https://github.com/noctisynth/qq-cli/commit/e7c20a825d4745f66dca45019850eec0d9c57f3a): Implement napcat remove with authenticated stop prerequisites, durable registration removal recovery and exact default checkpoint retirement. Preserve credentials, runtime material and write history, and reuse completed removals without requiring the old installation.
- [`db6cc93`](https://github.com/noctisynth/qq-cli/commit/db6cc93292243119089a9f32858879018cbee839): Add durable account-free instance reservations keyed by creation request, with signed claims before registration, held local endpoints, exact interrupted-plan recovery and no resurrection of removed instances. Protect creation authority when its signing key is missing.
- [`7234c1f`](https://github.com/noctisynth/qq-cli/commit/7234c1fe882c5eba07178ea420e043bf1b5b4dfb): Implement owned-instance restart under one lifecycle lock, with startup preflight before stop, authenticated successor reuse and unknown-dispatch refusal. Share verified startup responses and their schema with start.
- [`393c449`](https://github.com/noctisynth/qq-cli/commit/393c4494d8cb986277a4914ebc50fec9707ee605): Add a guarded pre-login job retention primitive using a signed control endpoint and full process identity. Require subsequent account API binding to match that identity and refuse missing retention journal repair. Keep the real Framework compatibility and public startup integration gates closed.
- [`e51d9c0`](https://github.com/noctisynth/qq-cli/commit/e51d9c011fabdfaf58014981067fdc889c9ef320): Reuse a verified ready instance from napcat start with live version and account checks. Reject version conflicts and changed accounts without acknowledging them, and prevent --new from reusing a running session.
- [`6d3e6ab`](https://github.com/noctisynth/qq-cli/commit/6d3e6ab32a3be8672d4789d0b468eaa639e23e59): Add lifecycle-transaction startup input revalidation that invokes subsequent operations only when installation identity, QQ paths and the complete supported compatibility tuple still match. Keep dispatch and loaded-file verification requirements separate.
- [`fece2cb`](https://github.com/noctisynth/qq-cli/commit/fece2cbc6bc2b43c02b9e8f74b5b76f1dafcdaad): Add the independently audited NapCat v4.18.37 Framework artifact to the fixed catalog, retaining v4.18.38 as the default. Bind each archive and payload to its own digest without inheriting runtime compatibility.
- [`c5002f9`](https://github.com/noctisynth/qq-cli/commit/c5002f9aa69f8d6a8fdb1d689dd6673f0d560f23): Connect stopped-instance start and successor preparation recovery to the shared preparation, once-only launch and prelogin retention pipeline. Preserve instance identity, use the selected installation version and original signing authority, and keep real compatibility checks before allocation or dispatch.
- [`91a5d0e`](https://github.com/noctisynth/qq-cli/commit/91a5d0e4477d086d129f282322502ec17cf95e2b): Connect installed-target version updates to startup preflight, owned stop and authenticated successor preparation under one lifecycle lock. Reuse the current target or original successor, refuse unknown dispatch, and serialize uninstall across the preflight-to-claim window.
- [`9cd343f`](https://github.com/noctisynth/qq-cli/commit/9cd343f3864811b383112c0ead71bdd69be55391): Add read-only prepared runtime verification inside an existing lifecycle transaction. Verify signed ownership, complete config and credential consistency without repairing material or regenerating secrets before startup dispatch.
- [`9d6ea85`](https://github.com/noctisynth/qq-cli/commit/9d6ea853e5f1c56b2e069b2a3c3c14c472d43388): Add authenticated cross-installation run metadata with backward-compatible generation records. Retain the latest rollback installation across ordinary restarts and protect it from uninstall; keep version-switch dispatch separate from this preparation kernel.
- [`cfb8816`](https://github.com/noctisynth/qq-cli/commit/cfb881682f2aa6a191f28ad207f571aab88e1cbc): Allow explicitly authorized exact-combination trials during NapCat version updates with a total operation deadline, retaining the existing immutable-input and negative-evidence checks.

### Refactors

- [`71b24a7`](https://github.com/noctisynth/qq-cli/commit/71b24a743cfb4134035b211a30f4c3594595b529): Extract an internal stop entry for lifecycle composition while retaining the public stop lock and all original ownership and completion checks.
- [`c32680a`](https://github.com/noctisynth/qq-cli/commit/c32680ac622818e53888e84d3ebc2f83f4a715e5): Organize Rust code into explicit subsystems and focused application use cases. Separate startup presentation from lifecycle capabilities, share ready-result rendering, isolate native run journals/creation/service retention, move concrete diagnostic adapters into application composition, and keep media byte decoding below messaging use cases. Preserve CLI behavior and the narrow unsafe boundary.

    Scope the runtime-material ignore rule to the project root so lifecycle source modules remain tracked.
<!-- semifold:release:end -->
