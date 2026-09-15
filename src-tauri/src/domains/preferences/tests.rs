//! Draft cross-layer check for the preferences context: the memory adapter
//! draft satisfies both application ports as one instance. The domain and
//! application layers have their own scenario suites.
use super::{
    app::{command::Store as CommandStore, query::Store as QueryStore},
    domain::{Expected, Key, RemoveOutcome, Scope, Value, CHANGED_EVENT, REMOVED_EVENT},
    infra::memory::Store,
};

#[test]
fn one_memory_instance_serves_both_ports() {
    let store = Store::new();
    let key = Key::new("editor.theme").unwrap();
    let value = Value::text("dark").unwrap();
    let outcome = CommandStore::replace(
        &store,
        Scope::global(),
        &key,
        value.clone(),
        Expected::absent(),
    )
    .unwrap();
    assert!(outcome.is_changed());
    assert_eq!(outcome.event().unwrap().name, CHANGED_EVENT);
    assert_eq!(QueryStore::list(&store, Scope::global()).unwrap().len(), 1);
    let expected = Expected::revision(1).unwrap();
    let same = CommandStore::replace(&store, Scope::global(), &key, value, expected).unwrap();
    assert!(!same.is_changed());
    let removed = CommandStore::remove(&store, Scope::global(), &key, expected).unwrap();
    let RemoveOutcome::Removed { event, .. } = removed else {
        panic!("expected removal");
    };
    assert_eq!(event.name, REMOVED_EVENT);
    assert!(QueryStore::read(&store, Scope::global(), &key)
        .unwrap()
        .is_none());
}
