use super::*;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

#[derive(Serialize)]
struct Inputs<'a> {
    instance: &'a Instance,
    installation: &'a Installation,
    source: &'a crate::napcat::qq::Application,
    source_executable: &'a Path,
    framework_provenance: (&'a str, &'a str, &'a str),
    layout: (&'a Path, &'a str),
    adapter: (&'a str, &'a Path),
    package: (&'a str, &'a str, &'a Path),
    working_directory: &'a Path,
    executable: PathBuf,
    arguments: Vec<String>,
    environment: BTreeMap<String, String>,
}

pub(super) fn digest(
    source: &Source,
    instance: &Instance,
    installation: &Installation,
    prepared: &Prepared,
    adapter: &AdapterPlan,
    package: &PackageEdit,
    layout: &super::super::layout::Layout,
) -> Result<String> {
    let release = super::super::release::lookup(&installation.version)?;
    let text = |value: &std::ffi::OsStr| value.to_str().map(str::to_owned).ok_or_else(invalid);
    let inputs = Inputs {
        instance,
        installation,
        source: source.application(),
        source_executable: &source.application().executable,
        framework_provenance: (&release.version, &release.commit, &release.url),
        layout: (layout.directory(), layout.fingerprint()),
        adapter: (adapter.digest(), adapter.entry()),
        package: (
            package.source_digest(),
            package.result_digest(),
            package.destination(),
        ),
        working_directory: prepared.current_directory(),
        executable: prepared.executable(),
        arguments: prepared
            .arguments()
            .iter()
            .map(|v| text(v))
            .collect::<Result<_>>()?,
        environment: prepared
            .environment()
            .iter()
            .map(|(k, v)| Ok((text(k)?, text(v)?)))
            .collect::<Result<_>>()?,
    };
    hash(&inputs)
}

fn hash(inputs: &Inputs<'_>) -> Result<String> {
    let bytes = serde_json::to_vec(inputs).map_err(|_| invalid())?;
    let mut hash = Sha256::new();
    hash.update(b"qq-cli-macos-deployment-input-v3\0");
    hash.update(bytes);
    Ok(format!("{:x}", hash.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_binds_scope_provenance_assets_and_literal_launch_inputs() {
        let instance = Instance {
            id: "instance".into(),
            installation_id: "install".into(),
            endpoint: "http://127.0.0.1:12345".into(),
            ws_endpoint: None,
            credential_key: "synthetic".into(),
            account: None,
            run_id: "run".into(),
            state: "prepared".into(),
            process_id: None,
            process_started: None,
        };
        let installation = Installation {
            id: "install".into(),
            version: "fixture".into(),
            digest: "a".repeat(64),
            directory: PathBuf::from("framework"),
        };
        let source = crate::napcat::qq::Application {
            id: "qq-id".into(),
            version: "7.0.2-53644".into(),
            build: "53644".into(),
            architecture: "aarch64".into(),
            fingerprint: "b".repeat(64),
            executable_sha256: "c".repeat(64),
            major_sha256: "d".repeat(64),
            entry_sha256: "e".repeat(64),
            metadata_sha256: "f".repeat(64),
            executable: PathBuf::from("/Applications/QQ.app/Contents/MacOS/QQ"),
        };
        let make = |version: &str, adapter_hash: &str| {
            let mut app = source.clone();
            app.version = version.into();
            hash(&Inputs {
                instance: &instance,
                installation: &installation,
                source: &app,
                source_executable: &app.executable,
                framework_provenance: ("v4.18.41", "commit", "https://example.invalid/release.zip"),
                layout: (Path::new("/tmp/runtime"), "0".repeat(64).as_str()),
                adapter: (adapter_hash, Path::new("/tmp/runtime/adapter/main.cjs")),
                package: (
                    &"1".repeat(64),
                    &"2".repeat(64),
                    Path::new("/tmp/runtime/QQ.app/Contents/Resources/app/package.json"),
                ),
                working_directory: Path::new("/tmp/runtime"),
                executable: PathBuf::from("/tmp/runtime/QQ.app/Contents/MacOS/QQ"),
                arguments: vec!["--user-data-dir=/tmp/runtime/profile-home".into()],
                environment: BTreeMap::from([("HOME".into(), "/tmp/runtime/profile-home".into())]),
            })
            .unwrap()
        };
        assert_eq!(make("7.0.2-53644", "abc"), make("7.0.2-53644", "abc"));
        assert_ne!(make("7.0.2-53644", "abc"), make("7.0.3-53645", "abc"));
        assert_ne!(make("7.0.2-53644", "abc"), make("7.0.2-53644", "def"));
    }
}
