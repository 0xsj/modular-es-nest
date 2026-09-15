use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::*;
use crate::shared::errors::Classified;

const WORKSPACE: &str = "01900000-0000-7000-8000-000000000001";

fn id() -> Id {
    Id::parse(WORKSPACE).unwrap()
}

fn at() -> SystemTime {
    UNIX_EPOCH + Duration::from_millis(1_700_000_000_000)
}

fn later() -> SystemTime {
    UNIX_EPOCH + Duration::from_millis(1_700_000_005_000)
}

fn revision(n: u64) -> Expected {
    Expected::revision(n).unwrap()
}

fn registered() -> Workspace {
    register(id(), "Atelier", "/tmp/atelier", at())
        .unwrap()
        .workspace
}

fn archived() -> Workspace {
    archive(&registered(), revision(1), later())
        .unwrap()
        .workspace()
        .clone()
}

fn require_failure(err: Failure, kind: Kind, error_type: &str, secrets: &[&str]) {
    let classification = err.classification().expect("classified");
    assert_eq!(classification.kind, kind, "{err}");
    assert_eq!(classification.error_type, Some(error_type), "{err}");
    let message = err.to_string();
    for secret in secrets.iter().filter(|s| !s.is_empty()) {
        assert!(!message.contains(secret), "message echoes input: {message}");
        if let Some(fields) = classification.fields {
            assert!(fields.values().all(|v| !v.contains(secret)));
        }
    }
}

#[test]
fn wd01_names() {
    let long = "é".repeat(120);
    for name in ["Atelier", "My project", "Atelier ✨", long.as_str()] {
        let result = register(id(), name, "/tmp/atelier", at()).unwrap();
        assert_eq!(result.workspace.name(), name);
    }
    let too_long = "é".repeat(121);
    for name in [
        "",
        too_long.as_str(),
        " Atelier",
        "Atelier ",
        "Ate\tlier",
        "Ate\u{7}lier",
    ] {
        let err = register(id(), name, "/tmp/atelier", at()).unwrap_err();
        require_failure(err, Kind::Invalid, "workspace.invalid_name", &[name.trim()]);
    }
}

#[test]
fn wd02_locations() {
    for location in ["/tmp/atelier", r"C:\Users\me", "D:/work", r"\\server\share"] {
        let result = register(id(), "Atelier", location, at()).unwrap();
        assert_eq!(result.workspace.location(), location);
    }
    for location in ["", "relative/path", "./here", "tmp", "/tmp/\0bad"] {
        let err = register(id(), "Atelier", location, at()).unwrap_err();
        require_failure(
            err,
            Kind::Invalid,
            "workspace.invalid_location",
            &[location],
        );
    }
}

#[test]
fn wd03_timestamps() {
    let precise = UNIX_EPOCH + Duration::from_nanos(1_700_000_000_123_456_789);
    let result = register(id(), "Atelier", "/tmp/atelier", precise).unwrap();
    assert_eq!(
        result.workspace.created_at(),
        UNIX_EPOCH + Duration::from_millis(1_700_000_000_123)
    );
    let before_epoch = UNIX_EPOCH - Duration::from_secs(1);
    let err = register(id(), "Atelier", "/tmp/atelier", before_epoch).unwrap_err();
    require_failure(err, Kind::Invalid, "workspace.invalid_time", &["Atelier"]);
}

#[test]
fn wd04_register() {
    let result = register(id(), "Atelier", "/tmp/atelier", at()).unwrap();
    let w = &result.workspace;
    assert_eq!(w.id(), id());
    assert_eq!(w.status(), Status::Active);
    assert_eq!(w.revision(), 1);
    assert_eq!(w.created_at(), at());
    assert_eq!(w.updated_at(), at());
    let event = &result.event;
    assert_eq!(event.name, REGISTERED_EVENT);
    assert_eq!(event.workspace, id());
    assert_eq!(event.revision, 1);
    assert_eq!(event.title, "Atelier");
    assert_eq!(event.location, "/tmp/atelier");
    assert_eq!(event.status, Status::Active);
}

#[test]
fn wd05_rename() {
    let current = registered();
    let same = rename(&current, "Atelier", revision(1), later()).unwrap();
    assert!(!same.is_changed());
    assert_eq!(same.event(), None);
    assert_eq!(same.workspace(), &current);
    let changed = rename(&current, "Studio", revision(1), later()).unwrap();
    assert!(changed.is_changed());
    assert_eq!(changed.workspace().revision(), 2);
    assert_eq!(changed.workspace().name(), "Studio");
    assert_eq!(changed.workspace().updated_at(), later());
    assert_eq!(changed.workspace().created_at(), at());
    let event = changed.event().unwrap();
    assert_eq!(event.name, RENAMED_EVENT);
    assert_eq!(event.title, "Studio");
    assert_eq!(event.revision, 2);
    let err = rename(&current, " bad", revision(1), later()).unwrap_err();
    require_failure(err, Kind::Invalid, "workspace.invalid_name", &["bad"]);
    let err = rename(&current, "Studio", revision(2), later()).unwrap_err();
    require_failure(
        err,
        Kind::Conflict,
        "workspace.conflict",
        &["Studio", "/tmp/atelier"],
    );
    let err = rename(&current, "Studio", Expected::absent(), later()).unwrap_err();
    require_failure(err, Kind::Conflict, "workspace.conflict", &["Studio"]);
    assert_eq!(current.name(), "Atelier");
    assert_eq!(current.revision(), 1);
}

#[test]
fn wd06_archive() {
    let current = registered();
    let outcome = archive(&current, revision(1), later()).unwrap();
    assert!(outcome.is_changed());
    assert_eq!(outcome.workspace().status(), Status::Archived);
    assert_eq!(outcome.workspace().revision(), 2);
    let event = outcome.event().unwrap();
    assert_eq!(event.name, ARCHIVED_EVENT);
    assert_eq!(event.status, Status::Archived);
    let again = archive(outcome.workspace(), revision(2), later()).unwrap();
    assert!(!again.is_changed());
    assert_eq!(again.event(), None);
    let err = archive(&current, revision(9), later()).unwrap_err();
    require_failure(err, Kind::Conflict, "workspace.conflict", &[]);
}

#[test]
fn wd07_restore() {
    let current = archived();
    let outcome = restore(&current, revision(2), later()).unwrap();
    assert!(outcome.is_changed());
    assert_eq!(outcome.workspace().status(), Status::Active);
    assert_eq!(outcome.workspace().revision(), 3);
    let event = outcome.event().unwrap();
    assert_eq!(event.name, RESTORED_EVENT);
    assert_eq!(event.status, Status::Active);
    let same = restore(outcome.workspace(), revision(3), later()).unwrap();
    assert!(!same.is_changed());
    assert_eq!(same.event(), None);
}

#[test]
fn wd08_forget() {
    let current = archived();
    let outcome = forget(&current, revision(2)).unwrap();
    assert_eq!(outcome.revision, 3);
    assert_eq!(outcome.event.name, FORGOTTEN_EVENT);
    assert_eq!(outcome.event.status, Status::Archived);
    assert_eq!(outcome.event.revision, 3);
    let err = forget(&registered(), revision(1)).unwrap_err();
    require_failure(
        err,
        Kind::Conflict,
        "workspace.active_forget",
        &["Atelier", "/tmp/atelier"],
    );
    let err = forget(&current, revision(1)).unwrap_err();
    require_failure(err, Kind::Conflict, "workspace.conflict", &[]);
}

#[test]
fn wd09_revision_exhausted() {
    let max_active = Workspace::rebuild(
        id(),
        "Atelier",
        "/tmp/atelier",
        Status::Active,
        u64::MAX,
        at(),
        at(),
    )
    .unwrap();
    let max_archived = Workspace::rebuild(
        id(),
        "Atelier",
        "/tmp/atelier",
        Status::Archived,
        u64::MAX,
        at(),
        at(),
    )
    .unwrap();
    let last = revision(u64::MAX);
    let err = rename(&max_active, "Studio", last, later()).unwrap_err();
    require_failure(err, Kind::Conflict, "workspace.revision_exhausted", &[]);
    let err = archive(&max_active, last, later()).unwrap_err();
    require_failure(err, Kind::Conflict, "workspace.revision_exhausted", &[]);
    let err = restore(&max_archived, last, later()).unwrap_err();
    require_failure(err, Kind::Conflict, "workspace.revision_exhausted", &[]);
    let err = forget(&max_archived, last).unwrap_err();
    require_failure(err, Kind::Conflict, "workspace.revision_exhausted", &[]);
    let same = rename(&max_active, "Atelier", last, later()).unwrap();
    assert!(!same.is_changed());
}

#[test]
fn wd10_rebuild() {
    for status in [Status::Active, Status::Archived] {
        let w =
            Workspace::rebuild(id(), "Atelier", "/tmp/atelier", status, 5, at(), later()).unwrap();
        assert_eq!(w.status(), status);
        assert_eq!(w.revision(), 5);
        assert_eq!(w.created_at(), at());
        assert_eq!(w.updated_at(), later());
    }
    let cases: Vec<(Result<Workspace, Failure>, &str)> = vec![
        (
            Workspace::rebuild(
                id(),
                "Atelier",
                "/tmp/atelier",
                Status::Active,
                0,
                at(),
                at(),
            ),
            "workspace.invalid_revision",
        ),
        (
            Workspace::rebuild(id(), "", "/tmp/atelier", Status::Active, 1, at(), at()),
            "workspace.invalid_name",
        ),
        (
            Workspace::rebuild(id(), "Atelier", "relative", Status::Active, 1, at(), at()),
            "workspace.invalid_location",
        ),
        (
            Workspace::rebuild(
                id(),
                "Atelier",
                "/tmp/atelier",
                Status::Active,
                1,
                UNIX_EPOCH - Duration::from_secs(1),
                at(),
            ),
            "workspace.invalid_time",
        ),
    ];
    for (result, error_type) in cases {
        require_failure(
            result.unwrap_err(),
            Kind::Invalid,
            error_type,
            &["Atelier", "/tmp/atelier"],
        );
    }
}
