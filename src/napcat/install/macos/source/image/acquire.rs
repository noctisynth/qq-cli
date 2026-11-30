//! Official QQ DMG download and local cache publication.
use super::*;
use crate::storage::state::{Lock, Store, private_dir};
use std::{
    fs::OpenOptions,
    io::{Read, Write},
    os::unix::fs::OpenOptionsExt,
};
mod http;

pub fn cached(store: &Store, deadline: Instant) -> Result<Image> {
    let target = store
        .root()
        .join("qq-images")
        .join(format!("{}.dmg", super::super::DMG_SHA256));
    Image::inspect(&target, deadline)
}

pub fn acquire(store: &Store, from: Option<&Path>, deadline: Instant) -> Result<Image> {
    acquire_with(
        store,
        super::super::DMG_BYTES,
        super::super::DMG_SHA256,
        deadline,
        || {
            if let Some(path) = from {
                let image = Image::inspect(path, deadline)?;
                let file = File::open(image.path()).map_err(|_| invalid())?;
                Ok(Box::new(file) as Box<dyn Read>)
            } else {
                Ok(Box::new(http::download(deadline)?) as Box<dyn Read>)
            }
        },
    )
}

fn acquire_with(
    store: &Store,
    bytes: u64,
    digest: &str,
    deadline: Instant,
    source: impl FnOnce() -> Result<Box<dyn Read>>,
) -> Result<Image> {
    crate::core::deadline::check(deadline)?;
    private_dir(store.root())?;
    let _lock = Lock::acquire(store.root(), "qq-image.lock", deadline, "QQ_IMAGE_BUSY")?;
    let root = store.root().join("qq-images");
    private_dir(&root)?;
    let target = root.join(format!("{digest}.dmg"));
    if target.try_exists().map_err(|_| invalid())? {
        return Image::inspect_expected(&target, bytes, digest, deadline);
    }
    let stage = root.join(format!("{digest}.partial"));
    if stage.try_exists().map_err(|_| invalid())? {
        if let Ok(staged) = Image::inspect_expected(&stage, bytes, digest, deadline) {
            std::fs::rename(&stage, &target).map_err(|_| invalid())?;
            let _ = staged;
            return Image::inspect_expected(&target, bytes, digest, deadline);
        }
        let _ = std::fs::remove_file(&stage);
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&stage)
        .map_err(|_| invalid())?;
    let work = (|| {
        let mut input = source()?;
        let mut offset = 0u64;
        let mut hash = Sha256::new();
        let mut buffer = [0u8; 65536];
        loop {
            crate::core::deadline::check(deadline)?;
            let limit = ((bytes - offset).saturating_add(1)).min(buffer.len() as u64) as usize;
            let count = input.read(&mut buffer[..limit]).map_err(|_| invalid())?;
            if count == 0 {
                break;
            }
            if count as u64 > bytes - offset {
                return Err(invalid());
            }
            file.write_all(&buffer[..count]).map_err(|_| invalid())?;
            hash.update(&buffer[..count]);
            offset += count as u64;
        }
        if offset != bytes || format!("{:x}", hash.finalize()) != digest {
            return Err(invalid());
        }
        file.sync_all().map_err(|_| invalid())?;
        drop(file);
        if target.try_exists().map_err(|_| invalid())? {
            return Err(invalid());
        }
        std::fs::rename(&stage, &target).map_err(|_| invalid())?;
        Image::inspect_expected(&target, bytes, digest, deadline)
    })();
    if work.is_err() {
        let _ = std::fs::remove_file(&stage);
    }
    work
}

#[cfg(test)]
mod tests;
