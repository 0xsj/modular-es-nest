//! Reusable Workspace memory-adapter scenarios. A persistent adapter must
//! rerun these logical guarantees before adding storage-specific evidence.
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::super::app::{command, query};
use super::super::domain::{Expected, ListFilter, Status};
use crate::shared::errors::{Classified, Kind};
use crate::shared::id::Id;

pub(crate) trait Store: command::Store + query::Store {}
impl<T: command::Store + query::Store> Store for T {}

fn id(value: &str) -> Id {
    Id::parse(value).unwrap()
}
fn at(milliseconds: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_millis(milliseconds)
}
fn revision(value: u64) -> Expected {
    Expected::revision(value).unwrap()
}

pub(crate) fn wm01_fresh<S: Store>(open: impl Fn() -> S) {
    let store = open();
    let missing = id("01900000-0000-7000-8000-000000000001");
    assert!(query::Store::read(&store, missing).unwrap().is_none());
    assert!(query::Store::list(&store, ListFilter::All)
        .unwrap()
        .is_empty());
    assert!(query::Store::list(&store, ListFilter::ActiveOnly)
        .unwrap()
        .is_empty());
}

pub(crate) fn wm02_register_read_list<S: Store>(open: impl Fn() -> S) {
    let store = open();
    let workspace = id("01900000-0000-7000-8000-000000000001");
    let registered =
        command::Store::register(&store, workspace, "Atelier", "/tmp/atelier", at(100)).unwrap();
    assert_eq!(registered.workspace.revision(), 1);
    assert_eq!(
        query::Store::read(&store, workspace).unwrap(),
        Some(registered.workspace)
    );
    assert_eq!(
        query::Store::list(&store, ListFilter::ActiveOnly)
            .unwrap()
            .len(),
        1
    );
}

pub(crate) fn wm03_location_uniqueness_and_restore_collision<S: Store>(open: impl Fn() -> S) {
    let store = open();
    let first = id("01900000-0000-7000-8000-000000000001");
    let second = id("01900000-0000-7000-8000-000000000002");
    command::Store::register(&store, first, "One", "/tmp/shared", at(100)).unwrap();
    let error =
        command::Store::register(&store, second, "Two", "/tmp/shared", at(100)).unwrap_err();
    assert_eq!(error.classification().unwrap().kind, Kind::Conflict);
    assert_eq!(
        error.classification().unwrap().error_type,
        Some("workspace.location_taken")
    );
    command::Store::archive(&store, first, revision(1), at(200)).unwrap();
    command::Store::register(&store, second, "Two", "/tmp/shared", at(200)).unwrap();
    let error = command::Store::restore(&store, first, revision(2), at(300)).unwrap_err();
    assert_eq!(
        error.classification().unwrap().error_type,
        Some("workspace.location_taken")
    );
}

pub(crate) fn wm04_lifecycle_and_revision_conflict<S: Store>(open: impl Fn() -> S) {
    let store = open();
    let workspace = id("01900000-0000-7000-8000-000000000001");
    command::Store::register(&store, workspace, "Atelier", "/tmp/atelier", at(100)).unwrap();
    let error =
        command::Store::rename(&store, workspace, "North", revision(9), at(200)).unwrap_err();
    assert_eq!(
        error.classification().unwrap().error_type,
        Some("workspace.conflict")
    );
    let archived = command::Store::archive(&store, workspace, revision(1), at(200))
        .unwrap()
        .unwrap();
    assert_eq!(archived.workspace().status(), Status::Archived);
    let unchanged = command::Store::archive(&store, workspace, revision(2), at(300))
        .unwrap()
        .unwrap();
    assert!(!unchanged.is_changed());
    let restored = command::Store::restore(&store, workspace, revision(2), at(300))
        .unwrap()
        .unwrap();
    assert!(restored.is_changed());
    assert_eq!(restored.workspace().revision(), 3);
}

pub(crate) fn wm05_absence_and_invalid_input<S: Store>(open: impl Fn() -> S) {
    let store = open();
    let missing = id("01900000-0000-7000-8000-000000000001");
    assert!(
        command::Store::rename(&store, missing, "Missing", revision(1), at(100))
            .unwrap()
            .is_none()
    );
    assert!(
        command::Store::archive(&store, missing, revision(1), at(100))
            .unwrap()
            .is_none()
    );
    assert!(
        command::Store::restore(&store, missing, revision(1), at(100))
            .unwrap()
            .is_none()
    );
    assert!(command::Store::forget(&store, missing, revision(1))
        .unwrap()
        .is_none());
    let bad = id("01900000-0000-7000-8000-000000000002");
    let error = command::Store::register(&store, bad, "Bad", "relative/path", at(100)).unwrap_err();
    assert_eq!(
        error.classification().unwrap().error_type,
        Some("workspace.invalid_location")
    );
    assert!(query::Store::read(&store, bad).unwrap().is_none());
}

pub(crate) fn wm06_deterministic_order_and_filters<S: Store>(open: impl Fn() -> S) {
    let store = open();
    let ids = [
        ("01900000-0000-7000-8000-000000000003", "Zulu", "/tmp/z"),
        ("01900000-0000-7000-8000-000000000001", "Alpha", "/tmp/a"),
        ("01900000-0000-7000-8000-000000000002", "Middle", "/tmp/m"),
    ];
    for (value, name, location) in ids {
        command::Store::register(&store, id(value), name, location, at(100)).unwrap();
    }
    command::Store::archive(
        &store,
        id("01900000-0000-7000-8000-000000000002"),
        revision(1),
        at(200),
    )
    .unwrap();
    let active = query::Store::list(&store, ListFilter::ActiveOnly).unwrap();
    assert_eq!(
        active
            .iter()
            .map(|w| w.id().to_string())
            .collect::<Vec<_>>(),
        vec![
            "01900000-0000-7000-8000-000000000001",
            "01900000-0000-7000-8000-000000000003",
        ]
    );
    let all = query::Store::list(&store, ListFilter::All).unwrap();
    assert_eq!(all.len(), 3);
}

pub(crate) fn wm07_independent_instances<S: Store>(open: impl Fn() -> S) {
    let first = open();
    let second = open();
    let workspace = id("01900000-0000-7000-8000-000000000001");
    command::Store::register(&first, workspace, "One", "/tmp/one", at(100)).unwrap();
    assert!(query::Store::read(&second, workspace).unwrap().is_none());
    assert!(query::Store::list(&second, ListFilter::All)
        .unwrap()
        .is_empty());
}

pub(crate) fn wm08_output_isolation<S: Store>(open: impl Fn() -> S) {
    let store = open();
    let first = id("01900000-0000-7000-8000-000000000001");
    let second = id("01900000-0000-7000-8000-000000000002");
    command::Store::register(&store, first, "One", "/tmp/one", at(100)).unwrap();
    command::Store::register(&store, second, "Two", "/tmp/two", at(100)).unwrap();
    let mut returned = query::Store::list(&store, ListFilter::All).unwrap();
    returned.reverse();
    let reread = query::Store::list(&store, ListFilter::All).unwrap();
    assert_eq!(reread[0].id(), first);
    assert_eq!(reread[1].id(), second);
}

pub(crate) fn wm09_concurrent_registers<S>(open: impl Fn() -> S)
where
    S: Store + Send + Sync + 'static,
{
    let store = Arc::new(open());
    let barrier = Arc::new(Barrier::new(8));
    let workspace = id("01900000-0000-7000-8000-000000000001");
    thread::scope(|scope| {
        let mut handles = Vec::new();
        for index in 0..8 {
            let store = Arc::clone(&store);
            let barrier = Arc::clone(&barrier);
            handles.push(scope.spawn(move || {
                barrier.wait();
                command::Store::register(
                    &store,
                    workspace,
                    "Atelier",
                    &format!("/tmp/{index}"),
                    at(100),
                )
            }));
        }
        let mut successes = 0;
        for handle in handles {
            if handle.join().unwrap().is_ok() {
                successes += 1;
            }
        }
        assert_eq!(successes, 1);
    });
}

pub(crate) fn wm10_concurrent_conditional_renames<S>(open: impl Fn() -> S)
where
    S: Store + Send + Sync + 'static,
{
    let store = Arc::new(open());
    let workspace = id("01900000-0000-7000-8000-000000000001");
    command::Store::register(&store, workspace, "Atelier", "/tmp/atelier", at(100)).unwrap();
    let barrier = Arc::new(Barrier::new(8));
    thread::scope(|scope| {
        let mut handles = Vec::new();
        for index in 0..8 {
            let store = Arc::clone(&store);
            let barrier = Arc::clone(&barrier);
            handles.push(scope.spawn(move || {
                barrier.wait();
                command::Store::rename(
                    &store,
                    workspace,
                    &format!("Atelier {index}"),
                    revision(1),
                    at(200),
                )
            }));
        }
        let mut changed = 0;
        for handle in handles {
            if handle.join().unwrap().is_ok() {
                changed += 1;
            }
        }
        assert_eq!(changed, 1);
    });
    assert_eq!(
        query::Store::read(&store, workspace)
            .unwrap()
            .unwrap()
            .revision(),
        2
    );
}
