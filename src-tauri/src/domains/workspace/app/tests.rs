use std::cell::RefCell;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{command, query};
use crate::domains::workspace::domain::{
    Event, Expected, Forgotten, ListFilter, MutationOutcome, Registered, Workspace,
};
use crate::domains::workspace::infra::memory::Store;
use crate::shared::errors::{Classified, Failure, Kind};
use crate::shared::id::Id;

fn id(value: &str) -> Id {
    Id::parse(value).unwrap()
}
fn at() -> SystemTime {
    UNIX_EPOCH + Duration::from_millis(100)
}
fn later() -> SystemTime {
    UNIX_EPOCH + Duration::from_millis(200)
}
fn revision(value: u64) -> Expected {
    Expected::revision(value).unwrap()
}
fn unavailable() -> Failure {
    Failure::new(Kind::Unavailable, "workspace store unavailable")
        .with_type("workspace.store_unavailable")
}

#[derive(Default)]
struct Recording<'a> {
    events: RefCell<Vec<Event>>,
    observed: RefCell<Vec<Option<Workspace>>>,
    observe: Option<Box<dyn Fn() -> Option<Workspace> + 'a>>,
}

impl command::Publisher for Recording<'_> {
    fn publish(&self, event: &Event) {
        self.events.borrow_mut().push(event.clone());
        if let Some(observe) = &self.observe {
            self.observed.borrow_mut().push(observe());
        }
    }
}

struct Fault;

impl command::Store for Fault {
    fn register(&self, _: Id, _: &str, _: &str, _: SystemTime) -> Result<Registered, Failure> {
        Err(unavailable())
    }
    fn rename(
        &self,
        _: Id,
        _: &str,
        _: Expected,
        _: SystemTime,
    ) -> Result<Option<MutationOutcome>, Failure> {
        Err(unavailable())
    }
    fn archive(
        &self,
        _: Id,
        _: Expected,
        _: SystemTime,
    ) -> Result<Option<MutationOutcome>, Failure> {
        Err(unavailable())
    }
    fn restore(
        &self,
        _: Id,
        _: Expected,
        _: SystemTime,
    ) -> Result<Option<MutationOutcome>, Failure> {
        Err(unavailable())
    }
    fn forget(&self, _: Id, _: Expected) -> Result<Option<Forgotten>, Failure> {
        Err(unavailable())
    }
}

impl query::Store for Fault {
    fn read(&self, _: Id) -> Result<Option<Workspace>, Failure> {
        Err(unavailable())
    }
    fn list(&self, _: ListFilter) -> Result<Vec<Workspace>, Failure> {
        Err(unavailable())
    }
}

fn require_failure(error: &command::Error, operation: &str, kind: Kind, error_type: &str) {
    assert_eq!(error.to_string(), operation);
    let classification = error.classification().expect("classified");
    assert_eq!(classification.kind, kind);
    assert_eq!(classification.error_type, Some(error_type));
    assert_eq!(error.inner().kind(), kind);
}

#[test]
fn wa02_register_publishes_and_reads() {
    let store = Store::new();
    let published = Recording::default();
    let commands = command::Service::new(&store, &published);
    let queries = query::Service::new(&store);
    let workspace = id("01900000-0000-7000-8000-000000000001");
    let result = commands
        .register(workspace, "Atelier", "/tmp/atelier", at())
        .unwrap();
    assert_eq!(result.workspace.revision(), 1);
    assert_eq!(result.event.name, "workspace.registered");
    assert_eq!(published.events.borrow().len(), 1);
    assert_eq!(queries.read(workspace).unwrap().unwrap(), result.workspace);
    assert_eq!(queries.list(ListFilter::ActiveOnly).unwrap().len(), 1);
}

#[test]
fn wa03_mutations_publish_only_changed_results() {
    let store = Store::new();
    let published = Recording::default();
    let commands = command::Service::new(&store, &published);
    let workspace = id("01900000-0000-7000-8000-000000000001");
    commands
        .register(workspace, "Atelier", "/tmp/atelier", at())
        .unwrap();
    let unchanged = commands
        .rename(workspace, "Atelier", revision(1), later())
        .unwrap();
    assert!(matches!(unchanged, MutationOutcome::Unchanged { .. }));
    assert_eq!(published.events.borrow().len(), 1);
    let renamed = commands
        .rename(workspace, "Atelier North", revision(1), later())
        .unwrap();
    assert!(renamed.is_changed());
    assert_eq!(published.events.borrow().len(), 2);
    let archived = commands.archive(workspace, revision(2), later()).unwrap();
    assert!(archived.is_changed());
    let unchanged_archive = commands.archive(workspace, revision(3), later()).unwrap();
    assert!(!unchanged_archive.is_changed());
    let restored = commands.restore(workspace, revision(3), later()).unwrap();
    assert!(restored.is_changed());
    let archived_again = commands.archive(workspace, revision(4), later()).unwrap();
    assert!(archived_again.is_changed());
    let forgotten = commands.forget(workspace, revision(5)).unwrap();
    assert!(forgotten.is_some());
    assert_eq!(published.events.borrow().len(), 6);
}

#[test]
fn wa05_absence_is_an_application_policy() {
    let store = Store::new();
    let published = Recording::default();
    let commands = command::Service::new(&store, &published);
    let missing = id("01900000-0000-7000-8000-000000000002");
    let error = commands
        .rename(missing, "Missing", revision(1), at())
        .unwrap_err();
    require_failure(
        &error,
        "workspace.rename",
        Kind::NotFound,
        "workspace.not_found",
    );
    let error = commands.archive(missing, revision(1), at()).unwrap_err();
    require_failure(
        &error,
        "workspace.archive",
        Kind::NotFound,
        "workspace.not_found",
    );
    let error = commands.restore(missing, revision(1), at()).unwrap_err();
    require_failure(
        &error,
        "workspace.restore",
        Kind::NotFound,
        "workspace.not_found",
    );
    assert!(commands.forget(missing, revision(1)).unwrap().is_none());
    assert!(published.events.borrow().is_empty());
}

#[test]
fn wa06_domain_refusals_preserve_state_and_events() {
    let store = Store::new();
    let published = Recording::default();
    let commands = command::Service::new(&store, &published);
    let workspace = id("01900000-0000-7000-8000-000000000001");
    commands
        .register(workspace, "Atelier", "/tmp/atelier", at())
        .unwrap();
    let error = commands.forget(workspace, revision(1)).unwrap_err();
    require_failure(
        &error,
        "workspace.forget",
        Kind::Conflict,
        "workspace.active_forget",
    );
    let error = commands
        .rename(workspace, "New", revision(9), later())
        .unwrap_err();
    require_failure(
        &error,
        "workspace.rename",
        Kind::Conflict,
        "workspace.conflict",
    );
    assert_eq!(published.events.borrow().len(), 1);
}

#[test]
fn wa07_store_failures_keep_operation_and_classification() {
    let commands = command::Service::new(Fault, command::Discard);
    let queries = query::Service::new(Fault);
    let workspace = id("01900000-0000-7000-8000-000000000001");
    let error = commands
        .register(workspace, "Atelier", "/tmp/atelier", at())
        .unwrap_err();
    require_failure(
        &error,
        "workspace.register",
        Kind::Unavailable,
        "workspace.store_unavailable",
    );
    let error = commands.forget(workspace, revision(1)).unwrap_err();
    require_failure(
        &error,
        "workspace.forget",
        Kind::Unavailable,
        "workspace.store_unavailable",
    );
    let error = queries.read(workspace).unwrap_err();
    assert_eq!(error.to_string(), "workspace.read");
    assert_eq!(
        error.classification().unwrap().error_type,
        Some("workspace.store_unavailable")
    );
    let error = queries.list(ListFilter::All).unwrap_err();
    assert_eq!(error.to_string(), "workspace.list");
    assert_eq!(
        error.classification().unwrap().error_type,
        Some("workspace.store_unavailable")
    );
}

#[test]
fn wa08_publisher_observes_committed_state() {
    let store = Store::new();
    let workspace = id("01900000-0000-7000-8000-000000000001");
    let published = Recording {
        observe: Some(Box::new({
            let store = &store;
            move || query::Store::read(store, workspace).unwrap()
        })),
        ..Recording::default()
    };
    let commands = command::Service::new(&store, &published);
    commands
        .register(workspace, "Atelier", "/tmp/atelier", at())
        .unwrap();
    commands
        .rename(workspace, "Atelier North", revision(1), later())
        .unwrap();
    let observed: Vec<_> = published
        .observed
        .borrow()
        .iter()
        .map(|value| value.as_ref().map(Workspace::revision))
        .collect();
    assert_eq!(observed, vec![Some(1), Some(2)]);
}
