use super::{app::{command, port::WorkspaceStore, query}, domain::{self, ChangeStatus, Expected, ListFilter, Status}, infra::memory::Store};
use crate::shared::id::Id;
use std::time::{Duration, UNIX_EPOCH};

fn id(value: &str) -> Id { Id::parse(value).unwrap() }
fn at() -> std::time::SystemTime { UNIX_EPOCH + Duration::from_millis(100) }
fn revision(value: u64) -> Expected { Expected::revision(value).unwrap() }

#[test]
fn registry_lifecycle_and_uniqueness() {
    let store = Store::new();
    let first = id("01900000-0000-7000-8000-000000000001");
    let second = id("01900000-0000-7000-8000-000000000002");
    let created = store.register(first, "Atelier", "/tmp/atelier", at()).unwrap();
    assert_eq!(created.workspace.revision, 1);
    assert!(store.register(second, "Other", "/tmp/atelier", at()).is_err());
    store.register(second, "Other", "/tmp/other", at()).unwrap();
    let archived = store.archive(first, revision(1), at()).unwrap();
    assert_eq!(archived.workspace.status, Status::Archived);
    assert_eq!(archived.event.as_ref().unwrap().name, "workspace.archived");
    let forgotten = store.forget(first, revision(2)).unwrap();
    assert!(forgotten.removed);
    assert!(store.read(first).unwrap().is_none());
}

#[test]
fn app_services_share_registry() {
    let store = Store::new();
    let commands = command::Service::new(&store);
    let queries = query::Service::new(&store);
    let first = id("01900000-0000-7000-8000-000000000001");
    commands.register(first, "Atelier", "/tmp/atelier", at()).unwrap();
    assert_eq!(queries.list(ListFilter::ActiveOnly).unwrap().len(), 1);
    assert_eq!(commands.archive(first, revision(1), at()).unwrap().status, ChangeStatus::Changed);
}
