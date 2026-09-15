use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{
    app::{command, query},
    domain::{Expected, ListFilter},
    infra::memory::Store,
};
use crate::shared::id::Id;

fn id(value: &str) -> Id {
    Id::parse(value).unwrap()
}

fn at() -> SystemTime {
    UNIX_EPOCH + Duration::from_millis(100)
}

fn revision(value: u64) -> Expected {
    Expected::revision(value).unwrap()
}

#[test]
fn app_services_share_the_memory_registry() {
    let store = Store::new();
    let commands = command::Service::new(&store, command::Discard);
    let queries = query::Service::new(&store);
    let workspace = id("01900000-0000-7000-8000-000000000001");

    commands
        .register(workspace, "Atelier", "/tmp/atelier", at())
        .unwrap();
    assert_eq!(queries.list(ListFilter::ActiveOnly).unwrap().len(), 1);
    let archived = commands.archive(workspace, revision(1), at()).unwrap();
    assert!(archived.is_changed());
    assert!(queries.read(workspace).unwrap().is_some());
}
