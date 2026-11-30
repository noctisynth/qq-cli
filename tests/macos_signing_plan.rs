#![cfg(all(target_os = "macos", target_arch = "aarch64"))]
use qq_cli::napcat::install::macos::bundle::{self, SigningPlan};
use qq_cli::napcat::install::macos::signing::Policy;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(30)
}

fn plist(path: &Path, name: &str, id: &str, kind: &str) {
    std::fs::write(
        path,
        format!(
            r#"<?xml version="1.0"?><plist version="1.0"><dict><key>CFBundleIdentifier</key><string>{id}</string><key>CFBundleExecutable</key><string>{name}</string><key>CFBundlePackageType</key><string>{kind}</string><key>CFBundleVersion</key><string>1</string></dict></plist>"#
        ),
    )
    .unwrap();
}

fn app(root: &Path, name: &str, id: &str) {
    std::fs::create_dir_all(root.join("Contents/MacOS")).unwrap();
    std::fs::create_dir_all(root.join("Contents/Resources")).unwrap();
    std::fs::copy(
        std::env::current_exe().unwrap(),
        root.join("Contents/MacOS").join(name),
    )
    .unwrap();
    plist(&root.join("Contents/Info.plist"), name, id, "APPL");
}

fn fixture(base: &Path) -> PathBuf {
    let root = base.join("Synthetic.app");
    app(&root, "Main", "org.qq-cli.synthetic");
    app(
        &root.join("Contents/Frameworks/Worker.app"),
        "Worker",
        "org.qq-cli.worker",
    );
    let framework = root.join("Contents/Frameworks/Thing.framework");
    let version = framework.join("Versions/A");
    std::fs::create_dir_all(version.join("Resources")).unwrap();
    plist(
        &version.join("Resources/Info.plist"),
        "Thing",
        "org.qq-cli.thing",
        "FMWK",
    );
    let source = base.join("fixture.c");
    std::fs::write(&source, "int synthetic(void) { return 7; }\n").unwrap();
    assert!(
        std::process::Command::new("clang")
            .args(["-dynamiclib", "-arch", "arm64"])
            .arg(&source)
            .arg("-o")
            .arg(version.join("Thing"))
            .output()
            .unwrap()
            .status
            .success()
    );
    std::fs::copy(
        version.join("Thing"),
        root.join("Contents/Resources/plugin.node"),
    )
    .unwrap();
    std::os::unix::fs::symlink("A", framework.join("Versions/Current")).unwrap();
    std::os::unix::fs::symlink("Versions/Current/Thing", framework.join("Thing")).unwrap();
    std::os::unix::fs::symlink("Versions/Current/Resources", framework.join("Resources")).unwrap();
    root
}

#[test]
fn dynamic_signing_discovers_nested_bundles_inside_out_and_applies_entitlements() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    let root = fixture(&base);

    let plan = SigningPlan::discover(&root, deadline()).unwrap();
    let targets = plan.targets();
    assert_eq!(targets.len(), 4, "targets: {targets:?}");
    // Standalone Mach-O comes before bundles, root .app is always last.
    assert_eq!(
        targets[0].relative_path(),
        Path::new("Contents/Resources/plugin.node")
    );
    assert_eq!(targets[0].policy(), Policy::Native);
    assert!(!targets[0].is_bundle());
    assert_eq!(targets.last().unwrap().relative_path(), Path::new(""));
    assert_eq!(targets.last().unwrap().policy(), Policy::Main);
    assert!(targets.iter().any(|t| {
        t.relative_path() == Path::new("Contents/Frameworks/Worker.app")
            && t.policy() == Policy::Electron
            && t.is_bundle()
    }));
    assert!(targets.iter().any(|t| {
        t.relative_path() == Path::new("Contents/Frameworks/Thing.framework")
            && t.policy() == Policy::Native
            && t.is_bundle()
    }));

    // Execute dynamic inside-out codesign and verify entitlements on each target.
    bundle::sign_bundle(&root, deadline()).unwrap();
    Policy::Main.verify(&root, deadline()).unwrap();
    Policy::Electron
        .verify(&root.join("Contents/Frameworks/Worker.app"), deadline())
        .unwrap();
    Policy::Native
        .verify(
            &root.join("Contents/Frameworks/Thing.framework"),
            deadline(),
        )
        .unwrap();
    Policy::Native
        .verify(&root.join("Contents/Resources/plugin.node"), deadline())
        .unwrap();
    // Main bundle does not match Native (has extra entitlements).
    assert!(Policy::Native.verify(&root, deadline()).is_err());
}
