use std::cell::RefCell;

use super::command::{self, Publisher};
use super::query::{self, Source};
use crate::domains::preferences::domain::{
    Entry, Event, Expected, Key, RemoveOutcome, ReplaceOutcome, Scope, Value, CHANGED_EVENT,
    REMOVED_EVENT,
};
use crate::domains::preferences::infra::memory::Store;
use crate::shared::errors::{Classified, Context, Failure, Kind};
use crate::shared::id::Id;

fn key(text: &str) -> Key {
    Key::new(text).unwrap()
}

fn text(value: &str) -> Value {
    Value::text(value).unwrap()
}

fn revision(value: u64) -> Expected {
    Expected::revision(value).unwrap()
}

fn store_failure() -> Failure {
    Failure::new(Kind::Unavailable, "preference store unavailable")
        .with_type("preferences.store_unavailable")
}

/// Records published events; can observe the store at publication time.
#[derive(Default)]
struct Recording<'a> {
    events: RefCell<Vec<Event>>,
    observed: RefCell<Vec<Option<Entry>>>,
    observe: Option<Box<dyn Fn() -> Option<Entry> + 'a>>,
}

impl Publisher for Recording<'_> {
    fn publish(&self, event: &Event) {
        self.events.borrow_mut().push(event.clone());
        if let Some(observe) = &self.observe {
            self.observed.borrow_mut().push(observe());
        }
    }
}

/// Fails every call before any effect.
struct Fault;

impl command::Store for Fault {
    fn replace(&self, _: Scope, _: &Key, _: Value, _: Expected) -> Result<ReplaceOutcome, Failure> {
        Err(store_failure())
    }

    fn remove(&self, _: Scope, _: &Key, _: Expected) -> Result<RemoveOutcome, Failure> {
        Err(store_failure())
    }
}

impl query::Store for Fault {
    fn read(&self, _: Scope, _: &Key) -> Result<Option<Entry>, Failure> {
        Err(store_failure())
    }

    fn list(&self, _: Scope) -> Result<Vec<Entry>, Failure> {
        Err(store_failure())
    }
}

/// A12: operation name, preserved classification, reachable inner failure,
/// no echo of key or value text.
fn require_failure(
    err: Context<Failure>,
    operation: &str,
    kind: Kind,
    error_type: &str,
    secrets: &[&str],
) {
    assert_eq!(err.to_string(), operation);
    let classification = err.classification().expect("classified");
    assert_eq!(classification.kind, kind);
    assert_eq!(classification.error_type, Some(error_type));
    assert_eq!(err.inner().kind(), kind);
    let message = format!("{err} {}", err.inner());
    for secret in secrets {
        assert!(!message.contains(secret), "failure echoes input: {message}");
    }
}

#[test]
fn a02_create_publishes_once() {
    let store = Store::new();
    let published = Recording::default();
    let commands = command::Service::new(&store, &published);
    let key = key("editor.theme");
    let outcome = commands
        .replace(Scope::global(), &key, text("dark"), Expected::absent())
        .unwrap();
    assert!(outcome.is_changed());
    assert_eq!(outcome.entry().revision(), 1);
    let events = published.events.borrow();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].name, CHANGED_EVENT);
    assert_eq!(events[0].revision, 1);
    let queries = query::Service::new(&store);
    let entry = queries
        .read(Scope::global(), &key)
        .unwrap()
        .expect("stored");
    assert_eq!(entry.revision(), 1);
    assert_eq!(entry.value(), &text("dark"));
}

#[test]
fn a03_unchanged_publishes_nothing() {
    let store = Store::new();
    let published = Recording::default();
    let commands = command::Service::new(&store, &published);
    let key = key("editor.theme");
    commands
        .replace(Scope::global(), &key, text("dark"), Expected::absent())
        .unwrap();
    let outcome = commands
        .replace(Scope::global(), &key, text("dark"), revision(1))
        .unwrap();
    assert!(!outcome.is_changed());
    assert_eq!(outcome.entry().revision(), 1);
    assert_eq!(published.events.borrow().len(), 1);
}

#[test]
fn a04_conflict_leaves_state_and_publishes_nothing() {
    let store = Store::new();
    let published = Recording::default();
    let commands = command::Service::new(&store, &published);
    let queries = query::Service::new(&store);
    let key = key("editor.theme");
    commands
        .replace(Scope::global(), &key, text("dark"), Expected::absent())
        .unwrap();
    for expected in [Expected::absent(), revision(9)] {
        let err = commands
            .replace(Scope::global(), &key, text("light"), expected)
            .unwrap_err();
        require_failure(
            err,
            "preferences.replace",
            Kind::Conflict,
            "preferences.conflict",
            &["editor.theme", "light"],
        );
    }
    assert_eq!(published.events.borrow().len(), 1);
    let entry = queries
        .read(Scope::global(), &key)
        .unwrap()
        .expect("still stored");
    assert_eq!(entry.revision(), 1);
    assert_eq!(entry.value(), &text("dark"));
}

#[test]
fn a06_remove_present_then_absent() {
    let store = Store::new();
    let published = Recording::default();
    let commands = command::Service::new(&store, &published);
    let queries = query::Service::new(&store);
    let key = key("editor.theme");
    commands
        .replace(Scope::global(), &key, text("dark"), Expected::absent())
        .unwrap();
    let outcome = commands.remove(Scope::global(), &key, revision(1)).unwrap();
    let RemoveOutcome::Removed { revision, .. } = outcome else {
        panic!("expected removal");
    };
    assert_eq!(revision, 2);
    {
        let events = published.events.borrow();
        assert_eq!(events.len(), 2);
        assert_eq!(events[1].name, REMOVED_EVENT);
        assert_eq!(events[1].revision, 2);
    }
    assert!(queries.read(Scope::global(), &key).unwrap().is_none());
    let again = commands
        .remove(Scope::global(), &key, Expected::absent())
        .unwrap();
    assert_eq!(again, RemoveOutcome::Absent);
    assert_eq!(published.events.borrow().len(), 2);
}

#[test]
fn a07_store_failure_passes_through() {
    let published = Recording::default();
    let commands = command::Service::new(Fault, &published);
    let queries = query::Service::new(Fault);
    let key = key("editor.theme");
    let err = commands
        .replace(Scope::global(), &key, text("dark"), Expected::absent())
        .unwrap_err();
    require_failure(
        err,
        "preferences.replace",
        Kind::Unavailable,
        "preferences.store_unavailable",
        &["editor.theme", "dark"],
    );
    let err = commands
        .remove(Scope::global(), &key, revision(1))
        .unwrap_err();
    require_failure(
        err,
        "preferences.remove",
        Kind::Unavailable,
        "preferences.store_unavailable",
        &["editor.theme"],
    );
    assert!(published.events.borrow().is_empty());

    let err = queries.read(Scope::global(), &key).unwrap_err();
    require_failure(
        err,
        "preferences.read",
        Kind::Unavailable,
        "preferences.store_unavailable",
        &["editor.theme"],
    );
    let err = queries.list(Scope::global()).unwrap_err();
    require_failure(
        err,
        "preferences.list",
        Kind::Unavailable,
        "preferences.store_unavailable",
        &[],
    );
    let err = queries
        .resolve(Scope::global(), &key, text("dark"))
        .unwrap_err();
    require_failure(
        err,
        "preferences.resolve",
        Kind::Unavailable,
        "preferences.store_unavailable",
        &["editor.theme", "dark"],
    );
}

#[test]
fn a08_publisher_sees_committed_state() {
    let store = Store::new();
    let key = key("editor.theme");
    let published = Recording {
        observe: Some(Box::new({
            let store = &store;
            let key = key.clone();
            move || query::Store::read(store, Scope::global(), &key).unwrap()
        })),
        ..Recording::default()
    };
    let commands = command::Service::new(&store, &published);
    commands
        .replace(Scope::global(), &key, text("dark"), Expected::absent())
        .unwrap();
    commands
        .replace(Scope::global(), &key, text("light"), revision(1))
        .unwrap();
    let observed = published.observed.borrow();
    let revisions: Vec<_> = observed
        .iter()
        .map(|entry| entry.as_ref().map(Entry::revision))
        .collect();
    assert_eq!(revisions, vec![Some(1), Some(2)]);
}

#[test]
fn a09_read_and_list() {
    let store = Store::new();
    let commands = command::Service::new(&store, command::Discard);
    let queries = query::Service::new(&store);
    for (name, value) in [("z.last", "z"), ("a.first", "a")] {
        commands
            .replace(Scope::global(), &key(name), text(value), Expected::absent())
            .unwrap();
    }
    let present = queries
        .read(Scope::global(), &key("z.last"))
        .unwrap()
        .expect("present");
    assert_eq!(present.value(), &text("z"));
    assert!(queries
        .read(Scope::global(), &key("missing"))
        .unwrap()
        .is_none());
    let listed = queries.list(Scope::global()).unwrap();
    let names: Vec<_> = listed.iter().map(|e| e.key().as_str()).collect();
    assert_eq!(names, ["a.first", "z.last"]);
    let other = Scope::for_workspace(Id::parse("01900000-0000-7000-8000-000000000001").unwrap());
    assert!(queries.list(other).unwrap().is_empty());
}

#[test]
fn a10_resolve_never_writes() {
    let store = Store::new();
    let commands = command::Service::new(&store, command::Discard);
    let queries = query::Service::new(&store);
    let key_theme = key("editor.theme");
    commands
        .replace(
            Scope::global(),
            &key_theme,
            text("dark"),
            Expected::absent(),
        )
        .unwrap();
    let resolved = queries
        .resolve(Scope::global(), &key_theme, text("light"))
        .unwrap();
    assert_eq!(resolved.value, text("dark"));
    assert_eq!(resolved.source, Source::Stored { revision: 1 });
    let missing = key("editor.wrap");
    let resolved = queries
        .resolve(Scope::global(), &missing, Value::boolean(true))
        .unwrap();
    assert_eq!(resolved.value, Value::boolean(true));
    assert_eq!(resolved.source, Source::Fallback);
    assert!(queries.read(Scope::global(), &missing).unwrap().is_none());
    assert_eq!(queries.list(Scope::global()).unwrap().len(), 1);
}
