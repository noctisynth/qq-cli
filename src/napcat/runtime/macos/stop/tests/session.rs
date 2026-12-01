//! Process-group stop, repeated idempotency, unregister, successor claim, and restart guard.
use super::*;
use crate::{
    core::error::{AppError, Result},
    napcat::{
        install::macos::bundle::{self, Artifact},
        runtime::{
            macos::{
                compatibility::Key,
                deploy::{self, Status},
                run,
            },
            start_intent::{self, Begin, Outcome},
        },
    },
    native::process::{self, Pinned},
    storage::{
        references::References,
        state::{Installation, Instance, Store, private_dir},
    },
};
use std::{
    os::unix::process::CommandExt,
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(15)
}

struct Program {
    _temp: tempfile::TempDir,
    root: PathBuf,
}

impl Program {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path().canonicalize().unwrap();
        let root = base.join("Source.app");
        std::fs::create_dir_all(root.join("Contents/MacOS")).unwrap();
        std::fs::create_dir_all(root.join("Contents/Resources/app")).unwrap();
        std::fs::write(
            root.join("Contents/Info.plist"),
            r#"<?xml version="1.0"?><plist version="1.0"><dict><key>CFBundleIdentifier</key><string>org.qq-cli.stop-fixture</string><key>CFBundleExecutable</key><string>QQ</string><key>CFBundlePackageType</key><string>APPL</string><key>CFBundleVersion</key><string>1</string></dict></plist>"#,
        )
        .unwrap();
        std::fs::write(root.join("Contents/Resources/app/package.json"), b"{}\n").unwrap();
        let source = base.join("fixture.c");
        std::fs::write(
            &source,
            r#"#include <stdio.h>
#include <string.h>
#include <unistd.h>
#include <stdlib.h>
int main(int argc, char **argv) {
    if (argc > 1 && strcmp(argv[1], "tree") == 0) {
        pid_t child = fork();
        if (child == 0) {
            for (int i = 0; i < 60; i++) sleep(1);
            return 0;
        }
        printf("child=%d\n", (int)child);
        fflush(stdout);
    } else {
        printf("ready\n");
        fflush(stdout);
    }
    for (int i = 0; i < 60; i++) sleep(1);
    return 0;
}
"#,
        )
        .unwrap();
        let output = Command::new("/usr/bin/clang")
            .arg(&source)
            .args(["-o"])
            .arg(root.join("Contents/MacOS/QQ"))
            .output()
            .unwrap();
        assert!(output.status.success(), "clang failed");
        Self { _temp: temp, root }
    }
}

struct Owned {
    child: Child,
    descendant: Option<Pinned>,
}

impl Drop for Owned {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
    }
}

struct Fixture {
    _temp: tempfile::TempDir,
    store: Store,
    refs: References,
    target: deploy::Target,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let store = Store::new(temp.path().canonicalize().unwrap().join("state"));
        let refs = References::new(store.root().join("references"));
        let installation = Installation {
            id: "install".into(),
            version: "synthetic".into(),
            digest: "a".repeat(64),
            directory: store.root().join("framework"),
        };
        let instance = Instance {
            id: "instance".into(),
            run_id: "run".into(),
            installation_id: installation.id.clone(),
            endpoint: "http://127.0.0.1:24001/".into(),
            ws_endpoint: None,
            credential_key: "synthetic".into(),
            account: None,
            state: "prepared".into(),
            process_id: None,
            process_started: None,
        };
        let target = deploy::Target {
            instance_id: instance.id.clone(),
            run_id: instance.run_id.clone(),
            installation_id: installation.id.clone(),
            installation_digest: installation.digest.clone(),
            input_hash: "b".repeat(64),
        };
        let mut tx = store.transaction(deadline()).unwrap();
        tx.registry.instances.push(instance);
        tx.registry.installations.push(installation);
        tx.commit().unwrap();
        Self {
            _temp: temp,
            store,
            refs,
            target,
        }
    }

    fn instance(&self) -> Instance {
        self.store.read().unwrap().instances[0].clone()
    }

    fn root(&self) -> PathBuf {
        let id = crate::napcat::runtime::runtime_store::identity("instance", "run").unwrap();
        self.store.root().join("runtimes").join(id).join("QQ.app")
    }

    fn launch(&self, program: &Program, tree: bool) -> Owned {
        assert_eq!(
            deploy::deploy(
                &self.store,
                &self.refs,
                "deployment",
                &self.target,
                deadline(),
                |root, guard| {
                    guard()?;
                    private_dir(root.parent().unwrap())?;
                    bundle::copy_app(&program.root, root, deadline())?;
                    bundle::sign_bundle(root, deadline())?;
                    guard()?;
                    Artifact::capture(root, deadline())
                }
            )
            .unwrap(),
            Status::Complete
        );
        let app = self.root();
        let scope = run::Scope::declare(app.clone(), "stop-fixture");
        let mut target = self.target.clone();
        target.input_hash = "c".repeat(64);
        let Begin::Fresh(intent) =
            start_intent::begin(&self.store, &self.refs, "launch", &target, deadline()).unwrap()
        else {
            panic!("fresh launch")
        };
        let mut owned = None;
        let record = intent
            .dispatch(|tx| {
                use std::io::BufRead;
                let mut child = Command::new(app.join("Contents/MacOS/QQ"))
                    .arg(if tree { "tree" } else { "leaf" })
                    .stdin(Stdio::null())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null())
                    .process_group(0)
                    .spawn()
                    .map_err(|_| AppError::storage())?;
                let stdout = child.stdout.take().unwrap();
                let mut line = String::new();
                std::io::BufReader::new(stdout)
                    .read_line(&mut line)
                    .unwrap();
                let descendant = line
                    .trim()
                    .strip_prefix("child=")
                    .map(|pid| Pinned::observe(pid.parse().unwrap(), deadline()).unwrap());
                let original = Pinned::observe(child.id(), deadline())?;
                run::publish(
                    tx,
                    &self.refs,
                    "launch",
                    &original,
                    run::Binding {
                        target: &target,
                        compatibility: &Key::current()?,
                        scope: &scope,
                        control_endpoint: "http://127.0.0.1:24003/",
                    },
                    deadline(),
                )?;
                owned = Some(Owned { child, descendant });
                Ok(())
            })
            .unwrap();
        assert_eq!(record.outcome, Outcome::Dispatched);
        owned.unwrap()
    }

    fn stop(&self) -> Result<Stopped> {
        execute(&self.store, &self.refs, &self.instance(), deadline())
    }
}

#[test]
fn signed_launch_stop_and_repeated_stop_share_one_completion_proof() {
    let fixture = Fixture::new();
    let program = Program::new();
    let mut owned = fixture.launch(&program, true);
    let result = fixture.stop().unwrap();
    assert!(!result.reused);
    assert_eq!(fixture.instance().state, "stopped");
    owned.child.wait().unwrap();
    let descendant = owned.descendant.as_ref().unwrap().identity();
    let until = deadline();
    while !process::exited(descendant, until).unwrap() {
        assert!(Instant::now() < until);
        std::thread::sleep(Duration::from_millis(10));
    }
    let repeated = fixture.stop().unwrap();
    assert!(repeated.reused);
}

#[test]
fn stopped_synthetic_runtime_can_be_unregistered_without_deleting_its_material() {
    let fixture = Fixture::new();
    let program = Program::new();
    let mut owned = fixture.launch(&program, true);
    fixture.stop().unwrap();
    owned.child.wait().unwrap();
    let artifact = Artifact::capture(&fixture.root(), deadline()).unwrap();
    let original_installations = fixture.store.read().unwrap().installations;
    let result = crate::napcat::runtime::remove::execute(
        &fixture.store,
        &fixture.refs,
        "instance",
        deadline(),
    )
    .unwrap();
    assert!(!result.reused);
    assert!(fixture.store.read().unwrap().instances.is_empty());
    assert_eq!(
        fixture.store.read().unwrap().installations,
        original_installations
    );
    artifact.verify(&fixture.root(), deadline()).unwrap();
    assert!(fixture.store.root().join("macos-runs").exists());
    assert!(fixture.store.root().join("macos-stops").exists());
    assert!(
        crate::napcat::runtime::remove::execute(
            &fixture.store,
            &fixture.refs,
            "instance",
            deadline()
        )
        .unwrap()
        .reused
    );
    artifact.verify(&fixture.root(), deadline()).unwrap();
}

#[test]
fn synthetic_owned_run_stop_and_successor_claim_clear_previous_identity() {
    let fixture = Fixture::new();
    let program = Program::new();
    let mut owned = fixture.launch(&program, true);
    let mut tx = fixture.store.transaction(deadline()).unwrap();
    tx.registry.instances[0].state = "ready".into();
    tx.registry.instances[0].account = Some("10001".into());
    tx.registry.instances[0].process_id = Some(owned.child.id());
    tx.registry.instances[0].process_started = Some("synthetic-observation".into());
    tx.commit().unwrap();
    fixture.stop().unwrap();
    owned.child.wait().unwrap();
    let source = fixture.instance();
    let original = Artifact::capture(&fixture.root(), deadline()).unwrap();
    let lifecycle = crate::napcat::runtime::lifecycle_lock(&fixture.store, deadline()).unwrap();
    let mut tx = fixture.store.transaction(deadline()).unwrap();
    let installed = tx.registry.installations[0].clone();
    let next = crate::napcat::runtime::generation::reserve_macos(
        &mut tx,
        &fixture.refs,
        &source,
        &installed,
        &lifecycle,
        deadline(),
    )
    .unwrap();
    let current = tx.registry.instances[0].clone();
    assert_eq!(current.id, source.id);
    assert_ne!(current.run_id, source.run_id);
    assert!(
        current.account.is_none()
            && current.process_id.is_none()
            && current.process_started.is_none()
    );
    assert_ne!(current.credential_key, source.credential_key);
    assert_eq!(current.state, "preparing");
    drop(next);
    drop(tx);
    drop(lifecycle);
    original.verify(&fixture.root(), deadline()).unwrap();
}

#[test]
fn production_restart_rejects_unavailable_target_before_affecting_synthetic_run() {
    struct NoVault;
    impl crate::storage::credentials::Credentials for NoVault {
        fn get(&self, _: &str) -> Result<String> {
            panic!("no vault access")
        }
        fn set(&self, _: &str, _: &str) -> Result<()> {
            panic!("no vault write")
        }
        fn delete(&self, _: &str) -> Result<()> {
            panic!("no vault deletion")
        }
    }
    let fixture = Fixture::new();
    let program = Program::new();
    let mut owned = fixture.launch(&program, false);
    let selected = fixture.instance();
    let context = crate::napcat::runtime::macos::start::Context {
        store: &fixture.store,
        references: &fixture.refs,
        credentials: &NoVault,
    };
    assert_eq!(
        crate::napcat::runtime::macos::restart::execute(&context, &selected, deadline())
            .err()
            .unwrap()
            .code,
        "VERSION_UNSUPPORTED"
    );
    assert_eq!(fixture.instance(), selected);
    assert!(owned.child.try_wait().unwrap().is_none());
    assert!(!fixture.store.root().join("macos-stops").exists());
    assert!(!fixture.store.root().join("run-transitions").exists());
}
