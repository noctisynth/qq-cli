---
qq-cli: "patch:refactor"
---

Remove Windows kernel TCP table socket ownership lookup (`src/native/windows/job/tcp.rs`, `BoundStream`, `Win32_NetworkManagement_IpHelper`, and `Win32_Networking_WinSock`); simplify `run_job` pre-login and service binding to verify the loopback endpoint liveness and match the target process directly inside the owned Windows Job.
