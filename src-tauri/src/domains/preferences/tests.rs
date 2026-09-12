use super::{app::{command, port::PreferenceStore, query}, domain::{self, ChangeStatus, Expected, Scope, Value}, infra::memory::Store};
use crate::shared::id::Id;

fn key(value: &str) -> domain::Key { domain::Key::new(value).unwrap() }
fn workspace_id() -> Id { Id::parse("01900000-0000-7000-8000-000000000001").unwrap() }

#[test]
fn conditional_values_and_events() {
    let store = Store::new();
    let value = Value::text("dark").unwrap();
    let result = store.replace(Scope::global(), key("editor.theme"), value.clone(), Expected::absent()).unwrap();
    assert_eq!(result.status, ChangeStatus::Changed);
    assert_eq!(result.entry.revision, 1);
    assert_eq!(result.event.as_ref().unwrap().name, "preference.changed");
    let expected = Expected::revision(1).unwrap();
    let same = store.replace(Scope::global(), key("editor.theme"), value, expected).unwrap();
    assert_eq!(same.status, ChangeStatus::Unchanged);
    assert!(same.event.is_none());
    let removed = store.remove(Scope::global(), key("editor.theme"), expected).unwrap();
    assert!(removed.removed);
    assert_eq!(removed.event.as_ref().unwrap().name, "preference.removed");
}

#[test]
fn app_services_use_the_same_store() {
    let store = Store::new();
    let commands = command::Service::new(&store);
    let queries = query::Service::new(&store);
    let value = Value::text("dark").unwrap();
    commands.replace(Scope::for_workspace(workspace_id()), key("theme"), value, Expected::absent()).unwrap();
    assert!(queries.read(Scope::for_workspace(workspace_id()), key("theme")).unwrap().is_some());
}
