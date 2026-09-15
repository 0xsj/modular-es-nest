//! Reusable logical scenario suite (memory CONTRACT.md, M01–M12) and
//! deterministic fault wrappers for preference store adapters. Compiled only
//! for tests; a persistent adapter reruns these functions unchanged.
use std::sync::Barrier;
use std::thread;

use crate::domains::preferences::app::{command, command::Store as _, query, query::Store as _};
use crate::domains::preferences::domain::{
    Entry, Expected, Key, RemoveOutcome, ReplaceOutcome, Scope, Value, CHANGED_EVENT, REMOVED_EVENT,
};
use crate::shared::errors::{Classified, Failure, Kind};
use crate::shared::id::Id;

/// The union of the two application ports one adapter satisfies.
pub(crate) trait Store: command::Store + query::Store {}

impl<S: command::Store + query::Store> Store for S {}

/// The failure `FailBefore` reports.
pub(crate) fn unavailable() -> Failure {
    Failure::new(Kind::Unavailable, "preference store unavailable")
        .with_type("preferences.store_unavailable")
}

/// The failure `LoseAcknowledgement` reports after a committed write.
pub(crate) fn unacknowledged() -> Failure {
    Failure::new(Kind::Timeout, "preference store did not acknowledge")
        .with_type("preferences.store_unacknowledged")
}

/// Refuses every operation before touching the inner store.
pub(crate) struct FailBefore<S, F> {
    inner: S,
    failure: F,
}

impl<S, F: Fn() -> Failure> FailBefore<S, F> {
    pub(crate) fn new(inner: S, failure: F) -> Self {
        Self { inner, failure }
    }

    pub(crate) fn inner(&self) -> &S {
        &self.inner
    }
}

impl<S: Store, F: Fn() -> Failure> query::Store for FailBefore<S, F> {
    fn read(&self, _: Scope, _: &Key) -> Result<Option<Entry>, Failure> {
        Err((self.failure)())
    }

    fn list(&self, _: Scope) -> Result<Vec<Entry>, Failure> {
        Err((self.failure)())
    }
}

impl<S: Store, F: Fn() -> Failure> command::Store for FailBefore<S, F> {
    fn replace(&self, _: Scope, _: &Key, _: Value, _: Expected) -> Result<ReplaceOutcome, Failure> {
        Err((self.failure)())
    }

    fn remove(&self, _: Scope, _: &Key, _: Expected) -> Result<RemoveOutcome, Failure> {
        Err((self.failure)())
    }
}

/// Performs writes on the inner store and reports the failure instead of the
/// result whenever the write changed state. Reads pass through.
pub(crate) struct LoseAcknowledgement<S, F> {
    inner: S,
    failure: F,
}

impl<S, F: Fn() -> Failure> LoseAcknowledgement<S, F> {
    pub(crate) fn new(inner: S, failure: F) -> Self {
        Self { inner, failure }
    }

    pub(crate) fn inner(&self) -> &S {
        &self.inner
    }
}

impl<S: Store, F: Fn() -> Failure> query::Store for LoseAcknowledgement<S, F> {
    fn read(&self, scope: Scope, key: &Key) -> Result<Option<Entry>, Failure> {
        self.inner.read(scope, key)
    }

    fn list(&self, scope: Scope) -> Result<Vec<Entry>, Failure> {
        self.inner.list(scope)
    }
}

impl<S: Store, F: Fn() -> Failure> command::Store for LoseAcknowledgement<S, F> {
    fn replace(
        &self,
        scope: Scope,
        key: &Key,
        value: Value,
        expected: Expected,
    ) -> Result<ReplaceOutcome, Failure> {
        let outcome = self.inner.replace(scope, key, value, expected)?;
        if outcome.is_changed() {
            return Err((self.failure)());
        }
        Ok(outcome)
    }

    fn remove(
        &self,
        scope: Scope,
        key: &Key,
        expected: Expected,
    ) -> Result<RemoveOutcome, Failure> {
        let outcome = self.inner.remove(scope, key, expected)?;
        if outcome.is_removed() {
            return Err((self.failure)());
        }
        Ok(outcome)
    }
}

const FIRST_WORKSPACE: &str = "01900000-0000-7000-8000-000000000001";
const SECOND_WORKSPACE: &str = "01900000-0000-7000-8000-000000000002";

fn workspace(text: &str) -> Scope {
    Scope::for_workspace(Id::parse(text).unwrap())
}

fn key(text: &str) -> Key {
    Key::new(text).unwrap()
}

fn text(value: &str) -> Value {
    Value::text(value).unwrap()
}

fn revision(value: u64) -> Expected {
    Expected::revision(value).unwrap()
}

fn create<S: Store>(store: &S, scope: Scope, key: &Key, value: Value) -> ReplaceOutcome {
    let outcome = store
        .replace(scope, key, value, Expected::absent())
        .unwrap_or_else(|err| panic!("create {key}: {err}"));
    assert!(outcome.is_changed(), "create {key}");
    assert_eq!(outcome.entry().revision(), 1, "create {key}");
    outcome
}

fn read<S: Store>(store: &S, scope: Scope, key: &Key) -> Option<Entry> {
    store
        .read(scope, key)
        .unwrap_or_else(|err| panic!("read {key}: {err}"))
}

fn list<S: Store>(store: &S, scope: Scope) -> Vec<Entry> {
    store
        .list(scope)
        .unwrap_or_else(|err| panic!("list {scope}: {err}"))
}

fn require_conflict(err: Failure) {
    let classification = err.classification().expect("classified");
    assert_eq!(classification.kind, Kind::Conflict, "{err}");
    assert_eq!(
        classification.error_type,
        Some("preferences.conflict"),
        "{err}"
    );
}

fn require_failure(err: &Failure, kind: Kind, error_type: &str) {
    let classification = err.classification().expect("classified");
    assert_eq!(classification.kind, kind, "{err}");
    assert_eq!(classification.error_type, Some(error_type), "{err}");
}

pub(crate) fn m01_fresh_is_empty<S: Store>(open: impl Fn() -> S) {
    let store = open();
    let key = key("editor.theme");
    for scope in [Scope::global(), workspace(FIRST_WORKSPACE)] {
        assert!(
            read(&store, scope, &key).is_none(),
            "fresh store found {key} in {scope}"
        );
        assert!(list(&store, scope).is_empty(), "fresh store listed {scope}");
    }
}

pub(crate) fn m02_create_then_read<S: Store>(open: impl Fn() -> S) {
    let store = open();
    let key = key("editor.theme");
    let outcome = create(&store, Scope::global(), &key, text("dark"));
    assert_eq!(outcome.event().unwrap().name, CHANGED_EVENT);
    assert_eq!(
        read(&store, Scope::global(), &key).as_ref(),
        Some(outcome.entry())
    );
    assert_eq!(list(&store, Scope::global()), vec![outcome.entry().clone()]);
}

pub(crate) fn m03_duplicate_create_and_equal_replace<S: Store>(open: impl Fn() -> S) {
    let store = open();
    let key = key("editor.theme");
    create(&store, Scope::global(), &key, text("dark"));
    let err = store
        .replace(Scope::global(), &key, text("light"), Expected::absent())
        .unwrap_err();
    require_conflict(err);
    let outcome = store
        .replace(Scope::global(), &key, text("dark"), revision(1))
        .unwrap();
    assert!(!outcome.is_changed());
    assert_eq!(outcome.event(), None);
    let entry = read(&store, Scope::global(), &key).expect("present");
    assert_eq!(entry.revision(), 1);
    assert_eq!(entry.value(), &text("dark"));
}

pub(crate) fn m04_revision_conflicts<S: Store>(open: impl Fn() -> S) {
    let store = open();
    let key = key("editor.theme");
    create(&store, Scope::global(), &key, text("dark"));
    let err = store
        .replace(Scope::global(), &key, text("light"), revision(2))
        .unwrap_err();
    require_conflict(err);
    let err = store
        .remove(Scope::global(), &key, revision(2))
        .unwrap_err();
    require_conflict(err);
    let entry = read(&store, Scope::global(), &key).expect("present");
    assert_eq!(entry.revision(), 1);
    assert_eq!(entry.value(), &text("dark"));
}

pub(crate) fn m05_replacement<S: Store>(open: impl Fn() -> S) {
    let store = open();
    let key = key("editor.theme");
    create(&store, Scope::global(), &key, text("dark"));
    let second = store
        .replace(Scope::global(), &key, text("light"), revision(1))
        .unwrap();
    assert!(second.is_changed());
    assert_eq!(second.entry().revision(), 2);
    assert_eq!(second.event().unwrap().value, Some(text("light")));
    let entry = read(&store, Scope::global(), &key).expect("present");
    assert_eq!(entry.revision(), 2);
    assert_eq!(entry.value(), &text("light"));
    let third = store
        .replace(Scope::global(), &key, Value::integer(1), revision(2))
        .unwrap();
    assert_eq!(third.entry().revision(), 3);
    let entry = read(&store, Scope::global(), &key).expect("present");
    assert_eq!(entry.revision(), 3);
    assert_eq!(entry.value(), &Value::integer(1));
}

pub(crate) fn m06_remove_then_recreate<S: Store>(open: impl Fn() -> S) {
    let store = open();
    let key = key("editor.theme");
    create(&store, Scope::global(), &key, text("dark"));
    store
        .replace(Scope::global(), &key, text("light"), revision(1))
        .unwrap();
    let removed = store.remove(Scope::global(), &key, revision(2)).unwrap();
    let RemoveOutcome::Removed {
        revision: rev,
        event,
    } = removed
    else {
        panic!("expected removal");
    };
    assert_eq!(rev, 3);
    assert_eq!(event.name, REMOVED_EVENT);
    assert!(read(&store, Scope::global(), &key).is_none());
    assert!(list(&store, Scope::global()).is_empty());
    let again = store
        .remove(Scope::global(), &key, Expected::absent())
        .unwrap();
    assert_eq!(again, RemoveOutcome::Absent);
    create(&store, Scope::global(), &key, text("dark"));
}

pub(crate) fn m07_deterministic_ordering<S: Store>(open: impl Fn() -> S) {
    let store = open();
    for name in ["z.last", "m.mid", "a-b", "a.b", "a_b", "a0", "ab"] {
        create(&store, Scope::global(), &key(name), text(name));
    }
    let want = ["a-b", "a.b", "a0", "a_b", "ab", "m.mid", "z.last"];
    for _ in 0..2 {
        let names: Vec<_> = list(&store, Scope::global())
            .iter()
            .map(|entry| entry.key().as_str().to_owned())
            .collect();
        assert_eq!(names, want);
    }
}

pub(crate) fn m08_scope_isolation<S: Store>(open: impl Fn() -> S) {
    let store = open();
    let key = key("editor.theme");
    let (global, first, second) = (
        Scope::global(),
        workspace(FIRST_WORKSPACE),
        workspace(SECOND_WORKSPACE),
    );
    create(&store, global, &key, text("global"));
    create(&store, first, &key, text("first"));
    create(&store, second, &key, text("second"));
    for (scope, want) in [(global, "global"), (first, "first"), (second, "second")] {
        let entry = read(&store, scope, &key).unwrap_or_else(|| panic!("scope {scope}"));
        assert_eq!(entry.value(), &text(want));
        let listed = list(&store, scope);
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].scope(), scope);
    }
    store.remove(first, &key, revision(1)).unwrap();
    assert!(read(&store, first, &key).is_none());
    assert!(read(&store, global, &key).is_some());
    assert!(read(&store, second, &key).is_some());
}

pub(crate) fn m09_independent_instances<S: Store>(open: impl Fn() -> S) {
    let (first, second) = (open(), open());
    let key = key("editor.theme");
    create(&first, Scope::global(), &key, text("dark"));
    assert!(read(&second, Scope::global(), &key).is_none());
    assert!(list(&second, Scope::global()).is_empty());
    assert!(list(&open(), Scope::global()).is_empty());
}

pub(crate) fn m10_output_isolation<S: Store>(open: impl Fn() -> S) {
    let store = open();
    let (a, z) = (key("a.first"), key("z.last"));
    create(&store, Scope::global(), &z, text("z"));
    create(&store, Scope::global(), &a, text("a"));
    assert_eq!(
        read(&store, Scope::global(), &a),
        read(&store, Scope::global(), &a)
    );
    let mut original = list(&store, Scope::global());
    let snapshot = original.clone();
    original.reverse();
    original[0] = Entry::restore(Scope::global(), a, Value::integer(9), 42).unwrap();
    assert_eq!(list(&store, Scope::global()), snapshot);
}

pub(crate) fn m11_concurrent_conditional_writes<S: Store + Sync>(open: impl Fn() -> S) {
    const CONTENDERS: usize = 8;
    let store = open();
    let key = key("editor.theme");

    let creates = race(CONTENDERS, |_| {
        store
            .replace(Scope::global(), &key, text("dark"), Expected::absent())
            .map(|_| ())
    });
    assert_eq!((creates.successes, creates.conflicts), (1, CONTENDERS - 1));

    let replaces = race(CONTENDERS, |i| {
        store
            .replace(Scope::global(), &key, Value::integer(i as i64), revision(1))
            .map(|_| ())
    });
    assert_eq!(
        (replaces.successes, replaces.conflicts),
        (1, CONTENDERS - 1)
    );
    let entry = read(&store, Scope::global(), &key).expect("present");
    assert_eq!(entry.revision(), 2);
    let winner = replaces.winner.expect("one winner");
    assert_eq!(entry.value(), &Value::integer(winner as i64));

    let distinct = race(CONTENDERS, |i| {
        let name = format!("k{}", (b'a' + i as u8) as char);
        store
            .replace(
                Scope::global(),
                &Key::new(&name).unwrap(),
                Value::integer(i as i64),
                Expected::absent(),
            )
            .map(|_| ())
    });
    assert_eq!((distinct.successes, distinct.conflicts), (CONTENDERS, 0));
    assert_eq!(list(&store, Scope::global()).len(), CONTENDERS + 1);
}

struct Tally {
    successes: usize,
    conflicts: usize,
    winner: Option<usize>,
}

fn race(n: usize, attempt: impl Fn(usize) -> Result<(), Failure> + Sync) -> Tally {
    let barrier = Barrier::new(n);
    let results: Vec<Result<(), Failure>> = thread::scope(|scope| {
        let handles: Vec<_> = (0..n)
            .map(|i| {
                let barrier = &barrier;
                let attempt = &attempt;
                scope.spawn(move || {
                    barrier.wait();
                    attempt(i)
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().expect("contender panicked"))
            .collect()
    });
    let mut tally = Tally {
        successes: 0,
        conflicts: 0,
        winner: None,
    };
    for (i, result) in results.into_iter().enumerate() {
        match result {
            Ok(()) => {
                tally.successes += 1;
                tally.winner = Some(i);
            }
            Err(err) if err.kind() == Kind::Conflict => tally.conflicts += 1,
            Err(err) => panic!("unexpected failure: {err}"),
        }
    }
    tally
}

pub(crate) fn m12_fault_wrappers<S: Store>(open: impl Fn() -> S) {
    let key = key("editor.theme");

    let failing = FailBefore::new(open(), unavailable);
    let err = failing
        .replace(Scope::global(), &key, text("dark"), Expected::absent())
        .unwrap_err();
    require_failure(&err, Kind::Unavailable, "preferences.store_unavailable");
    assert!(read(failing.inner(), Scope::global(), &key).is_none());

    let lossy = LoseAcknowledgement::new(open(), unacknowledged);
    let err = lossy
        .replace(Scope::global(), &key, text("dark"), Expected::absent())
        .unwrap_err();
    require_failure(&err, Kind::Timeout, "preferences.store_unacknowledged");
    let entry = read(&lossy, Scope::global(), &key).expect("committed behind lost acknowledgement");
    assert_eq!(entry.revision(), 1);
    assert_eq!(entry.value(), &text("dark"));
    let err = lossy
        .replace(Scope::global(), &key, text("light"), revision(1))
        .unwrap_err();
    require_failure(&err, Kind::Timeout, "preferences.store_unacknowledged");
    let entry = read(lossy.inner(), Scope::global(), &key).expect("retry committed");
    assert_eq!(entry.revision(), 2);
    assert_eq!(entry.value(), &text("light"));
    let unchanged = lossy
        .replace(Scope::global(), &key, text("light"), revision(2))
        .unwrap();
    assert!(!unchanged.is_changed());
}
