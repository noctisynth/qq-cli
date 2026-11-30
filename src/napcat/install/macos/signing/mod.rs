//! Entitlement templates and ad-hoc code signature verification.
use crate::core::error::Result;
use crate::native::macos_signing_info::{invalid, verify};
use core_foundation::url::CFURL;
use security_framework::os::macos::code_signing::{Flags, SecRequirement, SecStaticCode};
use std::path::Path;
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    /// Main QQ.app bundle loading the native adapter hook.
    Main,
    /// Nested Electron helper / plugin `.app` bundles.
    Electron,
    /// Frameworks, extensions, and standalone native Mach-O binaries.
    Native,
}

impl Policy {
    /// Dynamically derive signing policy from relative bundle path inside `QQ.app`.
    pub fn for_bundle(relative_path: &Path) -> Self {
        if relative_path.as_os_str().is_empty() {
            Self::Main
        } else if relative_path.extension().is_some_and(|ext| ext == "app") {
            Self::Electron
        } else {
            Self::Native
        }
    }

    pub fn keys(self) -> &'static [&'static str] {
        match self {
            Self::Main => &[
                "com.apple.security.cs.allow-jit",
                "com.apple.security.cs.disable-library-validation",
                "com.apple.security.cs.allow-unsigned-executable-memory",
            ],
            Self::Electron => &[
                "com.apple.security.cs.allow-jit",
                "com.apple.security.cs.disable-library-validation",
            ],
            Self::Native => &[],
        }
    }

    /// Complete entitlement plist XML replacing any original App Sandbox entitlements.
    pub fn entitlements(self) -> String {
        let mut xml = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\"><plist version=\"1.0\"><dict>",
        );
        for key in self.keys() {
            xml.push_str(&format!("<key>{key}</key><true/>"));
        }
        xml.push_str("</dict></plist>\n");
        xml
    }

    /// Verify a signed bundle or Mach-O binary against this policy's entitlements.
    pub fn verify(self, path: &Path, deadline: Instant) -> Result<()> {
        crate::core::deadline::check(deadline)?;
        let canonical = path.canonicalize().map_err(|_| invalid())?;
        let meta = std::fs::symlink_metadata(&canonical).map_err(|_| invalid())?;
        if !meta.is_dir() && !meta.is_file() {
            return Err(invalid());
        }
        let url = CFURL::from_path(&canonical, meta.is_dir()).ok_or_else(invalid)?;
        let code = SecStaticCode::from_path(&url, Flags::NONE).map_err(|_| invalid())?;
        let requirement: SecRequirement = "true".parse().map_err(|_| invalid())?;
        code.check_validity(
            Flags::STRICT_VALIDATE | Flags::NO_NETWORK_ACCESS,
            &requirement,
        )
        .map_err(|_| invalid())?;
        verify(&code, self.keys())?;
        crate::core::deadline::check(deadline)
    }
}
