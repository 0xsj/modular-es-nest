//! Plain-data wire boundary for Preferences: JSON request and response
//! shapes, request decoding, outcome encoding and public failure projection
//! with commit status. No native framework type appears here; the host
//! facade deserializes the request document and forwards to [`Handler`].
#![doc = include_str!("desktop/CONTRACT.md")]

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::domains::preferences::app::{command, query};
use crate::domains::preferences::domain;
use crate::shared::errors::{public_info, Classified, Failure as Fault, Kind};
use crate::shared::id::Id;

#[cfg(test)]
mod tests;

pub(crate) const SCOPE_GLOBAL: &str = "global";
pub(crate) const SCOPE_WORKSPACE: &str = "workspace";
pub(crate) const VALUE_TEXT: &str = "text";
pub(crate) const VALUE_BOOL: &str = "bool";
pub(crate) const VALUE_INT: &str = "int";
pub(crate) const EXPECTED_ABSENT: &str = "absent";
pub(crate) const EXPECTED_REVISION: &str = "revision";
pub(crate) const STATUS_CHANGED: &str = "changed";
pub(crate) const STATUS_UNCHANGED: &str = "unchanged";
pub(crate) const COMMIT_NONE: &str = "none";
pub(crate) const COMMIT_NOT_APPLIED: &str = "not_applied";
pub(crate) const COMMIT_UNKNOWN: &str = "unknown";

const PROBLEM_MISSING: &str = "missing";
const PROBLEM_UNKNOWN: &str = "unknown";
const PROBLEM_INVALID: &str = "invalid";

/// `{"kind":"global"}` or `{"kind":"workspace","workspace_id":"<uuid>"}`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Scope {
    pub(crate) kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) workspace_id: Option<String>,
}

/// One of the three tagged value shapes; 64-bit ints are decimal strings.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Value {
    pub(crate) kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) bool: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) int: Option<String>,
}

/// `{"kind":"absent"}` or `{"kind":"revision","revision":"3"}`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Expected {
    pub(crate) kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) revision: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Entry {
    pub(crate) scope: Scope,
    pub(crate) key: String,
    pub(crate) value: Value,
    pub(crate) revision: String,
}

/// A returned fact; `value` is `null` for a removal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Event {
    pub(crate) name: String,
    pub(crate) scope: Scope,
    pub(crate) key: String,
    pub(crate) revision: String,
    pub(crate) value: Option<Value>,
}

/// The public projection plus commit status.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Failure {
    pub(crate) kind: String,
    pub(crate) message: String,
    #[serde(rename = "type")]
    pub(crate) error_type: Option<String>,
    pub(crate) fields: BTreeMap<String, String>,
    pub(crate) commit: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ReadRequest {
    pub(crate) scope: Scope,
    pub(crate) key: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ListRequest {
    pub(crate) scope: Scope,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ReplaceRequest {
    pub(crate) scope: Scope,
    pub(crate) key: String,
    pub(crate) value: Value,
    pub(crate) expected: Expected,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct RemoveRequest {
    pub(crate) scope: Scope,
    pub(crate) key: String,
    pub(crate) expected: Expected,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ResolveRequest {
    pub(crate) scope: Scope,
    pub(crate) key: String,
    pub(crate) fallback: Value,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ReadResponse {
    pub(crate) found: bool,
    pub(crate) entry: Option<Entry>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ListResponse {
    pub(crate) entries: Vec<Entry>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ReplaceResponse {
    pub(crate) status: String,
    pub(crate) entry: Entry,
    pub(crate) event: Option<Event>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct RemoveResponse {
    pub(crate) removed: bool,
    pub(crate) revision: Option<String>,
    pub(crate) event: Option<Event>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ResolveResponse {
    pub(crate) value: Value,
    pub(crate) stored: bool,
    pub(crate) revision: Option<String>,
}

/// `{"ok":true,"value":…}` or `{"ok":false,"failure":…}`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Outcome<T> {
    pub(crate) ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) value: Option<T>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) failure: Option<Failure>,
}

impl<T> Outcome<T> {
    fn succeeded(value: T) -> Self {
        Self {
            ok: true,
            value: Some(value),
            failure: None,
        }
    }

    fn failed(failure: Failure) -> Self {
        Self {
            ok: false,
            value: None,
            failure: Some(failure),
        }
    }
}

/// Turns decoded wire requests into outcome envelopes.
pub(crate) struct Handler<S, P, Q> {
    commands: command::Service<S, P>,
    queries: query::Service<Q>,
}

impl<S: command::Store, P: command::Publisher, Q: query::Store> Handler<S, P, Q> {
    pub(crate) fn new(commands: command::Service<S, P>, queries: query::Service<Q>) -> Self {
        Self { commands, queries }
    }

    pub(crate) fn read(&self, request: &ReadRequest) -> Outcome<ReadResponse> {
        let decoded = decode_scope("scope", &request.scope)
            .and_then(|scope| decode_key(&request.key).map(|key| (scope, key)));
        let (scope, key) = match decoded {
            Ok(target) => target,
            Err(failure) => return Outcome::failed(encode_failure(&failure, false)),
        };
        match self.queries.read(scope, &key) {
            Ok(entry) => Outcome::succeeded(ReadResponse {
                found: entry.is_some(),
                entry: entry.as_ref().map(encode_entry),
            }),
            Err(err) => Outcome::failed(encode_failure(&err, false)),
        }
    }

    pub(crate) fn list(&self, request: &ListRequest) -> Outcome<ListResponse> {
        let scope = match decode_scope("scope", &request.scope) {
            Ok(scope) => scope,
            Err(failure) => return Outcome::failed(encode_failure(&failure, false)),
        };
        match self.queries.list(scope) {
            Ok(entries) => Outcome::succeeded(ListResponse {
                entries: entries.iter().map(encode_entry).collect(),
            }),
            Err(err) => Outcome::failed(encode_failure(&err, false)),
        }
    }

    pub(crate) fn replace(&self, request: &ReplaceRequest) -> Outcome<ReplaceResponse> {
        let decoded = decode_scope("scope", &request.scope).and_then(|scope| {
            let key = decode_key(&request.key)?;
            let value = decode_value("value", &request.value)?;
            let expected = decode_expected("expected", &request.expected)?;
            Ok((scope, key, value, expected))
        });
        let (scope, key, value, expected) = match decoded {
            Ok(target) => target,
            Err(failure) => return Outcome::failed(encode_failure(&failure, true)),
        };
        match self.commands.replace(scope, &key, value, expected) {
            Ok(outcome) => Outcome::succeeded(ReplaceResponse {
                status: if outcome.is_changed() {
                    STATUS_CHANGED
                } else {
                    STATUS_UNCHANGED
                }
                .to_owned(),
                entry: encode_entry(outcome.entry()),
                event: outcome.event().map(encode_event),
            }),
            Err(err) => Outcome::failed(encode_failure(&err, true)),
        }
    }

    pub(crate) fn remove(&self, request: &RemoveRequest) -> Outcome<RemoveResponse> {
        let decoded = decode_scope("scope", &request.scope).and_then(|scope| {
            let key = decode_key(&request.key)?;
            let expected = decode_expected("expected", &request.expected)?;
            Ok((scope, key, expected))
        });
        let (scope, key, expected) = match decoded {
            Ok(target) => target,
            Err(failure) => return Outcome::failed(encode_failure(&failure, true)),
        };
        match self.commands.remove(scope, &key, expected) {
            Ok(domain::RemoveOutcome::Removed { revision, event }) => {
                Outcome::succeeded(RemoveResponse {
                    removed: true,
                    revision: Some(encode_revision(revision)),
                    event: Some(encode_event(&event)),
                })
            }
            Ok(domain::RemoveOutcome::Absent) => Outcome::succeeded(RemoveResponse {
                removed: false,
                revision: None,
                event: None,
            }),
            Err(err) => Outcome::failed(encode_failure(&err, true)),
        }
    }

    pub(crate) fn resolve(&self, request: &ResolveRequest) -> Outcome<ResolveResponse> {
        let decoded = decode_scope("scope", &request.scope).and_then(|scope| {
            let key = decode_key(&request.key)?;
            let fallback = decode_value("fallback", &request.fallback)?;
            Ok((scope, key, fallback))
        });
        let (scope, key, fallback) = match decoded {
            Ok(target) => target,
            Err(failure) => return Outcome::failed(encode_failure(&failure, false)),
        };
        match self.queries.resolve(scope, &key, fallback) {
            Ok(resolved) => {
                let (stored, revision) = match resolved.source {
                    query::Source::Stored { revision } => (true, Some(encode_revision(revision))),
                    query::Source::Fallback => (false, None),
                };
                Outcome::succeeded(ResolveResponse {
                    value: encode_value(&resolved.value),
                    stored,
                    revision,
                })
            }
            Err(err) => Outcome::failed(encode_failure(&err, false)),
        }
    }
}

impl<S: command::Store, P: command::Publisher, Q: query::Store> Handler<S, P, Q> {
    /// Document entry points decode a raw JSON request document before
    /// dispatch, so a native facade can accept the document as one string
    /// argument and the contract's decode failure is produced here.
    pub(crate) fn read_document(&self, document: &str) -> Outcome<ReadResponse> {
        match decode_document::<ReadRequest>(document) {
            Some(request) => self.read(&request),
            None => Outcome::failed(invalid_document(false)),
        }
    }

    pub(crate) fn list_document(&self, document: &str) -> Outcome<ListResponse> {
        match decode_document::<ListRequest>(document) {
            Some(request) => self.list(&request),
            None => Outcome::failed(invalid_document(false)),
        }
    }

    pub(crate) fn replace_document(&self, document: &str) -> Outcome<ReplaceResponse> {
        match decode_document::<ReplaceRequest>(document) {
            Some(request) => self.replace(&request),
            None => Outcome::failed(invalid_document(true)),
        }
    }

    pub(crate) fn remove_document(&self, document: &str) -> Outcome<RemoveResponse> {
        match decode_document::<RemoveRequest>(document) {
            Some(request) => self.remove(&request),
            None => Outcome::failed(invalid_document(true)),
        }
    }

    pub(crate) fn resolve_document(&self, document: &str) -> Outcome<ResolveResponse> {
        match decode_document::<ResolveRequest>(document) {
            Some(request) => self.resolve(&request),
            None => Outcome::failed(invalid_document(false)),
        }
    }
}

/// Every request document is a JSON object; a sequence or scalar that serde
/// could coerce into a struct is refused like any other malformed document.
fn decode_document<T: serde::de::DeserializeOwned>(document: &str) -> Option<T> {
    let value: serde_json::Value = serde_json::from_str(document).ok()?;
    if !value.is_object() {
        return None;
    }
    serde_json::from_value(value).ok()
}

/// The contract's failure for a document that does not decode into the
/// request type: `{"request":"invalid"}`.
fn invalid_document(write: bool) -> Failure {
    encode_failure(
        &invalid_request("request".to_owned(), PROBLEM_INVALID),
        write,
    )
}

/// The structural refusal; the path never carries a value.
fn invalid_request(path: String, problem: &str) -> Fault {
    Fault::new(Kind::Invalid, "invalid request")
        .with_type("desktop.invalid_request")
        .with_field(path, problem)
}

fn decode_scope(path: &str, wire: &Scope) -> Result<domain::Scope, Fault> {
    match wire.kind.as_str() {
        "" => Err(invalid_request(format!("{path}.kind"), PROBLEM_MISSING)),
        SCOPE_GLOBAL => Ok(domain::Scope::global()),
        SCOPE_WORKSPACE => match wire.workspace_id.as_deref() {
            None | Some("") => Err(invalid_request(
                format!("{path}.workspace_id"),
                PROBLEM_MISSING,
            )),
            Some(text) => Id::parse(text)
                .map(domain::Scope::for_workspace)
                .map_err(|_| invalid_request(format!("{path}.workspace_id"), PROBLEM_INVALID)),
        },
        _ => Err(invalid_request(format!("{path}.kind"), PROBLEM_UNKNOWN)),
    }
}

fn decode_key(text: &str) -> Result<domain::Key, Fault> {
    domain::Key::new(text)
}

fn decode_value(path: &str, wire: &Value) -> Result<domain::Value, Fault> {
    match wire.kind.as_str() {
        "" => Err(invalid_request(format!("{path}.kind"), PROBLEM_MISSING)),
        VALUE_TEXT => match &wire.text {
            None => Err(invalid_request(format!("{path}.text"), PROBLEM_MISSING)),
            Some(text) => domain::Value::text(text.clone()),
        },
        VALUE_BOOL => match wire.bool {
            None => Err(invalid_request(format!("{path}.bool"), PROBLEM_MISSING)),
            Some(flag) => Ok(domain::Value::boolean(flag)),
        },
        VALUE_INT => match &wire.int {
            None => Err(invalid_request(format!("{path}.int"), PROBLEM_MISSING)),
            Some(text) => parse_int(text)
                .map(domain::Value::integer)
                .ok_or_else(|| invalid_request(format!("{path}.int"), PROBLEM_INVALID)),
        },
        _ => Err(invalid_request(format!("{path}.kind"), PROBLEM_UNKNOWN)),
    }
}

fn decode_expected(path: &str, wire: &Expected) -> Result<domain::Expected, Fault> {
    match wire.kind.as_str() {
        "" => Err(invalid_request(format!("{path}.kind"), PROBLEM_MISSING)),
        EXPECTED_ABSENT => Ok(domain::Expected::absent()),
        EXPECTED_REVISION => match &wire.revision {
            None => Err(invalid_request(format!("{path}.revision"), PROBLEM_MISSING)),
            Some(text) => match parse_revision(text) {
                Some(revision) => domain::Expected::revision(revision),
                None => Err(invalid_request(format!("{path}.revision"), PROBLEM_INVALID)),
            },
        },
        _ => Err(invalid_request(format!("{path}.kind"), PROBLEM_UNKNOWN)),
    }
}

/// Accepts `-?[0-9]+` within i64; no `+`, no spaces.
fn parse_int(text: &str) -> Option<i64> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    if !all_digits(digits) {
        return None;
    }
    text.parse().ok()
}

/// Accepts `[0-9]+` within u64; zero is left to the domain.
fn parse_revision(text: &str) -> Option<u64> {
    if !all_digits(text) {
        return None;
    }
    text.parse().ok()
}

fn all_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

fn encode_scope(scope: domain::Scope) -> Scope {
    match scope {
        domain::Scope::Global => Scope {
            kind: SCOPE_GLOBAL.to_owned(),
            workspace_id: None,
        },
        domain::Scope::Workspace(id) => Scope {
            kind: SCOPE_WORKSPACE.to_owned(),
            workspace_id: Some(id.to_string()),
        },
    }
}

fn encode_value(value: &domain::Value) -> Value {
    let mut wire = Value::default();
    match value.kind() {
        domain::ValueKind::Text => {
            wire.kind = VALUE_TEXT.to_owned();
            wire.text = value.as_text().map(str::to_owned);
        }
        domain::ValueKind::Bool => {
            wire.kind = VALUE_BOOL.to_owned();
            wire.bool = value.as_bool();
        }
        domain::ValueKind::Int => {
            wire.kind = VALUE_INT.to_owned();
            wire.int = value.as_int().map(|n| n.to_string());
        }
    }
    wire
}

fn encode_revision(revision: u64) -> String {
    revision.to_string()
}

fn encode_entry(entry: &domain::Entry) -> Entry {
    Entry {
        scope: encode_scope(entry.scope()),
        key: entry.key().as_str().to_owned(),
        value: encode_value(entry.value()),
        revision: encode_revision(entry.revision()),
    }
}

fn encode_event(event: &domain::Event) -> Event {
    Event {
        name: event.name.to_owned(),
        scope: encode_scope(event.scope),
        key: event.key.as_str().to_owned(),
        revision: encode_revision(event.revision),
        value: event.value.as_ref().map(encode_value),
    }
}

/// Projects a failure publicly and states commit status by the contract's
/// kind rule. `write` is false for read, list and resolve.
fn encode_failure(err: &dyn Classified, write: bool) -> Failure {
    let view = public_info(err.classification());
    let commit = if !write {
        COMMIT_NONE
    } else if matches!(view.kind, Kind::Invalid | Kind::Conflict) {
        COMMIT_NOT_APPLIED
    } else {
        COMMIT_UNKNOWN
    };
    Failure {
        kind: view.kind.as_str().to_owned(),
        message: view.message,
        error_type: view.error_type,
        fields: view.fields,
        commit: commit.to_owned(),
    }
}
