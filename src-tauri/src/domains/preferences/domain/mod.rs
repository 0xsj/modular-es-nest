use crate::shared::{errors::{Failure, Kind}, id::Id};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Scope { Global, Workspace(Id) }
impl Scope {
    pub(crate) fn global() -> Self { Self::Global }
    pub(crate) fn for_workspace(id: Id) -> Self { Self::Workspace(id) }
    pub(crate) fn valid(self) -> bool { true }
}
impl std::fmt::Display for Scope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { match self { Self::Global => f.write_str("global"), Self::Workspace(id) => write!(f, "workspace:{id}") } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Key(&'static str);
impl Key {
    pub(crate) fn new(value: &str) -> Result<Self, Failure> {
        if value.is_empty() || value.len() > 128 || !value.as_bytes()[0].is_ascii_lowercase() || !value.as_bytes()[1..].iter().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-')) { return Err(invalid("preferences.invalid_key")); }
        Ok(Self(Box::leak(value.to_owned().into_boxed_str())))
    }
    pub(crate) fn valid(self) -> bool { !self.0.is_empty() }
    pub(crate) fn as_str(self) -> &'static str { self.0 }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Value { Text(String), Bool(bool), Int(i64) }
impl Value {
    pub(crate) fn text(value: impl Into<String>) -> Result<Self, Failure> { let value = value.into(); if value.len() > 4096 || !value.is_empty() && std::str::from_utf8(value.as_bytes()).is_err() { return Err(invalid("preferences.invalid_value")); } Ok(Self::Text(value)) }
    pub(crate) fn boolean(value: bool) -> Self { Self::Bool(value) }
    pub(crate) fn integer(value: i64) -> Self { Self::Int(value) }
    pub(crate) fn valid(&self) -> bool { matches!(self, Self::Text(value) if value.len() <= 4096) || matches!(self, Self::Bool(_) | Self::Int(_)) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Expected { Absent, Revision(u64) }
impl Expected { pub(crate) fn absent() -> Self { Self::Absent } pub(crate) fn revision(value: u64) -> Result<Self, Failure> { if value == 0 { Err(invalid("preferences.invalid_revision")) } else { Ok(Self::Revision(value)) } } pub(crate) fn valid(self) -> bool { !matches!(self, Self::Revision(0)) } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Entry { pub(crate) scope: Scope, pub(crate) key: Key, pub(crate) value: Value, pub(crate) revision: u64 }
impl Entry { fn valid(&self) -> bool { self.scope.valid() && self.key.valid() && self.value.valid() && self.revision != 0 } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Event { pub(crate) name: &'static str, pub(crate) scope: Scope, pub(crate) key: Key, pub(crate) value: Option<Value>, pub(crate) revision: u64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChangeStatus { Changed, Unchanged }
impl ChangeStatus { pub(crate) fn is_changed(self) -> bool { self == Self::Changed } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReplaceResult { pub(crate) status: ChangeStatus, pub(crate) entry: Entry, pub(crate) event: Option<Event> }
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RemoveResult { pub(crate) removed: bool, pub(crate) revision: u64, pub(crate) event: Option<Event> }

pub(crate) fn decide_replace(current: Option<&Entry>, scope: Scope, key: Key, value: Value, expected: Expected) -> Result<ReplaceResult, Failure> {
    validate_input(scope, key, &value, expected)?;
    let Some(current) = current else {
        if !matches!(expected, Expected::Absent) { return Err(conflict()); }
        let entry = Entry { scope, key, value: value.clone(), revision: 1 };
        return Ok(ReplaceResult { status: ChangeStatus::Changed, entry, event: Some(Event { name: "preference.changed", scope, key, value: Some(value), revision: 1 }) });
    };
    if !current.valid() || current.scope != scope || current.key != key { return Err(invalid("preferences.invalid_entry")); }
    if !matches!(expected, Expected::Revision(rev) if rev == current.revision) { return Err(conflict()); }
    if current.value == value { return Ok(ReplaceResult { status: ChangeStatus::Unchanged, entry: current.clone(), event: None }); }
    let revision = next_revision(current.revision)?;
    let entry = Entry { scope, key, value: value.clone(), revision };
    Ok(ReplaceResult { status: ChangeStatus::Changed, entry, event: Some(Event { name: "preference.changed", scope, key, value: Some(value), revision }) })
}
pub(crate) fn decide_remove(current: Option<&Entry>, scope: Scope, key: Key, expected: Expected) -> Result<RemoveResult, Failure> {
    validate_input(scope, key, &Value::Bool(false), expected)?;
    let Some(current) = current else { return Ok(RemoveResult { removed: false, revision: 0, event: None }); };
    if !current.valid() || current.scope != scope || current.key != key { return Err(invalid("preferences.invalid_entry")); }
    if !matches!(expected, Expected::Revision(rev) if rev == current.revision) { return Err(conflict()); }
    let revision = next_revision(current.revision)?;
    Ok(RemoveResult { removed: true, revision, event: Some(Event { name: "preference.removed", scope, key, value: None, revision }) })
}
fn validate_input(scope: Scope, key: Key, value: &Value, expected: Expected) -> Result<(), Failure> { if !scope.valid() { return Err(invalid("preferences.invalid_scope")); } if !key.valid() { return Err(invalid("preferences.invalid_key")); } if !value.valid() { return Err(invalid("preferences.invalid_value")); } if !expected.valid() { return Err(invalid("preferences.invalid_revision")); } Ok(()) }
fn next_revision(current: u64) -> Result<u64, Failure> { current.checked_add(1).ok_or_else(|| invalid("preferences.revision_exhausted")) }
fn invalid(typ: &'static str) -> Failure { Failure::new(Kind::Invalid, "invalid preference").with_type(typ) }
fn conflict() -> Failure { Failure::new(Kind::Conflict, "preference changed").with_type("preferences.conflict") }
