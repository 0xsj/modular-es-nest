//! Pure Workspace vocabulary and lifecycle decisions: register, rename,
//! archive, restore and forget. Reads no clock or filesystem and generates
//! no ID; callers supply the ID, the timestamp and a canonical location.
#![doc = include_str!("CONTRACT.md")]

use std::fmt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::shared::{
    errors::{Failure, Kind},
    id::Id,
};

#[cfg(test)]
mod tests;

pub(crate) const REGISTERED_EVENT: &str = "workspace.registered";
pub(crate) const RENAMED_EVENT: &str = "workspace.renamed";
pub(crate) const ARCHIVED_EVENT: &str = "workspace.archived";
pub(crate) const RESTORED_EVENT: &str = "workspace.restored";
pub(crate) const FORGOTTEN_EVENT: &str = "workspace.forgotten";

const MAX_NAME_LENGTH: usize = 120;

/// Lifecycle state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    Active,
    Archived,
}

impl Status {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Archived => "archived",
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Which workspaces a list should return.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ListFilter {
    All,
    ActiveOnly,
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
            return Err(invalid("workspace.invalid_revision"));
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

/// Registry metadata. Fields are private; adapters rebuild a workspace
/// through `rebuild`. Timestamps are UTC millisecond instants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Workspace {
    id: Id,
    name: String,
    location: String,
    status: Status,
    revision: u64,
    created_at: SystemTime,
    updated_at: SystemTime,
}

impl Workspace {
    /// Validated construction for adapters decoding stored records.
    pub(crate) fn rebuild(
        id: Id,
        name: &str,
        location: &str,
        status: Status,
        revision: u64,
        created_at: SystemTime,
        updated_at: SystemTime,
    ) -> Result<Self, Failure> {
        validate_identity(name, location)?;
        if revision == 0 {
            return Err(invalid("workspace.invalid_revision"));
        }
        Ok(Self {
            id,
            name: name.to_owned(),
            location: location.to_owned(),
            status,
            revision,
            created_at: normalize(created_at)?,
            updated_at: normalize(updated_at)?,
        })
    }

    pub(crate) fn id(&self) -> Id {
        self.id
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn location(&self) -> &str {
        &self.location
    }

    pub(crate) fn status(&self) -> Status {
        self.status
    }

    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }

    pub(crate) fn created_at(&self) -> SystemTime {
        self.created_at
    }

    pub(crate) fn updated_at(&self) -> SystemTime {
        self.updated_at
    }
}

/// A returned fact describing a transition the caller should commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Event {
    pub(crate) name: &'static str,
    pub(crate) workspace: Id,
    pub(crate) revision: u64,
    pub(crate) title: String,
    pub(crate) location: String,
    pub(crate) status: Status,
}

/// Outcome of rename, archive and restore.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum MutationOutcome {
    Changed { workspace: Workspace, event: Event },
    Unchanged { workspace: Workspace },
}

impl MutationOutcome {
    pub(crate) fn workspace(&self) -> &Workspace {
        match self {
            Self::Changed { workspace, .. } | Self::Unchanged { workspace } => workspace,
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

/// A new active workspace and its event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Registered {
    pub(crate) workspace: Workspace,
    pub(crate) event: Event,
}

/// The removal revision and its event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Forgotten {
    pub(crate) revision: u64,
    pub(crate) event: Event,
}

/// Validates inputs and returns the active workspace at revision 1.
pub(crate) fn register(
    id: Id,
    name: &str,
    location: &str,
    at: SystemTime,
) -> Result<Registered, Failure> {
    validate_identity(name, location)?;
    let instant = normalize(at)?;
    let workspace = Workspace {
        id,
        name: name.to_owned(),
        location: location.to_owned(),
        status: Status::Active,
        revision: 1,
        created_at: instant,
        updated_at: instant,
    };
    let event = event(REGISTERED_EVENT, &workspace);
    Ok(Registered { workspace, event })
}

/// Changes the display name; the same name is Unchanged.
pub(crate) fn rename(
    current: &Workspace,
    name: &str,
    expected: Expected,
    at: SystemTime,
) -> Result<MutationOutcome, Failure> {
    if !valid_name(name) {
        return Err(invalid("workspace.invalid_name"));
    }
    validate_current(current, expected)?;
    if current.name == name {
        return Ok(MutationOutcome::Unchanged {
            workspace: current.clone(),
        });
    }
    let revision = next_revision(current.revision)?;
    let mut next = current.clone();
    next.name = name.to_owned();
    next.revision = revision;
    next.updated_at = normalize(at)?;
    Ok(changed(next, RENAMED_EVENT))
}

/// Hides a workspace from the active list; already archived is Unchanged.
pub(crate) fn archive(
    current: &Workspace,
    expected: Expected,
    at: SystemTime,
) -> Result<MutationOutcome, Failure> {
    transition(current, expected, at, Status::Archived, ARCHIVED_EVENT)
}

/// Returns an archived workspace to active; already active is Unchanged.
pub(crate) fn restore(
    current: &Workspace,
    expected: Expected,
    at: SystemTime,
) -> Result<MutationOutcome, Failure> {
    transition(current, expected, at, Status::Active, RESTORED_EVENT)
}

/// Removes registry metadata; only an archived workspace may be forgotten.
pub(crate) fn forget(current: &Workspace, expected: Expected) -> Result<Forgotten, Failure> {
    validate_current(current, expected)?;
    if current.status != Status::Archived {
        return Err(
            Failure::new(Kind::Conflict, "active workspace cannot be forgotten")
                .with_type("workspace.active_forget"),
        );
    }
    let revision = next_revision(current.revision)?;
    let mut forgotten = current.clone();
    forgotten.revision = revision;
    Ok(Forgotten {
        revision,
        event: event(FORGOTTEN_EVENT, &forgotten),
    })
}

fn transition(
    current: &Workspace,
    expected: Expected,
    at: SystemTime,
    target: Status,
    name: &'static str,
) -> Result<MutationOutcome, Failure> {
    validate_current(current, expected)?;
    if current.status == target {
        return Ok(MutationOutcome::Unchanged {
            workspace: current.clone(),
        });
    }
    let revision = next_revision(current.revision)?;
    let mut next = current.clone();
    next.status = target;
    next.revision = revision;
    next.updated_at = normalize(at)?;
    Ok(changed(next, name))
}

fn changed(workspace: Workspace, name: &'static str) -> MutationOutcome {
    let event = event(name, &workspace);
    MutationOutcome::Changed { workspace, event }
}

fn event(name: &'static str, workspace: &Workspace) -> Event {
    Event {
        name,
        workspace: workspace.id,
        revision: workspace.revision,
        title: workspace.name.clone(),
        location: workspace.location.clone(),
        status: workspace.status,
    }
}

fn validate_identity(name: &str, location: &str) -> Result<(), Failure> {
    if !valid_name(name) {
        return Err(invalid("workspace.invalid_name"));
    }
    if !valid_location(location) {
        return Err(invalid("workspace.invalid_location"));
    }
    Ok(())
}

fn validate_current(current: &Workspace, expected: Expected) -> Result<(), Failure> {
    if !expected.matches(current.revision) {
        return Err(conflict());
    }
    Ok(())
}

fn valid_name(value: &str) -> bool {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if first.is_whitespace() || first.is_control() {
        return false;
    }
    let mut count = 1;
    let mut last = first;
    for ch in chars {
        if ch.is_control() {
            return false;
        }
        count += 1;
        last = ch;
    }
    count <= MAX_NAME_LENGTH && !last.is_whitespace()
}

fn valid_location(value: &str) -> bool {
    if value.is_empty() || value.contains('\0') {
        return false;
    }
    if value.starts_with('/') || value.starts_with("\\\\") {
        return true;
    }
    let bytes = value.as_bytes();
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'/' | b'\\')
}

/// Truncates to whole milliseconds; instants before the epoch are refused.
fn normalize(value: SystemTime) -> Result<SystemTime, Failure> {
    let since = value
        .duration_since(UNIX_EPOCH)
        .map_err(|_| invalid("workspace.invalid_time"))?;
    let millis = u64::try_from(since.as_millis()).map_err(|_| invalid("workspace.invalid_time"))?;
    Ok(UNIX_EPOCH + Duration::from_millis(millis))
}

fn next_revision(current: u64) -> Result<u64, Failure> {
    current.checked_add(1).ok_or_else(|| {
        Failure::new(Kind::Conflict, "workspace revision exhausted")
            .with_type("workspace.revision_exhausted")
    })
}

fn invalid(error_type: &'static str) -> Failure {
    Failure::new(Kind::Invalid, "invalid workspace input").with_type(error_type)
}

fn conflict() -> Failure {
    Failure::new(Kind::Conflict, "workspace revision conflict").with_type("workspace.conflict")
}
