//! Ordered deployment effects: publish adapter, clone/copy QQ.app, patch package.json,
//! and dynamically re-sign inside-out with `/usr/bin/codesign`.
use super::*;
use crate::napcat::install::macos::bundle::{self, Artifact};
use crate::storage::state::private_dir;

pub struct Assembly<'a> {
    pub source_root: &'a Path,
    pub prepared: &'a Prepared,
    pub adapter: &'a AdapterPlan,
    pub package: &'a PackageEdit,
}

impl Assembly<'_> {
    pub fn execute(
        &self,
        root: &Path,
        deadline: Instant,
        guard: impl Fn() -> Result<()>,
    ) -> Result<Artifact> {
        crate::core::deadline::check(deadline)?;
        guard()?;
        let expected = self.prepared.adapter_plan()?;
        if root != self.prepared.current_directory().join("QQ.app")
            || self.adapter.digest() != expected.digest()
            || self.adapter.entry() != expected.entry()
            || self.package.destination() != root.join("Contents/Resources/app/package.json")
        {
            return Err(invalid());
        }
        private_dir(&self.prepared.current_directory().join("adapter"))?;
        guard()?;
        self.adapter.publish(&guard)?;
        let checked = || {
            crate::core::deadline::check(deadline)?;
            guard()?;
            self.adapter.verify()?;
            Ok(())
        };
        checked()?;
        bundle::copy_app(self.source_root, root, deadline)?;
        checked()?;
        self.prepared
            .deploy_package(root, self.package, deadline, checked)?;
        checked()?;
        bundle::sign_bundle(root, deadline)?;
        checked()?;
        Artifact::capture(root, deadline)
    }
}
