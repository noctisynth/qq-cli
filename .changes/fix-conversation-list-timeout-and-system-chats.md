---
qq-cli: "patch:fix"
---

Fix `conversation list` against real QQ accounts: raise the default per-request HTTP timeout from 10s to 30s to align with the CLI's 30s default budget (preventing premature `DEADLINE` aborts when NapCat's internal 10s timeout triggers on system chats), bound `get_recent_contact` count by `page_limit`, and skip unsupported system conversation types (such as `chatType: 45` / `peerUin: "0"`) instead of failing the entire page.
