//! File-backed Workspace registry. Reads are loaded once, and every changed
//! decision replaces the complete document before updating memory.
#![doc = include_str!("persistence/CONTRACT.md")]

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::RwLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::domains::workspace::app::{command, query};
use crate::domains::workspace::domain::{
    self, Expected, ListFilter, MutationOutcome, Registered, Status, Workspace,
};
use crate::shared::errors::{Failure, Kind};
use crate::shared::fileio;
use crate::shared::id::Id;

#[cfg(test)]
mod tests;

const FORMAT_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    format: u32,
    workspaces: Vec<Record>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    id: String,
    name: String,
    location: String,
    status: String,
    revision: String,
    created_at: String,
    updated_at: String,
}

type Items = HashMap<Id, Workspace>;

/// One file-backed Workspace registry. The parent directory is owned by root.
pub(crate) struct Store {
    path: PathBuf,
    items: RwLock<Items>,
}

impl Store {
    /// A missing file is an empty registry; invalid or unreadable state
    /// refuses composition rather than silently starting empty.
    pub(crate) fn open(path: &Path) -> Result<Self, Failure> {
        let items = match fileio::read(path).map_err(|err| unavailable(path, err))? {
            None => Items::new(),
            Some(data) => decode_document(&data).map_err(|problem| match problem {
                Problem::Unsupported => Failure::new(
                    Kind::Unavailable,
                    "workspace storage format is not supported",
                )
                .with_type("workspace.storage_unsupported")
                .with_detail("path", path.display().to_string()),
                Problem::Corrupt(reason) => {
                    Failure::new(Kind::Unavailable, "workspace storage is corrupt")
                        .with_type("workspace.storage_corrupt")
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

    fn mutate(
        &self,
        id: Id,
        decide: impl FnOnce(&Workspace, &Items) -> Result<MutationOutcome, Failure>,
    ) -> Result<Option<MutationOutcome>, Failure> {
        let mut items = self.items.write().map_err(|_| poisoned())?;
        let Some(current) = items.get(&id).cloned() else {
            return Ok(None);
        };
        let outcome = decide(&current, &items)?;
        if outcome.is_changed() {
            let mut next = items.clone();
            next.insert(id, outcome.workspace().clone());
            self.persist(&next)?;
            *items = next;
        }
        Ok(Some(outcome))
    }
}

impl command::Store for Store {
    fn register(
        &self,
        id: Id,
        name: &str,
        location: &str,
        at: SystemTime,
    ) -> Result<Registered, Failure> {
        let mut items = self.items.write().map_err(|_| poisoned())?;
        if items.contains_key(&id) {
            return Err(conflict("workspace.id_taken"));
        }
        if active_location_taken(&items, location, id) {
            return Err(conflict("workspace.location_taken"));
        }
        let result = domain::register(id, name, location, at)?;
        let mut next = items.clone();
        next.insert(id, result.workspace.clone());
        self.persist(&next)?;
        *items = next;
        Ok(result)
    }

    fn rename(
        &self,
        id: Id,
        name: &str,
        expected: Expected,
        at: SystemTime,
    ) -> Result<Option<MutationOutcome>, Failure> {
        self.mutate(id, |current, _| domain::rename(current, name, expected, at))
    }

    fn archive(
        &self,
        id: Id,
        expected: Expected,
        at: SystemTime,
    ) -> Result<Option<MutationOutcome>, Failure> {
        self.mutate(id, |current, _| domain::archive(current, expected, at))
    }

    fn restore(
        &self,
        id: Id,
        expected: Expected,
        at: SystemTime,
    ) -> Result<Option<MutationOutcome>, Failure> {
        self.mutate(id, |current, items| {
            if current.status() == Status::Archived
                && active_location_taken(items, current.location(), id)
            {
                return Err(conflict("workspace.location_taken"));
            }
            domain::restore(current, expected, at)
        })
    }

    fn forget(
        &self,
        id: Id,
        expected: Expected,
    ) -> Result<Option<crate::domains::workspace::domain::Forgotten>, Failure> {
        let mut items = self.items.write().map_err(|_| poisoned())?;
        let Some(current) = items.get(&id) else {
            return Ok(None);
        };
        let outcome = domain::forget(current, expected)?;
        let mut next = items.clone();
        next.remove(&id);
        self.persist(&next)?;
        *items = next;
        Ok(Some(outcome))
    }
}

impl query::Store for Store {
    fn read(&self, id: Id) -> Result<Option<Workspace>, Failure> {
        Ok(self.items.read().map_err(|_| poisoned())?.get(&id).cloned())
    }

    fn list(&self, filter: ListFilter) -> Result<Vec<Workspace>, Failure> {
        let items = self.items.read().map_err(|_| poisoned())?;
        let mut result: Vec<_> = items
            .values()
            .filter(|workspace| filter == ListFilter::All || workspace.status() == Status::Active)
            .cloned()
            .collect();
        result.sort_by_key(|workspace| workspace.id().to_string());
        Ok(result)
    }
}

fn active_location_taken(items: &Items, location: &str, except: Id) -> bool {
    items.iter().any(|(other, workspace)| {
        *other != except && workspace.status() == Status::Active && workspace.location() == location
    })
}

fn encode_document(items: &Items) -> Result<Vec<u8>, Failure> {
    let mut workspaces: Vec<_> = items.values().map(encode_record).collect();
    workspaces.sort_by(|left, right| left.id.cmp(&right.id));
    let document = Document {
        format: FORMAT_VERSION,
        workspaces,
    };
    let mut data = serde_json::to_vec(&document).map_err(|err| {
        Failure::new(Kind::Internal, "workspace document could not be encoded").with_source(err)
    })?;
    data.push(b'\n');
    Ok(data)
}

fn encode_record(workspace: &Workspace) -> Record {
    Record {
        id: workspace.id().to_string(),
        name: workspace.name().to_owned(),
        location: workspace.location().to_owned(),
        status: workspace.status().as_str().to_owned(),
        revision: workspace.revision().to_string(),
        created_at: encode_millis(workspace.created_at()).expect("domain timestamps are valid"),
        updated_at: encode_millis(workspace.updated_at()).expect("domain timestamps are valid"),
    }
}

enum Problem {
    Unsupported,
    Corrupt(String),
}

fn decode_document(data: &[u8]) -> Result<Items, Problem> {
    let document: Document =
        serde_json::from_slice(data).map_err(|err| Problem::Corrupt(err.to_string()))?;
    if document.format != FORMAT_VERSION {
        return Err(Problem::Unsupported);
    }
    let mut items = Items::new();
    for (index, record) in document.workspaces.into_iter().enumerate() {
        let workspace = decode_record(record)
            .map_err(|reason| Problem::Corrupt(format!("workspace {index}: {reason}")))?;
        if active_location_taken(&items, workspace.location(), workspace.id()) {
            return Err(Problem::Corrupt(format!(
                "workspace {index}: duplicate active location"
            )));
        }
        if items.insert(workspace.id(), workspace).is_some() {
            return Err(Problem::Corrupt(format!("workspace {index}: duplicate id")));
        }
    }
    Ok(items)
}

fn decode_record(record: Record) -> Result<Workspace, &'static str> {
    let id = Id::parse(&record.id).map_err(|_| "id")?;
    let status = match record.status.as_str() {
        "active" => Status::Active,
        "archived" => Status::Archived,
        _ => return Err("status"),
    };
    let revision = parse_positive_u64(&record.revision).ok_or("revision")?;
    let created_at = decode_millis(&record.created_at).ok_or("created_at")?;
    let updated_at = decode_millis(&record.updated_at).ok_or("updated_at")?;
    Workspace::rebuild(
        id,
        &record.name,
        &record.location,
        status,
        revision,
        created_at,
        updated_at,
    )
    .map_err(|_| "workspace")
}

fn parse_positive_u64(value: &str) -> Option<u64> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok().filter(|value| *value > 0)
}

fn encode_millis(value: SystemTime) -> Result<String, &'static str> {
    value
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|duration| u64::try_from(duration.as_millis()).ok())
        .map(|millis| millis.to_string())
        .ok_or("timestamp")
}

fn decode_millis(value: &str) -> Option<SystemTime> {
    parse_positive_or_zero_u64(value)
        .and_then(|millis| UNIX_EPOCH.checked_add(Duration::from_millis(millis)))
}

fn parse_positive_or_zero_u64(value: &str) -> Option<u64> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

fn unavailable(path: &Path, cause: Failure) -> Failure {
    Failure::new(Kind::Unavailable, "workspace storage is unavailable")
        .with_type("workspace.storage_unavailable")
        .with_detail("path", path.display().to_string())
        .with_source(cause)
}

fn conflict(error_type: &'static str) -> Failure {
    Failure::new(Kind::Conflict, "workspace already registered").with_type(error_type)
}

fn poisoned() -> Failure {
    Failure::new(Kind::Internal, "workspace store unavailable")
        .with_type("workspace.store_poisoned")
}
