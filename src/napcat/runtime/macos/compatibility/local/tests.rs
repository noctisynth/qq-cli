use super::*;
use std::time::{Duration, Instant};
fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(10)
}
fn target(key: &Key) -> Target {
    Target {
        instance_id: "instance".into(),
        run_id: "run".into(),
        installation_id: "install".into(),
        installation_digest: key.archive().into(),
        input_hash: "e".repeat(64),
    }
}
#[test]
fn signed_exact_records_are_idempotent_and_never_downgrade_to_windows_or_a_new_key() {
    let temp = tempfile::tempdir().unwrap();
    let store = Store::new(temp.path().canonicalize().unwrap().join("state"));
    let refs = References::new(store.root().join("references"));
    let key = Key::current().unwrap();
    assert!(!supported(&store, &refs, &key).unwrap());
    assert!(!store.root().exists());
    let tx = store.transaction(deadline()).unwrap();
    assert!(record(&tx, &refs, key.clone(), target(&key), &|| Err(unverified())).is_err());
    assert!(!present(&store).unwrap());
    let mut bad = target(&key);
    bad.installation_digest = "f".repeat(64);
    assert!(record(&tx, &refs, key.clone(), bad, &|| Ok(())).is_err());
    record(&tx, &refs, key.clone(), target(&key), &|| Ok(())).unwrap();
    let files = std::fs::read_dir(store.root().join("references"))
        .unwrap()
        .count();
    record(&tx, &refs, key.clone(), target(&key), &|| Ok(())).unwrap();
    assert_eq!(
        std::fs::read_dir(store.root().join("references"))
            .unwrap()
            .count(),
        files
    );
    assert!(supported(&store, &refs, &key).unwrap());
    let other_version = Key::for_version("4.18.38").unwrap();
    assert_ne!(
        key.fingerprint().unwrap(),
        other_version.fingerprint().unwrap()
    );
    assert!(!supported(&store, &refs, &other_version).unwrap());
    let mut value = serde_json::to_value(&key).unwrap();
    value["kernelRelease"] = "changed".into();
    let changed: Key = serde_json::from_value(value).unwrap();
    assert!(!supported(&store, &refs, &changed).unwrap());
    let pointer: Pointer = read_json(
        &store
            .root()
            .join(DIRECTORY)
            .join(format!("{}.json", key.fingerprint().unwrap())),
        4096,
    )
    .unwrap();
    assert!(refs.get::<Record>("k1", &pointer.reference).is_err());
    drop(tx);
}
#[test]
fn unknown_entries_and_corruption_are_preserved_and_block_new_evidence() {
    let temp = tempfile::tempdir().unwrap();
    let store = Store::new(temp.path().canonicalize().unwrap().join("state"));
    let refs = References::new(store.root().join("references"));
    let key = Key::current().unwrap();
    let tx = store.transaction(deadline()).unwrap();
    private_dir(&store.root().join(DIRECTORY)).unwrap();
    let foreign = store.root().join(DIRECTORY).join("foreign.json");
    std::fs::write(&foreign, b"preserve unknown material").unwrap();
    assert!(record(&tx, &refs, key.clone(), target(&key), &|| Ok(())).is_err());
    assert_eq!(
        std::fs::read(&foreign).unwrap(),
        b"preserve unknown material"
    );
    assert!(!store.root().join("references").exists());
}
