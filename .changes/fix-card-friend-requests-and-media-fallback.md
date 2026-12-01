---
qq-cli: "patch:fix"
---

Fix three issues found during live Apple Silicon macOS verification: accept `errCode` in addition to `result` for `contact card` (`ArkSharePeer`) responses, fix the macOS adapter path to `napcat-data/config/onebot11.json` so `contact friend-requests` installs properly, and fall back to NapCat `get_image` base64 when verified direct CDN HTTPS image downloads fail with `MEDIA_TRANSPORT`.
