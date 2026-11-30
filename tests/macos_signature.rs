#![cfg(all(target_os = "macos", target_arch = "aarch64"))]
use qq_cli::native::macos_signature::verify_original;
use std::path::Path;
use std::time::{Duration, Instant};

#[test]
fn invalid_paths_and_expired_deadlines_never_establish_publisher_identity() {
    assert!(
        verify_original(
            Path::new("relative.app"),
            Instant::now() + Duration::from_secs(5)
        )
        .is_err()
    );
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let app = root.join("Empty.app");
    std::fs::create_dir(&app).unwrap();
    assert!(verify_original(&app, Instant::now()).is_err());
    assert!(verify_original(&app, Instant::now() + Duration::from_secs(5)).is_err());
    let alias = root.join("Alias.app");
    std::os::unix::fs::symlink(&app, &alias).unwrap();
    assert!(verify_original(&alias, Instant::now() + Duration::from_secs(5)).is_err());
}

#[test]
fn valid_adhoc_signature_with_qq_identifier_is_not_an_official_source() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap().join("Synthetic.app");
    let contents = root.join("Contents");
    std::fs::create_dir_all(contents.join("MacOS")).unwrap();
    std::fs::create_dir(contents.join("Resources")).unwrap();
    std::fs::copy(
        std::env::current_exe().unwrap(),
        contents.join("MacOS/Synthetic"),
    )
    .unwrap();
    std::fs::write(
        contents.join("Info.plist"),
        r#"<?xml version="1.0"?><plist version="1.0"><dict><key>CFBundleIdentifier</key><string>com.tencent.qq</string><key>CFBundleExecutable</key><string>Synthetic</string><key>CFBundlePackageType</key><string>APPL</string><key>CFBundleVersion</key><string>1</string></dict></plist>"#,
    )
    .unwrap();
    for args in [
        vec!["--force", "--sign", "-", "--identifier", "com.tencent.qq"],
        vec!["--verify", "--strict"],
    ] {
        let output = std::process::Command::new("/usr/bin/codesign")
            .args(args)
            .arg(&root)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let result = verify_original(&root, Instant::now() + Duration::from_secs(15));
    assert_eq!(result.unwrap_err().code, "QQ_SIGNATURE_UNVERIFIED");
}
