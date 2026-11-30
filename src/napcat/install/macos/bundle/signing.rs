//! Dynamic inside-out Mach-O and nested-bundle ad-hoc re-signing via `/usr/bin/codesign`.
use crate::core::error::{AppError, Result};
use crate::napcat::install::macos::signing::Policy;
use std::collections::BTreeSet;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

const BUNDLE_EXTENSIONS: [&str; 5] = ["app", "framework", "xpc", "appex", "bundle"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SigningTarget {
    path: PathBuf,
    policy: Policy,
    is_bundle: bool,
}

impl SigningTarget {
    pub fn relative_path(&self) -> &Path {
        &self.path
    }

    pub fn policy(&self) -> Policy {
        self.policy
    }

    pub fn is_bundle(&self) -> bool {
        self.is_bundle
    }
}

#[derive(Clone, Debug)]
pub struct SigningPlan {
    root: PathBuf,
    targets: Vec<SigningTarget>,
}

impl SigningPlan {
    /// Dynamically walk an `.app` copy and plan all Mach-O binaries and nested bundles
    /// in strict inside-out order (standalone Mach-Os deepest-first, nested bundles
    /// deepest-first, and root `.app` last).
    pub fn discover(root: &Path, deadline: Instant) -> Result<Self> {
        crate::core::deadline::check(deadline)?;
        let canonical = root.canonicalize().map_err(|_| signing_failed())?;
        if !canonical.is_dir() || canonical.extension().is_none_or(|ext| ext != "app") {
            return Err(signing_failed());
        }
        let mut bundles = Vec::<PathBuf>::new();
        let mut machos = Vec::<PathBuf>::new();
        walk(
            &canonical,
            Path::new(""),
            &mut bundles,
            &mut machos,
            deadline,
        )?;

        // Collect main executables of discovered bundles so they are signed by their
        // enclosing bundle with the bundle's entitlements rather than separately first.
        let mut bundle_mains = BTreeSet::<PathBuf>::new();
        for bundle in &bundles {
            if let Some(main_rel) = bundle_main_executable(&canonical, bundle) {
                bundle_mains.insert(main_rel);
            }
        }

        // 1. Standalone Mach-O binaries (deepest first).
        machos.retain(|rel| !bundle_mains.contains(rel));
        machos.sort_by(|a, b| depth(b).cmp(&depth(a)).then_with(|| a.cmp(b)));

        // 2. Nested bundles (deepest first, root "" always last).
        bundles.sort_by(|a, b| depth(b).cmp(&depth(a)).then_with(|| a.cmp(b)));

        let mut targets = Vec::with_capacity(machos.len() + bundles.len());
        for rel in machos {
            targets.push(SigningTarget {
                path: rel,
                policy: Policy::Native,
                is_bundle: false,
            });
        }
        for rel in bundles {
            let policy = Policy::for_bundle(&rel);
            targets.push(SigningTarget {
                path: rel,
                policy,
                is_bundle: true,
            });
        }

        Ok(Self {
            root: canonical,
            targets,
        })
    }

    pub fn targets(&self) -> &[SigningTarget] {
        &self.targets
    }

    /// Execute ad-hoc re-signing directly with `/usr/bin/codesign` in inside-out order.
    pub fn execute(&self, deadline: Instant) -> Result<()> {
        crate::core::deadline::check(deadline)?;
        let temp = tempfile::Builder::new()
            .prefix("qq-cli-entitlements-")
            .tempdir()
            .map_err(|_| AppError::storage())?;
        let main_plist = temp.path().join("main.plist");
        let electron_plist = temp.path().join("electron.plist");
        std::fs::write(&main_plist, Policy::Main.entitlements())
            .map_err(|_| AppError::storage())?;
        std::fs::write(&electron_plist, Policy::Electron.entitlements())
            .map_err(|_| AppError::storage())?;

        for target in &self.targets {
            crate::core::deadline::check(deadline)?;
            let full_path = if target.path.as_os_str().is_empty() {
                self.root.clone()
            } else {
                self.root.join(&target.path)
            };
            let entitlements = match target.policy {
                Policy::Main => Some(main_plist.as_path()),
                Policy::Electron => Some(electron_plist.as_path()),
                Policy::Native => None,
            };
            run_codesign(&full_path, entitlements)?;
        }

        crate::core::deadline::check(deadline)?;
        verify_root(&self.root)
    }
}

/// Discover and sign an `.app` copy inside-out in one call.
pub fn sign_bundle(root: &Path, deadline: Instant) -> Result<SigningPlan> {
    let plan = SigningPlan::discover(root, deadline)?;
    plan.execute(deadline)?;
    Ok(plan)
}

fn run_codesign(target: &Path, entitlements: Option<&Path>) -> Result<()> {
    let mut cmd = Command::new("/usr/bin/codesign");
    cmd.args([
        "--force",
        "--sign",
        "-",
        "--timestamp=none",
        "--options",
        "runtime",
    ]);
    if let Some(plist) = entitlements {
        cmd.arg("--entitlements").arg(plist);
    }
    let output = cmd
        .arg(target)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|_| signing_failed())?;
    if !output.status.success() {
        return Err(signing_failed());
    }
    Ok(())
}

fn verify_root(root: &Path) -> Result<()> {
    let output = Command::new("/usr/bin/codesign")
        .args(["--verify", "--strict"])
        .arg(root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|_| signing_failed())?;
    if !output.status.success() {
        return Err(signing_failed());
    }
    Ok(())
}

fn walk(
    root: &Path,
    relative: &Path,
    bundles: &mut Vec<PathBuf>,
    machos: &mut Vec<PathBuf>,
    deadline: Instant,
) -> Result<()> {
    crate::core::deadline::check(deadline)?;
    let full = if relative.as_os_str().is_empty() {
        root.to_owned()
    } else {
        root.join(relative)
    };
    let meta = std::fs::symlink_metadata(&full).map_err(|_| signing_failed())?;
    if meta.file_type().is_symlink() {
        return Ok(());
    }
    if meta.is_dir() {
        let is_bundle = relative.as_os_str().is_empty()
            || relative
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| BUNDLE_EXTENSIONS.contains(&e));
        if is_bundle {
            bundles.push(relative.to_owned());
        }
        let mut entries: Vec<PathBuf> = std::fs::read_dir(&full)
            .map_err(|_| signing_failed())?
            .collect::<std::io::Result<Vec<_>>>()
            .map_err(|_| signing_failed())?
            .into_iter()
            .map(|e| e.file_name().into())
            .collect();
        entries.sort();
        for name in entries {
            // Skip `_CodeSignature` directories when scanning for Mach-O files.
            if name == Path::new("_CodeSignature") {
                continue;
            }
            let child_rel = if relative.as_os_str().is_empty() {
                name
            } else {
                relative.join(name)
            };
            walk(root, &child_rel, bundles, machos, deadline)?;
        }
    } else if meta.is_file() && meta.len() >= 32 && is_macho(&full) {
        machos.push(relative.to_owned());
    }
    Ok(())
}

fn is_macho(path: &Path) -> bool {
    let Ok(mut file) = File::open(path) else {
        return false;
    };
    let mut header = [0u8; 8];
    if file.read_exact(&mut header).is_err() {
        return false;
    }
    match header[..4] {
        // Thin Mach-O 32/64 little/big endian
        [0xcf, 0xfa, 0xed, 0xfe]
        | [0xfe, 0xed, 0xfa, 0xcf]
        | [0xce, 0xfa, 0xed, 0xfe]
        | [0xfe, 0xed, 0xfa, 0xce] => true,
        // Fat Mach-O 32/64 (distinguish from Java .class 0xcafebabe by nfat_arch in 1..=16)
        [0xca, 0xfe, 0xba, 0xbe] | [0xca, 0xfe, 0xba, 0xbf] => {
            let count = u32::from_be_bytes([header[4], header[5], header[6], header[7]]);
            (1..=16).contains(&count)
        }
        _ => false,
    }
}

fn bundle_main_executable(root: &Path, bundle_rel: &Path) -> Option<PathBuf> {
    let bundle_dir = if bundle_rel.as_os_str().is_empty() {
        root.to_owned()
    } else {
        root.join(bundle_rel)
    };
    let is_framework = bundle_rel.extension().is_some_and(|e| e == "framework");
    let plist_path = if is_framework {
        bundle_dir.join("Resources/Info.plist")
    } else {
        bundle_dir.join("Contents/Info.plist")
    };
    let value = plist::Value::from_file(&plist_path).ok()?;
    let executable = value
        .as_dictionary()?
        .get("CFBundleExecutable")?
        .as_string()?;
    if executable.is_empty() || executable.contains(['/', '\\']) {
        return None;
    }
    let candidate = if is_framework {
        bundle_dir.join(executable)
    } else {
        bundle_dir.join("Contents/MacOS").join(executable)
    };
    let canonical = candidate.canonicalize().ok()?;
    canonical.strip_prefix(root).ok().map(Path::to_owned)
}

fn depth(path: &Path) -> usize {
    path.components().count()
}

fn signing_failed() -> AppError {
    AppError::new(
        "MACOS_SIGNING_FAILED",
        "Failed to re-sign the dedicated macOS application bundle.",
        3,
    )
}
