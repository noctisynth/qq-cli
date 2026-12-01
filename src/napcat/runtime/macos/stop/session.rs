//! Lifecycle composition for macOS instance stop: verify recorded PID/start-time,
//! terminate the dedicated process group (`SIGTERM` -> `SIGKILL`), and persist `p2`.
use super::super::run;
use super::{
    journal::{self, Record},
    unknown, unverifiable,
};
use crate::{
    core::error::Result,
    napcat::runtime::{lifecycle_lock, start_intent},
    native::process,
    storage::{
        references::References,
        state::{Installation, Instance, Lock, Store, Transaction},
    },
};
use std::time::Instant;

pub struct Stopped {
    pub instance_id: String,
    pub reused: bool,
}

pub fn execute(
    store: &Store,
    refs: &References,
    selected: &Instance,
    deadline: Instant,
) -> Result<Stopped> {
    let lifecycle = lifecycle_lock(store, deadline)?;
    locked(store, refs, selected, &lifecycle, deadline)
}

pub(in crate::napcat::runtime::macos) fn locked(
    store: &Store,
    refs: &References,
    selected: &Instance,
    lifecycle: &Lock,
    deadline: Instant,
) -> Result<Stopped> {
    let tx = store.transaction(deadline)?;
    let state_lock = tx.lock_identity()?;
    let instance = tx
        .registry
        .instances
        .iter()
        .find(|i| i.id == selected.id)
        .ok_or_else(unverifiable)?
        .clone();
    if instance != *selected {
        return Err(unverifiable());
    }
    let mut installed = tx
        .registry
        .installations
        .iter()
        .filter(|i| i.id == instance.installation_id);
    let installation = installed.next().ok_or_else(unverifiable)?.clone();
    if installed.next().is_some() {
        return Err(unverifiable());
    }
    let prior = journal::load(store, refs, &instance)?;
    if let Some(record) = &prior {
        verify_binding(&tx, refs, record, false, deadline)?;
        if record.completed {
            if !matches!(instance.state.as_str(), "stopping" | "stopped") {
                return Err(unverifiable());
            }
            acknowledge(tx, lifecycle, record)?;
            return Ok(Stopped {
                instance_id: instance.id,
                reused: true,
            });
        }
    }
    let record = match &prior {
        Some(record) => record.clone(),
        None => {
            let origin = original(&tx, refs, &instance, &installation, deadline)?;
            if let Some(origin) = &origin {
                origin.scope.as_ref().ok_or_else(unverifiable)?;
            }
            Record {
                schema_version: 1,
                instance: instance.clone(),
                installation: installation.clone(),
                origin,
                completed: false,
            }
        }
    };
    let mut tx = tx;
    if prior.is_none() {
        journal::save(store, refs, &record)?;
    }
    tx.verify_lock()?;
    lifecycle.verify()?;
    tx.registry
        .instances
        .iter_mut()
        .find(|i| i.id == instance.id)
        .ok_or_else(unverifiable)?
        .state = "stopping".into();
    tx.commit()?;

    let stop_result = (|| -> Result<Stopped> {
        if let Some(origin) = &record.origin {
            let previous_boot = !process::current_boot(&origin.owner)?;
            if !previous_boot {
                process::terminate_process_group(&origin.owner, deadline)?;
            }
        }
        let tx = store.transaction(deadline)?;
        if tx.lock_identity()? != state_lock
            || journal::load(store, refs, &record.instance)?.as_ref() != Some(&record)
        {
            return Err(unverifiable());
        }
        verify_binding(&tx, refs, &record, true, deadline)?;
        let mut complete = record.clone();
        complete.completed = true;
        journal::save(store, refs, &complete)?;
        acknowledge(tx, lifecycle, &complete)?;
        Ok(Stopped {
            instance_id: record.instance.id.clone(),
            reused: false,
        })
    })();

    stop_result.map_err(|_| {
        let mut error = unknown();
        error.details = Some(Box::new(
            crate::core::contracts::failure::Details::Instance {
                instance_id: instance.id.clone(),
            },
        ));
        error.next_action = Some(Box::new(
            crate::core::contracts::action::NextAction::Doctor {
                instance: Some(instance.id),
            },
        ));
        error
    })
}

fn original(
    tx: &Transaction<'_>,
    refs: &References,
    instance: &Instance,
    installation: &Installation,
    deadline: Instant,
) -> Result<Option<run::Origin>> {
    if run::has_record(tx.store(), &instance.id, &instance.run_id)? {
        return run::stop_origin(tx, refs, instance, installation, deadline).map(Some);
    }
    if matches!(
        instance.state.as_str(),
        "preparing" | "prepared" | "stopping" | "stopped"
    ) && instance.account.is_none()
        && instance.process_id.is_none()
        && instance.process_started.is_none()
        && !start_intent::has_run_claim(tx.store(), &instance.id, &instance.run_id)?
    {
        return Ok(None);
    }
    Err(unverifiable())
}

fn verify_binding(
    tx: &Transaction<'_>,
    refs: &References,
    record: &Record,
    stopping: bool,
    deadline: Instant,
) -> Result<()> {
    let instance = tx
        .registry
        .instances
        .iter()
        .find(|i| i.id == record.instance.id)
        .ok_or_else(unverifiable)?;
    let mut expected = record.instance.clone();
    if stopping {
        expected.state = "stopping".into();
    } else if matches!(instance.state.as_str(), "stopping" | "stopped") {
        expected.state = instance.state.clone();
    }
    if *instance != expected
        || tx
            .registry
            .installations
            .iter()
            .filter(|i| i.id == record.installation.id)
            .count()
            != 1
        || !tx.registry.installations.contains(&record.installation)
        || original(tx, refs, instance, &record.installation, deadline)? != record.origin
    {
        return Err(unverifiable());
    }
    tx.verify_lock()
}

fn acknowledge(mut tx: Transaction<'_>, lifecycle: &Lock, record: &Record) -> Result<()> {
    if !record.completed {
        return Err(unverifiable());
    }
    tx.verify_lock()?;
    lifecycle.verify()?;
    tx.registry
        .instances
        .iter_mut()
        .find(|i| i.id == record.instance.id)
        .ok_or_else(unverifiable)?
        .state = "stopped".into();
    tx.commit()?;
    lifecycle.verify()
}
