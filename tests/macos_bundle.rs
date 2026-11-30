#![cfg(all(target_os = "macos", target_arch = "aarch64"))]
use qq_cli::napcat::install::macos::bundle::{self, Artifact};
use sha2::{Digest, Sha256};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(10)
}

fn fixture(base: &Path) -> PathBuf {
    let root = base.join("Source.app");
    let framework = root.join("Contents/Frameworks/Thing.framework");
    std::fs::create_dir_all(root.join("Contents/MacOS")).unwrap();
    std::fs::create_dir_all(root.join("Contents/Resources/app")).unwrap();
    std::fs::create_dir_all(framework.join("Versions/A/Resources")).unwrap();
    std::fs::write(root.join("Contents/MacOS/QQ"), b"synthetic qq binary").unwrap();
    std::fs::set_permissions(
        root.join("Contents/MacOS/QQ"),
        std::fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    std::fs::write(
        root.join("Contents/Resources/app/package.json"),
        br#"{"main":"./original.js"}"#,
    )
    .unwrap();
    std::fs::write(framework.join("Versions/A/Thing"), b"synthetic executable").unwrap();
    std::fs::set_permissions(
        framework.join("Versions/A/Thing"),
        std::fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    symlink("A", framework.join("Versions/Current")).unwrap();
    symlink("Versions/Current/Thing", framework.join("Thing")).unwrap();
    symlink("Versions/Current/Resources", framework.join("Resources")).unwrap();
    root
}

#[test]
fn copy_app_clones_preserves_symlinks_and_makes_copy_writable() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    let source = fixture(&base);
    // Simulate a read-only file from a DMG mount.
    std::fs::set_permissions(
        source.join("Contents/Resources/app/package.json"),
        std::fs::Permissions::from_mode(0o444),
    )
    .unwrap();

    let copy = base.join("Copy.app");
    bundle::copy_app(&source, &copy, deadline()).unwrap();
    assert_eq!(
        std::fs::read_link(copy.join("Contents/Frameworks/Thing.framework/Versions/Current"))
            .unwrap(),
        Path::new("A")
    );
    let mode = std::fs::metadata(copy.join("Contents/Resources/app/package.json"))
        .unwrap()
        .permissions()
        .mode();
    assert_ne!(mode & 0o200, 0, "copied files must be user-writable");

    // Existing destination must not be overwritten.
    assert!(bundle::copy_app(&source, &copy, deadline()).is_err());

    // Restore write permission so TempDir cleans up cleanly.
    std::fs::set_permissions(
        source.join("Contents/Resources/app/package.json"),
        std::fs::Permissions::from_mode(0o644),
    )
    .unwrap();
}

#[test]
fn write_package_json_and_artifact_verification_detect_changes() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    let source = fixture(&base);
    let copy = base.join("Copy.app");
    bundle::copy_app(&source, &copy, deadline()).unwrap();

    let original_bytes = br#"{"main":"./original.js"}"#;
    let original_digest = format!("{:x}", Sha256::digest(original_bytes));
    let patched = br#"{"main":"../../../../adapter/main.cjs"}"#;

    assert!(bundle::write_package_json(&copy, &"0".repeat(64), patched, deadline()).is_err());
    bundle::write_package_json(&copy, &original_digest, patched, deadline()).unwrap();
    assert_eq!(
        std::fs::read(copy.join("Contents/Resources/app/package.json")).unwrap(),
        patched
    );
    // Original source remains untouched.
    assert_eq!(
        std::fs::read(source.join("Contents/Resources/app/package.json")).unwrap(),
        original_bytes
    );

    let artifact = Artifact::capture(&copy, deadline()).unwrap();
    artifact.verify(&copy, deadline()).unwrap();
    std::fs::write(
        copy.join("Contents/Resources/app/package.json"),
        b"tampered",
    )
    .unwrap();
    assert!(artifact.verify(&copy, deadline()).is_err());
}
