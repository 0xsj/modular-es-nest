//! Pure Preferences vocabulary and compare-and-replace decisions.
//!
//! No storage, clock, ID generation, logging or host call happens here: a
//! caller supplies the current entry for one scope and key, and the domain
//! returns decided values and returned event facts. Constructors are the only
//! way to obtain a key, value, expected revision or entry, so every value that
//! exists is valid.
#![doc = include_str!("CONTRACT.md")]

use std::fmt;

use crate::shared::{
    errors::{Failure, Kind},
    id::Id,
};

#[cfg(test)]
mod tests;

/// Event name returned by a successful change.
pub(crate) const CHANGED_EVENT: &str = "preference.changed";
/// Event name returned by a successful removal.
pub(crate) const REMOVED_EVENT: &str = "preference.removed";

const MAX_KEY_LENGTH: usize = 128;
const MAX_TEXT_BYTES: usize = 4096;

/// Either the installation-wide scope or one opaque workspace ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Scope {
    Global,
    Workspace(Id),
}

impl Scope {
    pub(crate) fn global() -> Self {
        Self::Global
    }

    /// Does not check that the workspace exists; `Id` has no nil value.
    pub(crate) fn for_workspace(id: Id) -> Self {
        Self::Workspace(id)
    }

    pub(crate) fn workspace_id(self) -> Option<Id> {
        match self {
            Self::Global => None,
            Self::Workspace(id) => Some(id),
        }
    }
}

impl fmt::Display for Scope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Global => f.write_str("global"),
            Self::Workspace(id) => write!(f, "workspace:{id}"),
        }
    }
}

/// Validated lowercase ASCII key matching `[a-z][a-z0-9_.-]{0,127}`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Key(String);

impl Key {
    pub(crate) fn new(value: &str) -> Result<Self, Failure> {
        let bytes = value.as_bytes();
        let Some((&first, rest)) = bytes.split_first() else {
            return Err(invalid("preferences.invalid_key"));
        };
        let tail_ok = rest.iter().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-')
        });
        if bytes.len() > MAX_KEY_LENGTH || !first.is_ascii_lowercase() || !tail_ok {
            return Err(invalid("preferences.invalid_key"));
        }
        Ok(Self(value.to_owned()))
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The type of a preference value; fixed by the value supplied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ValueKind {
    Text,
    Bool,
    Int,
}

/// UTF-8 text of at most 4096 bytes, a boolean or a signed 64-bit integer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Value(Payload);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Payload {
    Text(String),
    Bool(bool),
    Int(i64),
}

impl Value {
    /// Rust strings are always UTF-8; only the byte limit can refuse.
    pub(crate) fn text(value: impl Into<String>) -> Result<Self, Failure> {
        let value = value.into();
        if value.len() > MAX_TEXT_BYTES {
            return Err(invalid("preferences.invalid_value"));
        }
        Ok(Self(Payload::Text(value)))
    }

    pub(crate) fn boolean(value: bool) -> Self {
        Self(Payload::Bool(value))
    }

    pub(crate) fn integer(value: i64) -> Self {
        Self(Payload::Int(value))
    }

    pub(crate) fn kind(&self) -> ValueKind {
        match self.0 {
            Payload::Text(_) => ValueKind::Text,
            Payload::Bool(_) => ValueKind::Bool,
            Payload::Int(_) => ValueKind::Int,
        }
    }

    pub(crate) fn as_text(&self) -> Option<&str> {
        match &self.0 {
            Payload::Text(value) => Some(value),
            _ => None,
        }
    }

    pub(crate) fn as_bool(&self) -> Option<bool> {
        match self.0 {
            Payload::Bool(value) => Some(value),
            _ => None,
        }
    }

    pub(crate) fn as_int(&self) -> Option<i64> {
        match self.0 {
            Payload::Int(value) => Some(value),
            _ => None,
        }
    }
}

/// Absent-for-create or an exact existing revision (at least 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Expected(Option<u64>);

impl Expected {
    pub(crate) fn absent() -> Self {
        Self(None)
    }

    pub(crate) fn revision(value: u64) -> Result<Self, Failure> {
        if value == 0 {
            return Err(invalid("preferences.invalid_revision"));
        }
        Ok(Self(Some(value)))
    }

    pub(crate) fn is_absent(self) -> bool {
        self.0.is_none()
    }

    pub(crate) fn revision_number(self) -> Option<u64> {
        self.0
    }

    fn matches(self, revision: u64) -> bool {
        self.0 == Some(revision)
    }
}

/// A stored preference: scope, key, value and a positive revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    scope: Scope,
    key: Key,
    value: Value,
    revision: u64,
}

impl Entry {
    /// Validated construction for adapters decoding stored records.
    pub(crate) fn restore(
        scope: Scope,
        key: Key,
        value: Value,
        revision: u64,
    ) -> Result<Self, Failure> {
        if revision == 0 {
            return Err(invalid("preferences.invalid_revision"));
        }
        Ok(Self {
            scope,
            key,
            value,
            revision,
        })
    }

    pub(crate) fn scope(&self) -> Scope {
        self.scope
    }

    pub(crate) fn key(&self) -> &Key {
        &self.key
    }

    pub(crate) fn value(&self) -> &Value {
        &self.value
    }

    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }
}

/// A returned fact; the application publishes it after its store commits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Event {
    pub(crate) name: &'static str,
    pub(crate) scope: Scope,
    pub(crate) key: Key,
    /// Present only for `preference.changed`.
    pub(crate) value: Option<Value>,
    pub(crate) revision: u64,
}

/// Outcome of a replace decision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ReplaceOutcome {
    Changed { entry: Entry, event: Event },
    Unchanged { entry: Entry },
}

impl ReplaceOutcome {
    pub(crate) fn entry(&self) -> &Entry {
        match self {
            Self::Changed { entry, .. } | Self::Unchanged { entry } => entry,
        }
    }

    pub(crate) fn event(&self) -> Option<&Event> {
        match self {
            Self::Changed { event, .. } => Some(event),
            Self::Unchanged { .. } => None,
        }
    }

    pub(crate) fn is_changed(&self) -> bool {
        matches!(self, Self::Changed { .. })
    }
}

/// Outcome of a remove decision; `Absent` is a successful no-op.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RemoveOutcome {
    Absent,
    Removed { revision: u64, event: Event },
}

impl RemoveOutcome {
    pub(crate) fn is_removed(&self) -> bool {
        matches!(self, Self::Removed { .. })
    }
}

/// Compare `expected` against `current` and return what a store should commit.
/// `current` is never mutated; the outcome owns its values.
pub(crate) fn decide_replace(
    current: Option<&Entry>,
    scope: Scope,
    key: &Key,
    value: Value,
    expected: Expected,
) -> Result<ReplaceOutcome, Failure> {
    let Some(current) = current else {
        if !expected.is_absent() {
            return Err(conflict());
        }
        return Ok(changed(scope, key.clone(), value, 1));
    };
    validate_current(current, scope, key)?;
    if !expected.matches(current.revision) {
        return Err(conflict());
    }
    if current.value == value {
        return Ok(ReplaceOutcome::Unchanged {
            entry: current.clone(),
        });
    }
    let revision = next_revision(current.revision)?;
    Ok(changed(scope, key.clone(), value, revision))
}

/// Treat an absent entry as a successful no-op; otherwise require the exact
/// current revision. `current` is never mutated.
pub(crate) fn decide_remove(
    current: Option<&Entry>,
    scope: Scope,
    key: &Key,
    expected: Expected,
) -> Result<RemoveOutcome, Failure> {
    let Some(current) = current else {
        return Ok(RemoveOutcome::Absent);
    };
    validate_current(current, scope, key)?;
    if !expected.matches(current.revision) {
        return Err(conflict());
    }
    let revision = next_revision(current.revision)?;
    Ok(RemoveOutcome::Removed {
        revision,
        event: Event {
            name: REMOVED_EVENT,
            scope,
            key: key.clone(),
            value: None,
            revision,
        },
    })
}

fn changed(scope: Scope, key: Key, value: Value, revision: u64) -> ReplaceOutcome {
    let event = Event {
        name: CHANGED_EVENT,
        scope,
        key: key.clone(),
        value: Some(value.clone()),
        revision,
    };
    ReplaceOutcome::Changed {
        entry: Entry {
            scope,
            key,
            value,
            revision,
        },
        event,
    }
}

fn validate_current(current: &Entry, scope: Scope, key: &Key) -> Result<(), Failure> {
    if current.scope != scope || current.key != *key {
        return Err(invalid("preferences.invalid_entry"));
    }
    Ok(())
}

fn next_revision(current: u64) -> Result<u64, Failure> {
    current.checked_add(1).ok_or_else(|| {
        Failure::new(Kind::Conflict, "preference revision exhausted")
            .with_type("preferences.revision_exhausted")
    })
}

fn invalid(error_type: &'static str) -> Failure {
    Failure::new(Kind::Invalid, "invalid preference input").with_type(error_type)
}

fn conflict() -> Failure {
    Failure::new(Kind::Conflict, "preference revision conflict").with_type("preferences.conflict")
}
