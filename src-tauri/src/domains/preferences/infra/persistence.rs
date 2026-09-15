//! File-backed preference store: one JSON document replaced atomically
//! through the shared fileio leaf. Implements the command and query store
//! ports, passes the shared store scenario suite, and adds restart,
//! atomic-commit and corruption behavior.
#![doc = include_str!("persistence/CONTRACT.md")]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use serde::{Deserialize, Serialize};

use crate::domains::preferences::app::{command, query};
use crate::domains::preferences::domain::{
    decide_remove, decide_replace, Entry, Expected, Key, RemoveOutcome, ReplaceOutcome, Scope,
    Value, ValueKind,
};
use crate::shared::errors::{Failure, Kind};
use crate::shared::fileio;
use crate::shared::id::Id;

#[cfg(test)]
mod tests;

/// The only document format this revision reads or writes.
const FORMAT_VERSION: u32 = 1;

// The records below are persistence-owned. They mirror the wire shapes
// today but are a separate schema.

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    format: u32,
    entries: Vec<Record>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    scope: ScopeRecord,
    key: String,
    value: ValueRecord,
    revision: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ScopeRecord {
    kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    workspace_id: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ValueRecord {
    kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bool: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    int: Option<String>,
}

type Items = BTreeMap<(Scope, Key), Entry>;

/// One file-backed preference store. Reads are served from memory; every
/// change rewrites the whole document before memory is updated.
pub(crate) struct Store {
    path: PathBuf,
    items: RwLock<Items>,
}

impl Store {
    /// Reads the document once. A missing file is an empty store; an
    /// unreadable or invalid file is a failure, never an empty store.
    pub(crate) fn open(path: &Path) -> Result<Self, Failure> {
        let items = match fileio::read(path).map_err(|err| unavailable(path, err))? {
            None => Items::new(),
            Some(data) => decode_document(&data).map_err(|problem| match problem {
                Problem::Unsupported => Failure::new(
                    Kind::Unavailable,
                    "preference storage format is not supported",
                )
                .with_type("preferences.storage_unsupported")
                .with_detail("path", path.display().to_string()),
                Problem::Corrupt(reason) => {
                    Failure::new(Kind::Unavailable, "preference storage is corrupt")
                        .with_type("preferences.storage_corrupt")
                        .with_detail("path", path.display().to_string())
                        .with_detail("reason", reason)
                }
            })?,
        };
        Ok(Self {
            path: path.to_path_buf(),
            items: RwLock::new(items),
        })
    }

    fn persist(&self, next: &Items) -> Result<(), Failure> {
        let data = encode_document(next).map_err(|err| unavailable(&self.path, err))?;
        fileio::replace(&self.path, &data).map_err(|err| unavailable(&self.path, err))
    }
}

impl query::Store for Store {
    fn read(&self, scope: Scope, key: &Key) -> Result<Option<Entry>, Failure> {
        let items = self.items.read().map_err(|_| poisoned())?;
        Ok(items.get(&(scope, key.clone())).cloned())
    }

    fn list(&self, scope: Scope) -> Result<Vec<Entry>, Failure> {
        let items = self.items.read().map_err(|_| poisoned())?;
        Ok(items
            .iter()
            .filter(|((s, _), _)| *s == scope)
            .map(|(_, entry)| entry.clone())
            .collect())
    }
}

impl command::Store for Store {
    /// Decides under the lock, writes the whole document, and commits to
    /// memory only after the file replacement succeeded.
    fn replace(
        &self,
        scope: Scope,
        key: &Key,
        value: Value,
        expected: Expected,
    ) -> Result<ReplaceOutcome, Failure> {
        let mut items = self.items.write().map_err(|_| poisoned())?;
        let map_key = (scope, key.clone());
        let outcome = decide_replace(items.get(&map_key), scope, key, value, expected)?;
        if outcome.is_changed() {
            let mut next = items.clone();
            next.insert(map_key, outcome.entry().clone());
            self.persist(&next)?;
            *items = next;
        }
        Ok(outcome)
    }

    fn remove(
        &self,
        scope: Scope,
        key: &Key,
        expected: Expected,
    ) -> Result<RemoveOutcome, Failure> {
        let mut items = self.items.write().map_err(|_| poisoned())?;
        let map_key = (scope, key.clone());
        let outcome = decide_remove(items.get(&map_key), scope, key, expected)?;
        if outcome.is_removed() {
            let mut next = items.clone();
            next.remove(&map_key);
            self.persist(&next)?;
            *items = next;
        }
        Ok(outcome)
    }
}

enum Problem {
    Unsupported,
    Corrupt(String),
}

/// Renders items sorted by scope then key, so identical state produces
/// identical bytes.
fn encode_document(items: &Items) -> Result<Vec<u8>, Failure> {
    let mut sorted: Vec<&Entry> = items.values().collect();
    sorted.sort_by(|a, b| {
        a.scope()
            .to_string()
            .cmp(&b.scope().to_string())
            .then_with(|| a.key().cmp(b.key()))
    });
    let document = Document {
        format: FORMAT_VERSION,
        entries: sorted.into_iter().map(encode_record).collect(),
    };
    let mut data = serde_json::to_vec(&document).map_err(|err| {
        Failure::new(Kind::Internal, "preference document could not be encoded").with_source(err)
    })?;
    data.push(b'\n');
    Ok(data)
}

fn encode_record(entry: &Entry) -> Record {
    let scope = match entry.scope() {
        Scope::Global => ScopeRecord {
            kind: "global".into(),
            workspace_id: None,
        },
        Scope::Workspace(id) => ScopeRecord {
            kind: "workspace".into(),
            workspace_id: Some(id.to_string()),
        },
    };
    let value = match entry.value().kind() {
        ValueKind::Text => ValueRecord {
            kind: "text".into(),
            text: entry.value().as_text().map(str::to_owned),
            bool: None,
            int: None,
        },
        ValueKind::Bool => ValueRecord {
            kind: "bool".into(),
            text: None,
            bool: entry.value().as_bool(),
            int: None,
        },
        ValueKind::Int => ValueRecord {
            kind: "int".into(),
            text: None,
            bool: None,
            int: entry.value().as_int().map(|n| n.to_string()),
        },
    };
    Record {
        scope,
        key: entry.key().as_str().to_owned(),
        value,
        revision: entry.revision().to_string(),
    }
}

/// Restores items through validated domain construction. Any structural or
/// domain refusal is corruption; only the format mismatch is reported apart.
fn decode_document(data: &[u8]) -> Result<Items, Problem> {
    let document: Document =
        serde_json::from_slice(data).map_err(|err| Problem::Corrupt(err.to_string()))?;
    if document.format != FORMAT_VERSION {
        return Err(Problem::Unsupported);
    }
    let mut items = Items::new();
    for (index, record) in document.entries.into_iter().enumerate() {
        let entry = decode_record(record)
            .map_err(|reason| Problem::Corrupt(format!("entry {index}: {reason}")))?;
        let map_key = (entry.scope(), entry.key().clone());
        if items.insert(map_key, entry).is_some() {
            return Err(Problem::Corrupt(format!(
                "entry {index}: duplicate scope and key"
            )));
        }
    }
    Ok(items)
}

fn decode_record(record: Record) -> Result<Entry, &'static str> {
    let scope = match record.scope.kind.as_str() {
        "global" => Scope::global(),
        "workspace" => {
            let text = record.scope.workspace_id.ok_or("workspace id")?;
            Scope::for_workspace(Id::parse(&text).map_err(|_| "workspace id")?)
        }
        _ => return Err("scope kind"),
    };
    let key = Key::new(&record.key).map_err(|_| "key")?;
    let value = match record.value.kind.as_str() {
        "text" => Value::text(record.value.text.ok_or("text")?).map_err(|_| "text")?,
        "bool" => Value::boolean(record.value.bool.ok_or("bool")?),
        "int" => {
            let text = record.value.int.ok_or("int")?;
            if text.starts_with('+') {
                return Err("int");
            }
            Value::integer(text.parse().map_err(|_| "int")?)
        }
        _ => return Err("value kind"),
    };
    if record.revision.is_empty() || !record.revision.bytes().all(|b| b.is_ascii_digit()) {
        return Err("revision");
    }
    let revision: u64 = record.revision.parse().map_err(|_| "revision")?;
    Entry::restore(scope, key, value, revision).map_err(|_| "revision")
}

fn unavailable(path: &Path, cause: Failure) -> Failure {
    Failure::new(Kind::Unavailable, "preference storage is unavailable")
        .with_type("preferences.storage_unavailable")
        .with_detail("path", path.display().to_string())
        .with_source(cause)
}

fn poisoned() -> Failure {
    Failure::new(Kind::Internal, "preference store unavailable")
        .with_type("preferences.store_poisoned")
}
