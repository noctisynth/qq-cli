//! Private `p2` stop records, independent of Windows Job/`p1` records.
use super::super::run::Origin;
use super::unverifiable;
use crate::{
    core::error::Result,
    storage::{
        references::References,
        state::{self, Installation, Instance, Store},
    },
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Record {
    pub schema_version: u8,
    pub instance: Instance,
    pub installation: Installation,
    pub origin: Option<Origin>,
    pub completed: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pointer {
    schema_version: u8,
    reference: String,
}

fn path(store: &Store, instance: &Instance) -> Result<PathBuf> {
    let id = crate::napcat::runtime::runtime_store::identity(&instance.id, &instance.run_id)?;
    let path = store.root().join("macos-stops").join(format!("{id}.json"));
    state::reject_links(&path)?;
    Ok(path)
}

pub(super) fn load(
    store: &Store,
    refs: &References,
    instance: &Instance,
) -> Result<Option<Record>> {
    let pointer: Pointer = match crate::storage::config::read_json(&path(store, instance)?, 4096) {
        Ok(value) => value,
        Err(error) if error.code == "FILE_NOT_FOUND" => return Ok(None),
        Err(error) => return Err(error),
    };
    if pointer.schema_version != 1 {
        return Err(unverifiable());
    }
    let record: Record = refs.get("p2", &pointer.reference)?;
    validate(&record)?;
    if record.instance.id != instance.id || record.instance.run_id != instance.run_id {
        return Err(unverifiable());
    }
    Ok(Some(record))
}

pub(super) fn save(store: &Store, refs: &References, record: &Record) -> Result<()> {
    validate(record)?;
    let path = path(store, &record.instance)?;
    state::private_dir(path.parent().ok_or_else(unverifiable)?)?;
    let reference = refs.issue("p2", record)?;
    state::atomic_json(
        &path,
        &Pointer {
            schema_version: 1,
            reference,
        },
    )
}

fn validate(record: &Record) -> Result<()> {
    if record.schema_version != 1
        || record.instance.installation_id != record.installation.id
        || !matches!(
            record.instance.state.as_str(),
            "preparing" | "prepared" | "starting" | "login_required" | "ready"
        )
    {
        return Err(unverifiable());
    }
    match &record.origin {
        None => {
            if !matches!(record.instance.state.as_str(), "preparing" | "prepared")
                || record.instance.account.is_some()
                || record.instance.process_id.is_some()
                || record.instance.process_started.is_some()
            {
                return Err(unverifiable());
            }
        }
        Some(origin) => {
            let scope = origin.scope.as_ref().ok_or_else(unverifiable)?;
            origin.owner.validate_for_host()?;
            if origin.target.instance_id != record.instance.id
                || origin.target.run_id != record.instance.run_id
                || origin.target.installation_id != record.installation.id
                || origin.target.installation_digest != record.installation.digest
                || origin.owner.image() != scope.app().join("Contents/MacOS/QQ")
            {
                return Err(unverifiable());
            }
        }
    }
    Ok(())
}
