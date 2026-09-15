use super::*;
use crate::shared::errors::Classified;

const FIRST_WORKSPACE: &str = "01900000-0000-7000-8000-000000000001";
const SECOND_WORKSPACE: &str = "01900000-0000-7000-8000-000000000002";

fn id(text: &str) -> Id {
    Id::parse(text).unwrap()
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

fn entry(scope: Scope, key: &Key, value: Value, revision: u64) -> Entry {
    Entry::restore(scope, key.clone(), value, revision).unwrap()
}

/// P15: every refusal carries a shared kind and type and echoes no input.
fn require_failure(err: Failure, kind: Kind, error_type: &str, secrets: &[&str]) {
    let classification = err.classification().expect("classified failure");
    assert_eq!(classification.kind, kind, "{err}");
    assert_eq!(classification.error_type, Some(error_type), "{err}");
    let message = err.to_string();
    for secret in secrets.iter().filter(|s| !s.is_empty()) {
        assert!(!message.contains(secret), "message echoes input: {message}");
        if let Some(fields) = classification.fields {
            assert!(
                fields.values().all(|v| !v.contains(secret)),
                "field echoes input"
            );
        }
    }
}

#[test]
fn p01_scopes() {
    let global = Scope::global();
    assert_eq!(global.to_string(), "global");
    assert_eq!(global.workspace_id(), None);
    let first = Scope::for_workspace(id(FIRST_WORKSPACE));
    assert_eq!(first.to_string(), format!("workspace:{FIRST_WORKSPACE}"));
    assert_eq!(first.workspace_id(), Some(id(FIRST_WORKSPACE)));
    let again = Scope::for_workspace(id(FIRST_WORKSPACE));
    let second = Scope::for_workspace(id(SECOND_WORKSPACE));
    assert_eq!(first, again);
    assert_ne!(first, second);
    assert_ne!(first, global);
}

#[test]
fn p02_keys() {
    let longest = format!("a{}", "z".repeat(127));
    for accepted in ["a", "editor.theme", "a-b_c.d9", longest.as_str()] {
        let key = Key::new(accepted).unwrap();
        assert_eq!(key.as_str(), accepted);
        assert_eq!(key.to_string(), accepted);
    }
    let too_long = format!("{longest}z");
    let refused = [
        "",
        too_long.as_str(),
        "A",
        "1a",
        " a",
        "a ",
        "a/b",
        "é",
        "Editor.Theme",
    ];
    for input in refused {
        let err = Key::new(input).unwrap_err();
        require_failure(err, Kind::Invalid, "preferences.invalid_key", &[input]);
    }
}

#[test]
fn p03_values() {
    let empty = text("");
    assert_eq!(empty.kind(), ValueKind::Text);
    assert_eq!(empty.as_text(), Some(""));
    let limit = "x".repeat(4096);
    assert!(Value::text(limit.clone()).is_ok());
    let err = Value::text(format!("{limit}x")).unwrap_err();
    require_failure(err, Kind::Invalid, "preferences.invalid_value", &["xxxx"]);

    let flag = Value::boolean(true);
    assert_eq!(flag.kind(), ValueKind::Bool);
    assert_eq!(flag.as_bool(), Some(true));
    for n in [i64::MIN, i64::MAX] {
        let value = Value::integer(n);
        assert_eq!(value.kind(), ValueKind::Int);
        assert_eq!(value.as_int(), Some(n));
    }
    assert_eq!(flag.as_text(), None);
    assert_eq!(flag.as_int(), None);
    assert_eq!(Value::integer(1).as_bool(), None);

    let one = text("1");
    assert_ne!(one, Value::integer(1));
    assert_ne!(Value::integer(1), Value::boolean(true));
    assert_ne!(one, Value::boolean(true));
    assert_eq!(one, text("1"));
    assert_eq!(Value::integer(1), Value::integer(1));
    assert_ne!(one, text("2"));
}

#[test]
fn p04_expected() {
    let absent = Expected::absent();
    assert!(absent.is_absent());
    assert_eq!(absent.revision_number(), None);
    let one = revision(1);
    assert!(!one.is_absent());
    assert_eq!(one.revision_number(), Some(1));
    let err = Expected::revision(0).unwrap_err();
    require_failure(err, Kind::Invalid, "preferences.invalid_revision", &[]);
}

#[test]
fn p05_restore_entry() {
    let scope = Scope::global();
    let key = key("editor.theme");
    let restored = entry(scope, &key, text("dark"), 5);
    assert_eq!(restored.scope(), scope);
    assert_eq!(restored.key(), &key);
    assert_eq!(restored.value(), &text("dark"));
    assert_eq!(restored.revision(), 5);
    let err = Entry::restore(scope, key, text("dark"), 0).unwrap_err();
    require_failure(
        err,
        Kind::Invalid,
        "preferences.invalid_revision",
        &["dark"],
    );
}

#[test]
fn p06_create() {
    let scope = Scope::global();
    let key = key("editor.theme");
    let outcome = decide_replace(None, scope, &key, text("dark"), Expected::absent()).unwrap();
    assert!(outcome.is_changed());
    let entry = outcome.entry();
    assert_eq!(entry.revision(), 1);
    assert_eq!(entry.value(), &text("dark"));
    assert_eq!(entry.scope(), scope);
    assert_eq!(entry.key(), &key);
    let event = outcome.event().expect("changed event");
    assert_eq!(event.name, CHANGED_EVENT);
    assert_eq!(event.revision, 1);
    assert_eq!(event.scope, scope);
    assert_eq!(event.key, key);
    assert_eq!(event.value, Some(text("dark")));

    let err = decide_replace(None, scope, &key, text("dark"), revision(1)).unwrap_err();
    require_failure(
        err,
        Kind::Conflict,
        "preferences.conflict",
        &["editor.theme", "dark"],
    );
}

#[test]
fn p07_replace_conflicts() {
    let scope = Scope::global();
    let key = key("editor.theme");
    let current = entry(scope, &key, text("dark"), 3);
    for expected in [Expected::absent(), revision(2), revision(4)] {
        let err = decide_replace(Some(&current), scope, &key, text("light"), expected).unwrap_err();
        require_failure(
            err,
            Kind::Conflict,
            "preferences.conflict",
            &["editor.theme", "light"],
        );
    }
    assert_eq!(current.revision(), 3);
}

#[test]
fn p08_replace_unchanged() {
    let scope = Scope::global();
    let key = key("editor.theme");
    let current = entry(scope, &key, text("dark"), 3);
    let outcome = decide_replace(Some(&current), scope, &key, text("dark"), revision(3)).unwrap();
    assert!(!outcome.is_changed());
    assert_eq!(outcome.event(), None);
    assert_eq!(outcome.entry(), &current);
    assert_eq!(outcome.entry().revision(), 3);
}

#[test]
fn p09_replace_changed() {
    let scope = Scope::for_workspace(id(FIRST_WORKSPACE));
    let key = key("editor.theme");
    let current = entry(scope, &key, text("dark"), 3);
    let first = decide_replace(Some(&current), scope, &key, text("light"), revision(3)).unwrap();
    assert!(first.is_changed());
    assert_eq!(first.entry().revision(), 4);
    assert_eq!(first.entry().value(), &text("light"));
    let event = first.event().expect("changed event");
    assert_eq!(event.name, CHANGED_EVENT);
    assert_eq!(event.revision, 4);
    assert_eq!(event.value, Some(text("light")));
    assert_eq!(current.revision(), 3);
    assert_eq!(current.value(), &text("dark"));

    let next = first.entry().clone();
    let second = decide_replace(Some(&next), scope, &key, Value::integer(1), revision(4)).unwrap();
    assert_eq!(second.entry().revision(), 5);
    assert_eq!(second.entry().value().kind(), ValueKind::Int);
}

#[test]
fn p10_revision_exhausted() {
    let scope = Scope::global();
    let key = key("editor.theme");
    let current = entry(scope, &key, text("dark"), u64::MAX);
    let last = revision(u64::MAX);
    let err = decide_replace(Some(&current), scope, &key, text("light"), last).unwrap_err();
    require_failure(
        err,
        Kind::Conflict,
        "preferences.revision_exhausted",
        &["editor.theme", "light"],
    );
    let same = decide_replace(Some(&current), scope, &key, text("dark"), last).unwrap();
    assert!(!same.is_changed());
    assert_eq!(same.event(), None);
    let err = decide_remove(Some(&current), scope, &key, last).unwrap_err();
    require_failure(
        err,
        Kind::Conflict,
        "preferences.revision_exhausted",
        &["editor.theme"],
    );
    assert_eq!(current.revision(), u64::MAX);
}

#[test]
fn p11_remove_absent() {
    let scope = Scope::global();
    let key = key("editor.theme");
    for expected in [Expected::absent(), revision(7)] {
        let outcome = decide_remove(None, scope, &key, expected).unwrap();
        assert_eq!(outcome, RemoveOutcome::Absent);
        assert!(!outcome.is_removed());
    }
}

#[test]
fn p12_remove_present() {
    let scope = Scope::global();
    let key = key("editor.theme");
    let current = entry(scope, &key, text("dark"), 3);
    for expected in [Expected::absent(), revision(2)] {
        let err = decide_remove(Some(&current), scope, &key, expected).unwrap_err();
        require_failure(
            err,
            Kind::Conflict,
            "preferences.conflict",
            &["editor.theme", "dark"],
        );
    }
    let outcome = decide_remove(Some(&current), scope, &key, revision(3)).unwrap();
    assert!(outcome.is_removed());
    let RemoveOutcome::Removed { revision, event } = outcome else {
        panic!("expected removed outcome");
    };
    assert_eq!(revision, 4);
    assert_eq!(event.name, REMOVED_EVENT);
    assert_eq!(event.revision, 4);
    assert_eq!(event.scope, scope);
    assert_eq!(event.key, key);
    assert_eq!(event.value, None);
    assert_eq!(current.revision(), 3);
}

#[test]
fn p13_mismatched_current() {
    let scope = Scope::global();
    let other = Scope::for_workspace(id(FIRST_WORKSPACE));
    let key = key("editor.theme");
    let other_key = Key::new("editor.font").unwrap();
    let wrong_key = entry(scope, &other_key, text("dark"), 1);
    let wrong_scope = entry(other, &key, text("dark"), 1);
    for current in [wrong_key, wrong_scope] {
        let err =
            decide_replace(Some(&current), scope, &key, text("dark"), revision(1)).unwrap_err();
        require_failure(
            err,
            Kind::Invalid,
            "preferences.invalid_entry",
            &["editor", "dark"],
        );
        let err = decide_remove(Some(&current), scope, &key, revision(1)).unwrap_err();
        require_failure(
            err,
            Kind::Invalid,
            "preferences.invalid_entry",
            &["editor", "dark"],
        );
    }
}

#[test]
fn p14_validation_precedes_state() {
    // Invalid inputs cannot reach a decision: constructors refuse them first,
    // so a key or expected revision that would otherwise conflict never exists.
    let err = Key::new("Editor").unwrap_err();
    require_failure(err, Kind::Invalid, "preferences.invalid_key", &["Editor"]);
    let err = Expected::revision(0).unwrap_err();
    require_failure(err, Kind::Invalid, "preferences.invalid_revision", &[]);
    let err = Value::text("x".repeat(4097)).unwrap_err();
    require_failure(err, Kind::Invalid, "preferences.invalid_value", &["xxxx"]);
}
