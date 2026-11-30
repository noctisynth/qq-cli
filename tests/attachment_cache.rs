use qq_cli::core::domain::Scope;
use qq_cli::messaging::attachments::{self, Kind, Retained};
use qq_cli::requests::ledger::{self, Begin, Outcome};
use qq_cli::storage::state::Store;
use serde_json::json;
use std::time::{Duration, Instant, SystemTime};

fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(5)
}
fn scope() -> Scope {
    Scope {
        instance_id: "instance-example".into(),
        account: "10001".into(),
    }
}
fn prepare(temp: &std::path::Path, store: &Store, key: &str, outcome: Outcome) -> Retained {
    let source = temp.join(format!("{key}.bin"));
    std::fs::write(&source, b"synthetic cached bytes").unwrap();
    let retained = attachments::prepare(&source, Kind::File, store, deadline())
        .unwrap()
        .retain(store, key, &scope(), deadline())
        .unwrap();
    let Begin::Fresh(intent) = ledger::begin(
        store,
        key,
        "send",
        &scope(),
        &json!({"fixture":key}),
        deadline(),
    )
    .unwrap() else {
        panic!("duplicate synthetic request")
    };
    if outcome == Outcome::Pending {
        drop(intent);
    } else {
        intent.finish(outcome, None).unwrap();
    }
    retained
}
fn old() -> SystemTime {
    SystemTime::now() + Duration::from_secs(2 * 24 * 60 * 60)
}

#[test]
fn cache_prune_keeps_uncertain_active_and_young_snapshots_and_is_scope_filtered() {
    let temp = tempfile::tempdir().unwrap();
    let store = Store::new(temp.path().join("state"));
    let accepted = prepare(temp.path(), &store, "accepted", Outcome::Accepted);
    let rejected = prepare(temp.path(), &store, "rejected", Outcome::Rejected);
    let pending = prepare(temp.path(), &store, "pending", Outcome::Pending);
    let unknown = prepare(temp.path(), &store, "unknown", Outcome::Unknown);
    let unkeyed_src = temp.path().join("unkeyed.bin");
    std::fs::write(&unkeyed_src, b"unkeyed cached bytes").unwrap();
    let unkeyed = attachments::prepare(&unkeyed_src, Kind::File, &store, deadline())
        .unwrap()
        .retain(&store, "auto-unkeyed", &scope(), deadline())
        .unwrap();
    let young =
        qq_cli::messaging::attachments::cache::prune(&store, None, SystemTime::now(), deadline())
            .unwrap();
    assert_eq!(
        serde_json::to_value(young).unwrap()["data"]["removedFiles"],
        0
    );
    let other = qq_cli::messaging::attachments::cache::prune(
        &store,
        Some("other-instance"),
        old(),
        deadline(),
    )
    .unwrap();
    assert_eq!(
        serde_json::to_value(other).unwrap()["data"]["removedFiles"],
        0
    );
    let result =
        qq_cli::messaging::attachments::cache::prune(&store, None, old(), deadline()).unwrap();
    let value = serde_json::to_value(result).unwrap();
    let schema = qq_cli::cli::registry::get("media.prune").unwrap();
    assert!(
        jsonschema::validator_for(&schema["responseSchema"])
            .unwrap()
            .is_valid(&value)
    );
    assert_eq!(value["data"]["removedFiles"], 3);
    assert_eq!(value["data"]["preservedEntries"], 2);
    assert!(!accepted.directory().exists());
    assert!(!rejected.directory().exists());
    assert!(!unkeyed.directory().exists());
    assert!(pending.path().exists());
    assert!(unknown.path().exists());
    assert!(ledger::get(&store, "accepted").is_ok());
}

#[test]
fn prune_preserves_directories_with_foreign_files_and_deletes_only_owned_entries() {
    let temp = tempfile::tempdir().unwrap();
    let store = Store::new(temp.path().join("state"));
    let clean = prepare(temp.path(), &store, "clean", Outcome::Accepted);
    let foreign = prepare(temp.path(), &store, "foreign", Outcome::Accepted);
    std::fs::write(foreign.directory().join("unowned.bin"), b"must remain").unwrap();
    let result =
        qq_cli::messaging::attachments::cache::prune(&store, None, old(), deadline()).unwrap();
    let value = serde_json::to_value(result).unwrap();
    assert_eq!(value["data"]["removedEntries"], 1);
    assert_eq!(value["data"]["preservedEntries"], 1);
    assert!(!clean.directory().exists());
    assert!(foreign.path().exists());
    assert!(foreign.directory().join("unowned.bin").exists());
}

#[test]
fn media_prune_without_any_cache_is_offline_and_does_not_initialize_state() {
    use clap::Parser;
    let temp = tempfile::tempdir().unwrap();
    let config = temp.path().join("config.json");
    std::fs::write(&config, r#"{"stateDir":"state"}"#).unwrap();
    let cli = qq_cli::cli::args::Cli::try_parse_from([
        "qq-cli",
        "media",
        "prune",
        "--config",
        config.to_str().unwrap(),
    ])
    .unwrap();
    let output = qq_cli::app::execute(cli);
    assert_eq!(output.exit_code(), 0);
    assert_eq!(
        serde_json::to_value(output).unwrap()["data"]["removedFiles"],
        0
    );
    assert!(!temp.path().join("state").exists());
}
