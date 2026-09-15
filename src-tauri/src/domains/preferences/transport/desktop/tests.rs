use super::*;
use crate::domains::preferences::app::command::Discard;
use crate::domains::preferences::infra::contract::{
    unacknowledged, unavailable, FailBefore, LoseAcknowledgement, Store as PortStore,
};
use crate::domains::preferences::infra::memory::Store;

const WORKSPACE_ID: &str = "01900000-0000-7000-8000-000000000001";

const CREATE_FIXTURE: &str = r#"{"ok":true,"value":{"status":"changed","entry":{"scope":{"kind":"global"},"key":"editor.theme","value":{"kind":"text","text":"dark"},"revision":"1"},"event":{"name":"preference.changed","scope":{"kind":"global"},"key":"editor.theme","revision":"1","value":{"kind":"text","text":"dark"}}}}"#;

const CONFLICT_FIXTURE: &str = r#"{"ok":false,"failure":{"kind":"conflict","message":"preference revision conflict","type":"preferences.conflict","fields":{},"commit":"not_applied"}}"#;

type TestHandler<'a, S> = Handler<&'a S, Discard, &'a S>;

fn handler<S: PortStore>(store: &S) -> TestHandler<'_, S> {
    Handler::new(
        command::Service::new(store, Discard),
        query::Service::new(store),
    )
}

fn global() -> Scope {
    Scope {
        kind: SCOPE_GLOBAL.to_owned(),
        workspace_id: None,
    }
}

fn workspace(id: &str) -> Scope {
    Scope {
        kind: SCOPE_WORKSPACE.to_owned(),
        workspace_id: Some(id.to_owned()),
    }
}

fn text(value: &str) -> Value {
    Value {
        kind: VALUE_TEXT.to_owned(),
        text: Some(value.to_owned()),
        ..Value::default()
    }
}

fn int(value: &str) -> Value {
    Value {
        kind: VALUE_INT.to_owned(),
        int: Some(value.to_owned()),
        ..Value::default()
    }
}

fn boolean(value: bool) -> Value {
    Value {
        kind: VALUE_BOOL.to_owned(),
        bool: Some(value),
        ..Value::default()
    }
}

fn absent() -> Expected {
    Expected {
        kind: EXPECTED_ABSENT.to_owned(),
        revision: None,
    }
}

fn revision(value: &str) -> Expected {
    Expected {
        kind: EXPECTED_REVISION.to_owned(),
        revision: Some(value.to_owned()),
    }
}

fn replace<S: PortStore>(
    h: &TestHandler<'_, S>,
    key: &str,
    value: Value,
    expected: Expected,
) -> Outcome<ReplaceResponse> {
    h.replace(&ReplaceRequest {
        scope: global(),
        key: key.to_owned(),
        value,
        expected,
    })
}

fn create<S: PortStore>(
    h: &TestHandler<'_, S>,
    key: &str,
    value: &str,
) -> Outcome<ReplaceResponse> {
    let outcome = replace(h, key, text(value), absent());
    assert!(outcome.ok, "create {key}: {:?}", outcome.failure);
    assert_eq!(outcome.value.as_ref().unwrap().status, STATUS_CHANGED);
    outcome
}

fn read<S: PortStore>(h: &TestHandler<'_, S>, key: &str) -> Outcome<ReadResponse> {
    h.read(&ReadRequest {
        scope: global(),
        key: key.to_owned(),
    })
}

fn encode<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap()
}

fn require_refusal(
    failure: Option<&Failure>,
    kind: &str,
    error_type: Option<&str>,
    commit: &str,
    field: Option<(&str, &str)>,
    secrets: &[&str],
) {
    let failure = failure.expect("expected failure");
    assert_eq!(failure.kind, kind, "{failure:?}");
    assert_eq!(failure.commit, commit, "{failure:?}");
    assert_eq!(failure.error_type.as_deref(), error_type, "{failure:?}");
    match field {
        Some((path, problem)) => {
            assert_eq!(failure.fields.len(), 1, "{failure:?}");
            assert_eq!(
                failure.fields.get(path).map(String::as_str),
                Some(problem),
                "{failure:?}"
            );
        }
        None => assert!(failure.fields.is_empty(), "{failure:?}"),
    }
    let encoded = encode(failure);
    for secret in secrets {
        assert!(!encoded.contains(secret), "failure echoes input: {encoded}");
    }
}

#[test]
fn w01_scopes() {
    let store = Store::new();
    let h = handler(&store);
    for scope in [global(), workspace(WORKSPACE_ID)] {
        let outcome = h.replace(&ReplaceRequest {
            scope: scope.clone(),
            key: "k".into(),
            value: text("v"),
            expected: absent(),
        });
        assert!(outcome.ok);
        assert_eq!(encode(&outcome.value.unwrap().entry.scope), encode(&scope));
    }
    let cases = [
        (Scope::default(), "scope.kind", "missing"),
        (
            Scope {
                kind: "tenant".into(),
                workspace_id: None,
            },
            "scope.kind",
            "unknown",
        ),
        (
            Scope {
                kind: SCOPE_WORKSPACE.into(),
                workspace_id: None,
            },
            "scope.workspace_id",
            "missing",
        ),
        (workspace("not-a-uuid"), "scope.workspace_id", "invalid"),
    ];
    for (scope, path, problem) in cases {
        let outcome = h.read(&ReadRequest {
            scope,
            key: "k".into(),
        });
        require_refusal(
            outcome.failure.as_ref(),
            "invalid",
            Some("desktop.invalid_request"),
            COMMIT_NONE,
            Some((path, problem)),
            &["tenant", "not-a-uuid"],
        );
    }
}

#[test]
fn w02_values() {
    let store = Store::new();
    let h = handler(&store);
    let sound = [
        text("dark"),
        text(""),
        boolean(true),
        int("-9223372036854775808"),
        int("9223372036854775807"),
        int("0"),
    ];
    for (i, value) in sound.into_iter().enumerate() {
        let key = format!("k{}", (b'a' + i as u8) as char);
        let outcome = replace(&h, &key, value.clone(), absent());
        assert!(outcome.ok, "{value:?}");
        assert_eq!(encode(&outcome.value.unwrap().entry.value), encode(&value));
    }
    let cases: Vec<(Value, &str, Option<(&str, &str)>)> = vec![
        (
            int("abc"),
            "desktop.invalid_request",
            Some(("value.int", "invalid")),
        ),
        (
            int("1.5"),
            "desktop.invalid_request",
            Some(("value.int", "invalid")),
        ),
        (
            int("+1"),
            "desktop.invalid_request",
            Some(("value.int", "invalid")),
        ),
        (
            int(""),
            "desktop.invalid_request",
            Some(("value.int", "invalid")),
        ),
        (
            int("99999999999999999999"),
            "desktop.invalid_request",
            Some(("value.int", "invalid")),
        ),
        (
            Value {
                kind: VALUE_TEXT.into(),
                ..Value::default()
            },
            "desktop.invalid_request",
            Some(("value.text", "missing")),
        ),
        (
            Value {
                kind: VALUE_BOOL.into(),
                ..Value::default()
            },
            "desktop.invalid_request",
            Some(("value.bool", "missing")),
        ),
        (
            Value {
                kind: VALUE_INT.into(),
                ..Value::default()
            },
            "desktop.invalid_request",
            Some(("value.int", "missing")),
        ),
        (
            Value {
                kind: "float".into(),
                ..Value::default()
            },
            "desktop.invalid_request",
            Some(("value.kind", "unknown")),
        ),
        (
            Value::default(),
            "desktop.invalid_request",
            Some(("value.kind", "missing")),
        ),
        (text(&"x".repeat(4097)), "preferences.invalid_value", None),
    ];
    for (value, error_type, field) in cases {
        let outcome = replace(&h, "zz", value, absent());
        require_refusal(
            outcome.failure.as_ref(),
            "invalid",
            Some(error_type),
            COMMIT_NOT_APPLIED,
            field,
            &["abc", "float", "xxxx"],
        );
    }
}

#[test]
fn w03_expected() {
    let store = Store::new();
    let h = handler(&store);
    create(&h, "editor.theme", "dark");
    let same = replace(&h, "editor.theme", text("dark"), revision("1"));
    assert!(same.ok);
    assert_eq!(same.value.unwrap().status, STATUS_UNCHANGED);
    let cases: Vec<(Expected, &str, Option<(&str, &str)>)> = vec![
        (revision("0"), "preferences.invalid_revision", None),
        (
            revision("x"),
            "desktop.invalid_request",
            Some(("expected.revision", "invalid")),
        ),
        (
            revision("-1"),
            "desktop.invalid_request",
            Some(("expected.revision", "invalid")),
        ),
        (
            Expected {
                kind: EXPECTED_REVISION.into(),
                revision: None,
            },
            "desktop.invalid_request",
            Some(("expected.revision", "missing")),
        ),
        (
            Expected {
                kind: "exact".into(),
                revision: None,
            },
            "desktop.invalid_request",
            Some(("expected.kind", "unknown")),
        ),
        (
            Expected::default(),
            "desktop.invalid_request",
            Some(("expected.kind", "missing")),
        ),
    ];
    for (expected, error_type, field) in cases {
        let outcome = replace(&h, "editor.theme", text("light"), expected.clone());
        require_refusal(
            outcome.failure.as_ref(),
            "invalid",
            Some(error_type),
            COMMIT_NOT_APPLIED,
            field,
            &["exact", "light"],
        );
        let outcome = h.remove(&RemoveRequest {
            scope: global(),
            key: "editor.theme".into(),
            expected,
        });
        require_refusal(
            outcome.failure.as_ref(),
            "invalid",
            Some(error_type),
            COMMIT_NOT_APPLIED,
            field,
            &["exact"],
        );
    }
}

#[test]
fn w04_keys() {
    let store = Store::new();
    let h = handler(&store);
    create(&h, "editor.theme", "dark");
    for key in ["Editor", ""] {
        let outcome = read(&h, key);
        require_refusal(
            outcome.failure.as_ref(),
            "invalid",
            Some("preferences.invalid_key"),
            COMMIT_NONE,
            None,
            &["Editor"],
        );
        let outcome = replace(&h, key, text("v"), absent());
        require_refusal(
            outcome.failure.as_ref(),
            "invalid",
            Some("preferences.invalid_key"),
            COMMIT_NOT_APPLIED,
            None,
            &["Editor"],
        );
    }
}

#[test]
fn w05_read() {
    let store = Store::new();
    let h = handler(&store);
    create(&h, "editor.theme", "dark");
    assert_eq!(
        encode(&read(&h, "editor.theme")),
        r#"{"ok":true,"value":{"found":true,"entry":{"scope":{"kind":"global"},"key":"editor.theme","value":{"kind":"text","text":"dark"},"revision":"1"}}}"#
    );
    assert_eq!(
        encode(&read(&h, "editor.font")),
        r#"{"ok":true,"value":{"found":false,"entry":null}}"#
    );
}

#[test]
fn w06_list() {
    let store = Store::new();
    let h = handler(&store);
    create(&h, "z.last", "z");
    create(&h, "a.first", "a");
    let listed = h.list(&ListRequest { scope: global() });
    let names: Vec<_> = listed
        .value
        .unwrap()
        .entries
        .iter()
        .map(|entry| entry.key.clone())
        .collect();
    assert_eq!(names, ["a.first", "z.last"]);
    let empty = h.list(&ListRequest {
        scope: workspace(WORKSPACE_ID),
    });
    assert_eq!(encode(&empty), r#"{"ok":true,"value":{"entries":[]}}"#);
}

#[test]
fn w07_replace() {
    let store = Store::new();
    let h = handler(&store);
    let created = create(&h, "editor.theme", "dark");
    let event = created.value.unwrap().event.expect("create event");
    assert_eq!(event.revision, "1");
    assert!(event.value.is_some());
    let same = replace(&h, "editor.theme", text("dark"), revision("1"));
    assert_eq!(
        encode(&same),
        r#"{"ok":true,"value":{"status":"unchanged","entry":{"scope":{"kind":"global"},"key":"editor.theme","value":{"kind":"text","text":"dark"},"revision":"1"},"event":null}}"#
    );
}

#[test]
fn w08_remove() {
    let store = Store::new();
    let h = handler(&store);
    create(&h, "editor.theme", "dark");
    let removed = h.remove(&RemoveRequest {
        scope: global(),
        key: "editor.theme".into(),
        expected: revision("1"),
    });
    assert_eq!(
        encode(&removed),
        r#"{"ok":true,"value":{"removed":true,"revision":"2","event":{"name":"preference.removed","scope":{"kind":"global"},"key":"editor.theme","revision":"2","value":null}}}"#
    );
    let again = h.remove(&RemoveRequest {
        scope: global(),
        key: "editor.theme".into(),
        expected: absent(),
    });
    assert_eq!(
        encode(&again),
        r#"{"ok":true,"value":{"removed":false,"revision":null,"event":null}}"#
    );
}

#[test]
fn w09_resolve() {
    let store = Store::new();
    let h = handler(&store);
    create(&h, "editor.theme", "dark");
    let stored = h.resolve(&ResolveRequest {
        scope: global(),
        key: "editor.theme".into(),
        fallback: text("light"),
    });
    assert_eq!(
        encode(&stored),
        r#"{"ok":true,"value":{"value":{"kind":"text","text":"dark"},"stored":true,"revision":"1"}}"#
    );
    let fallback = h.resolve(&ResolveRequest {
        scope: global(),
        key: "editor.wrap".into(),
        fallback: boolean(true),
    });
    assert_eq!(
        encode(&fallback),
        r#"{"ok":true,"value":{"value":{"kind":"bool","bool":true},"stored":false,"revision":null}}"#
    );
    let bad = h.resolve(&ResolveRequest {
        scope: global(),
        key: "editor.wrap".into(),
        fallback: int("nope"),
    });
    require_refusal(
        bad.failure.as_ref(),
        "invalid",
        Some("desktop.invalid_request"),
        COMMIT_NONE,
        Some(("fallback.int", "invalid")),
        &["nope"],
    );
}

#[test]
fn w10_refusals() {
    let store = Store::new();
    let h = handler(&store);
    create(&h, "editor.theme", "dark");
    let conflict = replace(&h, "editor.theme", text("light"), absent());
    require_refusal(
        conflict.failure.as_ref(),
        "conflict",
        Some("preferences.conflict"),
        COMMIT_NOT_APPLIED,
        None,
        &["editor.theme", "light"],
    );
    assert!(!conflict.ok);
    assert!(conflict.value.is_none());
    let malformed = replace(&h, "editor.theme", int("abc"), revision("1"));
    require_refusal(
        malformed.failure.as_ref(),
        "invalid",
        Some("desktop.invalid_request"),
        COMMIT_NOT_APPLIED,
        Some(("value.int", "invalid")),
        &["editor.theme", "abc"],
    );
}

#[test]
fn w11_commit_uncertainty() {
    let failing = FailBefore::new(Store::new(), unavailable);
    let h = handler(&failing);
    let outcome = replace(&h, "editor.theme", text("dark"), absent());
    require_refusal(
        outcome.failure.as_ref(),
        "unavailable",
        Some("preferences.store_unavailable"),
        COMMIT_UNKNOWN,
        None,
        &[],
    );
    let outcome = read(&h, "editor.theme");
    require_refusal(
        outcome.failure.as_ref(),
        "unavailable",
        Some("preferences.store_unavailable"),
        COMMIT_NONE,
        None,
        &[],
    );

    let lossy = LoseAcknowledgement::new(Store::new(), unacknowledged);
    let h = handler(&lossy);
    let outcome = replace(&h, "editor.theme", text("dark"), absent());
    require_refusal(
        outcome.failure.as_ref(),
        "timeout",
        Some("preferences.store_unacknowledged"),
        COMMIT_UNKNOWN,
        None,
        &[],
    );
    let observed = read(&h, "editor.theme");
    let entry = observed
        .value
        .unwrap()
        .entry
        .expect("committed behind lost acknowledgement");
    assert_eq!(entry.revision, "1");
    let retry = replace(&h, "editor.theme", text("dark"), absent());
    require_refusal(
        retry.failure.as_ref(),
        "conflict",
        Some("preferences.conflict"),
        COMMIT_NOT_APPLIED,
        None,
        &[],
    );
    let reconciled = replace(&h, "editor.theme", text("light"), revision(&entry.revision));
    require_refusal(
        reconciled.failure.as_ref(),
        "timeout",
        Some("preferences.store_unacknowledged"),
        COMMIT_UNKNOWN,
        None,
        &[],
    );
    let inner = handler(lossy.inner());
    let entry = read(&inner, "editor.theme").value.unwrap().entry.unwrap();
    assert_eq!(entry.revision, "2");
    assert_eq!(entry.value, text("light"));
}

#[test]
fn w12_fixtures() {
    let store = Store::new();
    let h = handler(&store);
    let created = create(&h, "editor.theme", "dark");
    assert_eq!(encode(&created), CREATE_FIXTURE);
    let conflict = replace(&h, "editor.theme", text("light"), absent());
    assert_eq!(encode(&conflict), CONFLICT_FIXTURE);
    let request = serde_json::from_str::<ReplaceRequest>(
        r#"{"scope":{"kind":"global"},"key":"editor.theme","value":{"kind":"int","int":5},"expected":{"kind":"absent"}}"#,
    );
    assert!(request.is_err(), "a JSON number for int must not decode");
    let decoded: ReplaceRequest = serde_json::from_str(
        r#"{"scope":{"kind":"global"},"key":"editor.theme","value":{"kind":"int","int":"5"},"expected":{"kind":"absent"},"extra":true}"#,
    )
    .unwrap();
    assert_eq!(decoded.value, int("5"));
}

#[test]
fn w13_documents() {
    let store = Store::new();
    let h = handler(&store);
    let created = h.replace_document(
        r#"{"scope":{"kind":"global"},"key":"editor.theme","value":{"kind":"text","text":"dark"},"expected":{"kind":"absent"}}"#,
    );
    assert_eq!(encode(&created), CREATE_FIXTURE);
    let read = h.read_document(r#"{"scope":{"kind":"global"},"key":"editor.theme"}"#);
    assert_eq!(read.value.unwrap().entry.unwrap().revision, "1");
    let number = h.replace_document(
        r#"{"scope":{"kind":"global"},"key":"editor.theme","value":{"kind":"int","int":5},"expected":{"kind":"absent"}}"#,
    );
    require_refusal(
        number.failure.as_ref(),
        "invalid",
        Some("desktop.invalid_request"),
        COMMIT_NOT_APPLIED,
        Some(("request", "invalid")),
        &[],
    );
    for document in ["not json", "[]", "42", "null", "\"{}\""] {
        let refusal = |failure: Option<&Failure>, commit: &str| {
            require_refusal(
                failure,
                "invalid",
                Some("desktop.invalid_request"),
                commit,
                Some(("request", "invalid")),
                &["not json"],
            )
        };
        refusal(
            h.replace_document(document).failure.as_ref(),
            COMMIT_NOT_APPLIED,
        );
        refusal(
            h.remove_document(document).failure.as_ref(),
            COMMIT_NOT_APPLIED,
        );
        refusal(h.read_document(document).failure.as_ref(), COMMIT_NONE);
        refusal(h.list_document(document).failure.as_ref(), COMMIT_NONE);
        refusal(h.resolve_document(document).failure.as_ref(), COMMIT_NONE);
    }
}
