use super::*;
use std::time::Duration;

const BYTES: &[u8] = b"synthetic disk image";

fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(10)
}

fn setup() -> (tempfile::TempDir, Store, String) {
    let temp = tempfile::tempdir().unwrap();
    let store = Store::new(temp.path().join("state"));
    let digest = format!("{:x}", Sha256::digest(BYTES));
    (temp, store, digest)
}

#[test]
fn cache_is_verified_without_reopening_source_and_corruption_is_preserved() {
    let (_temp, store, digest) = setup();
    let image = acquire_with(&store, BYTES.len() as u64, &digest, deadline(), || {
        Ok(Box::new(std::io::Cursor::new(BYTES)))
    })
    .unwrap();
    acquire_with(&store, BYTES.len() as u64, &digest, deadline(), || {
        panic!("cache reopened source")
    })
    .unwrap();
    std::fs::write(image.path(), b"changed").unwrap();
    assert!(
        acquire_with(&store, BYTES.len() as u64, &digest, deadline(), || panic!(
            "corrupt cache replaced"
        ))
        .is_err()
    );
    assert_eq!(std::fs::read(image.path()).unwrap(), b"changed");
}

#[test]
fn short_long_wrong_and_failed_streams_never_publish() {
    for bytes in [
        b"short".as_slice(),
        b"synthetic disk image plus".as_slice(),
        b"wrong but same bytes".as_slice(),
    ] {
        let (_temp, store, digest) = setup();
        assert!(
            acquire_with(&store, BYTES.len() as u64, &digest, deadline(), || Ok(
                Box::new(std::io::Cursor::new(bytes.to_owned()))
            ))
            .is_err()
        );
        assert_eq!(
            std::fs::read_dir(store.root().join("qq-images"))
                .unwrap()
                .count(),
            0
        );
    }
    let (_temp, store, digest) = setup();
    assert!(
        acquire_with(&store, BYTES.len() as u64, &digest, deadline(), || Err(
            invalid()
        ))
        .is_err()
    );
    assert_eq!(
        std::fs::read_dir(store.root().join("qq-images"))
            .unwrap()
            .count(),
        0
    );
}

#[test]
fn target_appearing_during_transfer_is_never_overwritten() {
    let (_temp, store, digest) = setup();
    let target = store.root().join("qq-images").join(format!("{digest}.dmg"));
    assert!(
        acquire_with(&store, BYTES.len() as u64, &digest, deadline(), || {
            std::fs::write(&target, b"preserve destination").unwrap();
            Ok(Box::new(std::io::Cursor::new(BYTES)))
        })
        .is_err()
    );
    assert_eq!(std::fs::read(target).unwrap(), b"preserve destination");
}
