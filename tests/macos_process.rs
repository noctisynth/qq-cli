#![cfg(all(target_os = "macos", target_arch = "aarch64"))]
use qq_cli::native::process::{Identity, Pinned, exited, terminate_process_group};
use std::io::{BufRead, Read, Write};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(10)
}

struct Cleanup(Child);
impl Drop for Cleanup {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
    }
}

fn child(name: &str, mode: &str) -> Cleanup {
    Cleanup(
        Command::new(std::env::current_exe().unwrap())
            .args(["--exact", name, "--test-threads=1", "--nocapture"])
            .env("QQ_CLI_SYNTHETIC_PROCESS", mode)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()
            .unwrap(),
    )
}

fn run_child() {
    let Some(mode) = std::env::var_os("QQ_CLI_SYNTHETIC_PROCESS") else {
        return;
    };
    if mode == "ready" {
        println!("synthetic-ready");
        std::io::stdout().flush().unwrap();
    }
    let mut byte = [0];
    let _ = std::io::stdin().read_exact(&mut byte);
    if mode == "exec" {
        println!("exec-ready");
        std::io::stdout().flush().unwrap();
        let error = Command::new("/bin/cat").exec();
        panic!("synthetic exec failed: {error}");
    }
    std::process::exit(0);
}

#[test]
fn terminate_process_group_stops_verified_leader_without_touching_sibling() {
    run_child();
    let mut first = child(
        "terminate_process_group_stops_verified_leader_without_touching_sibling",
        "exit",
    );
    let mut sibling = child(
        "terminate_process_group_stops_verified_leader_without_touching_sibling",
        "exit",
    );
    let owner = Pinned::observe(first.0.id(), deadline()).unwrap();
    let other = Pinned::observe(sibling.0.id(), deadline()).unwrap();
    assert!(!exited(owner.identity(), deadline()).unwrap());
    terminate_process_group(owner.identity(), deadline()).unwrap();
    first.0.wait().unwrap();
    assert!(exited(owner.identity(), deadline()).unwrap());
    assert!(!exited(other.identity(), deadline()).unwrap());
    other.verify(deadline()).unwrap();
    // Repeated termination on an already-exited identity is a clean no-op.
    terminate_process_group(owner.identity(), deadline()).unwrap();
    sibling.0.stdin.take().unwrap().write_all(b"x").unwrap();
    sibling.0.wait().unwrap();
}

#[test]
fn original_child_identity_reopens_and_exit_remains_terminal() {
    run_child();
    let mut child = child(
        "original_child_identity_reopens_and_exit_remains_terminal",
        "exit",
    );
    let pinned = Pinned::observe(child.0.id(), deadline()).unwrap();
    let identity = pinned.identity().clone();
    assert_eq!(identity.process_id(), child.0.id());
    assert_eq!(
        identity.image().canonicalize().unwrap(),
        std::env::current_exe().unwrap().canonicalize().unwrap()
    );
    let wire = serde_json::to_value(&identity).unwrap();
    assert_eq!(wire["platform"], "macos");
    assert!(wire.get("created").is_none());
    Pinned::reopen(&identity, deadline())
        .unwrap()
        .verify(deadline())
        .unwrap();
    for (name, value) in [
        (
            "startMicroseconds",
            serde_json::json!((wire["startMicroseconds"].as_u64().unwrap() + 1) % 1000000),
        ),
        (
            "bootSession",
            serde_json::json!("00000000-0000-0000-0000-000000000001"),
        ),
        ("image", serde_json::json!("/synthetic/another-process")),
    ] {
        let mut changed = wire.clone();
        changed[name] = value;
        let changed: Identity = serde_json::from_value(changed).unwrap();
        assert_eq!(
            Pinned::reopen(&changed, deadline()).err().unwrap().code,
            "PROCESS_IDENTITY_CHANGED"
        );
    }
    child.0.stdin.take().unwrap().write_all(b"x").unwrap();
    let until = deadline();
    while child.0.try_wait().unwrap().is_none() {
        assert!(Instant::now() < until);
        std::thread::sleep(Duration::from_millis(5));
    }
    for _ in 0..2 {
        assert_eq!(
            pinned.verify(deadline()).unwrap_err().code,
            "PROCESS_EXITED"
        );
    }
}

#[test]
fn exec_invalidates_the_original_observation_even_while_pid_remains_alive() {
    run_child();
    let mut child = child(
        "exec_invalidates_the_original_observation_even_while_pid_remains_alive",
        "exec",
    );
    let pinned = Pinned::observe(child.0.id(), deadline()).unwrap();
    child.0.stdin.as_mut().unwrap().write_all(b"x").unwrap();
    let stdout = child.0.stdout.take().unwrap();
    let (send, receive) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut reader = std::io::BufReader::new(stdout);
        let mut line = String::new();
        loop {
            line.clear();
            if reader.read_line(&mut line).unwrap_or(0) == 0 {
                return;
            }
            if line.ends_with("exec-ready\n") {
                let _ = send.send(());
                return;
            }
        }
    });
    receive.recv_timeout(Duration::from_secs(5)).unwrap();
    let until = deadline();
    loop {
        match pinned.verify(until) {
            Ok(()) => {
                assert!(Instant::now() < until);
                std::thread::yield_now();
            }
            Err(error) => {
                assert_eq!(error.code, "PROCESS_IDENTITY_CHANGED");
                break;
            }
        }
    }
    assert!(child.0.try_wait().unwrap().is_none());
    assert!(!exited(pinned.identity(), deadline()).unwrap());
    for _ in 0..2 {
        assert_eq!(
            pinned.verify(deadline()).unwrap_err().code,
            "PROCESS_IDENTITY_CHANGED"
        );
    }
}

#[test]
fn invalid_foreign_and_expired_requests_do_not_probe_processes() {
    assert_eq!(
        Pinned::observe(0, deadline()).err().unwrap().code,
        "INVALID_ARGUMENTS"
    );
    assert_eq!(
        Pinned::observe(u32::MAX, Instant::now())
            .err()
            .unwrap()
            .code,
        "DEADLINE"
    );
    let foreign: Identity = serde_json::from_value(
        serde_json::json!({"processId":std::process::id(),"created":1,"image":"C:\\synthetic.exe"}),
    )
    .unwrap();
    assert_eq!(
        Pinned::reopen(&foreign, deadline()).err().unwrap().code,
        "PROCESS_PLATFORM_MISMATCH"
    );
}
