//! Platform artifact lookup; accepts pinned recommended versions and explicit semver versions.
use crate::{
    core::error::Result,
    napcat::install::catalog::{self, Release},
};

pub const DEFAULT_VERSION: &str = "4.18.42";

pub fn lookup(version: &str) -> Result<Release> {
    catalog::lookup(version)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reviewed_versions_pin_all_native_arm64_members_and_explicit_semver_is_accepted() {
        for version in ["4.18.38", "v4.18.41", "v4.18.42"] {
            let release = lookup(version).unwrap();
            for name in [
                "package.json",
                "native/napi2native/napi2native.darwin.arm64.node",
                "native/packet/MoeHoo.darwin.arm64.node",
                "native/ffmpeg/ffmpegAddon.darwin.arm64.node",
            ] {
                assert!(release.archive.required.iter().any(|entry| entry.0 == name));
            }
        }
        let custom = lookup("4.19.0").unwrap();
        assert_eq!(custom.version, "v4.19.0");
        assert!(custom.archive.sha256.is_none());
        assert_eq!(lookup("latest").err().unwrap().code, "VERSION_UNSUPPORTED");
    }
}
