use super::*;
use crate::domains::workspace::app::command::Discard;
use crate::domains::workspace::infra::memory::Store;

const ID: &str = "01900000-0000-7000-8000-000000000001";
const OTHER_ID: &str = "01900000-0000-7000-8000-000000000002";
const AT: &str = "2026-09-15T12:00:00.123Z";
const LATER: &str = "2026-09-15T12:00:01.456Z";

type TestHandler<'a, S> = Handler<&'a S, Discard, &'a S>;

fn handler<S: command::Store + query::Store>(store: &S) -> TestHandler<'_, S> {
    Handler::new(
        command::Service::new(store, Discard),
        query::Service::new(store),
    )
}

fn revision(value: &str) -> Expected {
    Expected {
        kind: EXPECTED_REVISION.to_owned(),
        revision: Some(value.to_owned()),
    }
}

fn encode<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap()
}

#[test]
fn wt01_documents_require_objects() {
    let store = Store::new();
    let h = handler(&store);
    let outcome = h.read_document("null");
    let failure = outcome.failure.unwrap();
    assert_eq!(
        failure.error_type.as_deref(),
        Some("desktop.invalid_request")
    );
    assert_eq!(
        failure.fields.get("request").map(String::as_str),
        Some("invalid")
    );
    assert_eq!(failure.commit, COMMIT_NONE);
    let outcome = h.read_document("{}");
    let failure = outcome.failure.unwrap();
    assert_eq!(
        failure.fields.get("id").map(String::as_str),
        Some("missing")
    );
}

#[test]
fn wt02_register_read_and_list() {
    let store = Store::new();
    let h = handler(&store);
    let created = h.register_document(&format!(
        r#"{{"id":"{ID}","name":"Atelier","location":"/tmp/atelier","at":"{AT}"}}"#
    ));
    assert!(created.ok);
    let value = created.value.unwrap();
    assert_eq!(value.workspace.revision, "1");
    assert_eq!(value.workspace.created_at, AT);
    assert_eq!(value.event.name, "workspace.registered");
    let read = h.read_document(&format!(r#"{{"id":"{ID}"}}"#));
    assert_eq!(read.value.unwrap().workspace.unwrap().name, "Atelier");
    let list = h.list_document(r#"{"filter":"active"}"#);
    assert_eq!(list.value.unwrap().workspaces.len(), 1);
}

#[test]
fn wt03_lifecycle_responses_mirror_events() {
    let store = Store::new();
    let h = handler(&store);
    h.register_document(&format!(
        r#"{{"id":"{ID}","name":"Atelier","location":"/tmp/atelier","at":"{AT}"}}"#
    ));
    let renamed = h.rename_document(&format!(r#"{{"id":"{ID}","name":"North","expected":{{"kind":"revision","revision":"1"}},"at":"{LATER}"}}"#));
    assert_eq!(
        renamed.value.as_ref().unwrap().event.as_ref().unwrap().name,
        "workspace.renamed"
    );
    let archived = h.archive_document(&format!(
        r#"{{"id":"{ID}","expected":{{"kind":"revision","revision":"2"}},"at":"{LATER}"}}"#
    ));
    assert_eq!(
        archived
            .value
            .as_ref()
            .unwrap()
            .event
            .as_ref()
            .unwrap()
            .name,
        "workspace.archived"
    );
    let restored = h.restore_document(&format!(
        r#"{{"id":"{ID}","expected":{{"kind":"revision","revision":"3"}},"at":"{LATER}"}}"#
    ));
    assert_eq!(
        restored
            .value
            .as_ref()
            .unwrap()
            .event
            .as_ref()
            .unwrap()
            .name,
        "workspace.restored"
    );
    h.archive_document(&format!(
        r#"{{"id":"{ID}","expected":{{"kind":"revision","revision":"4"}},"at":"{LATER}"}}"#
    ));
    let forgotten = h.forget_document(&format!(
        r#"{{"id":"{ID}","expected":{{"kind":"revision","revision":"5"}}}}"#
    ));
    assert_eq!(
        forgotten.value.unwrap().workspace.unwrap().event.name,
        "workspace.forgotten"
    );
}

#[test]
fn wt04_revisions_and_timestamps_are_canonical() {
    let store = Store::new();
    let h = handler(&store);
    let created = h.register(&RegisterRequest {
        id: ID.into(),
        name: "Atelier".into(),
        location: "/tmp/atelier".into(),
        at: AT.into(),
    });
    let encoded = encode(&created.value.unwrap().workspace);
    assert!(encoded.contains(r#""revision":"1""#));
    assert!(encoded.contains(AT));
    let bad = h.rename(&RenameRequest {
        id: ID.into(),
        name: "North".into(),
        expected: revision("0"),
        at: LATER.into(),
    });
    assert_eq!(
        bad.failure
            .unwrap()
            .fields
            .get("expected.revision")
            .map(String::as_str),
        Some("invalid")
    );
}

#[test]
fn wt05_invalid_fields_do_not_echo_input() {
    let store = Store::new();
    let h = handler(&store);
    let secret = "not-a-real-workspace-id";
    let outcome = h.read(&ReadRequest { id: secret.into() });
    let failure = outcome.failure.unwrap();
    assert_eq!(
        failure.error_type.as_deref(),
        Some("desktop.invalid_request")
    );
    assert!(!encode(&failure).contains(secret));
}

#[test]
fn wt06_failures_preserve_classification_and_commit() {
    let store = Store::new();
    let h = handler(&store);
    h.register_document(&format!(
        r#"{{"id":"{ID}","name":"Atelier","location":"/tmp/atelier","at":"{AT}"}}"#
    ));
    let duplicate = h.register_document(&format!(
        r#"{{"id":"{ID}","name":"Other","location":"/tmp/other","at":"{AT}"}}"#
    ));
    let failure = duplicate.failure.unwrap();
    assert_eq!(failure.kind, "conflict");
    assert_eq!(failure.error_type.as_deref(), Some("workspace.id_taken"));
    assert_eq!(failure.commit, COMMIT_NOT_APPLIED);
}

#[test]
fn wt07_one_handler_serves_shared_store_state() {
    let store = Store::new();
    let h = handler(&store);
    h.register_document(&format!(
        r#"{{"id":"{OTHER_ID}","name":"Other","location":"/tmp/other","at":"{AT}"}}"#
    ));
    let list = h.list_document(r#"{"filter":"all"}"#);
    let workspaces = list.value.unwrap().workspaces;
    assert_eq!(workspaces[0].id, OTHER_ID);
}
