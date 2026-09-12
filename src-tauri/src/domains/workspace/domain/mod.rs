use std::{fmt, time::{Duration, SystemTime, UNIX_EPOCH}};
use crate::shared::{errors::{Failure, Kind}, id::Id};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Status { Active, Archived }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ListFilter { All, ActiveOnly }
impl ListFilter { pub(crate) fn valid(self) -> bool { true } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Expected { Absent, Revision(u64) }
impl Expected { pub(crate) fn absent() -> Self { Self::Absent } pub(crate) fn revision(value: u64) -> Result<Self, Failure> { if value == 0 { Err(invalid("workspace.invalid_revision")) } else { Ok(Self::Revision(value)) } } pub(crate) fn valid(self) -> bool { !matches!(self, Self::Revision(0)) } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Workspace { pub(crate) id: Id, pub(crate) name: String, pub(crate) location: String, pub(crate) status: Status, pub(crate) revision: u64, pub(crate) created_at: SystemTime, pub(crate) updated_at: SystemTime }
impl Workspace { fn valid(&self) -> bool { !self.name.is_empty() && valid_name(&self.name) && valid_location(&self.location) && self.revision != 0 } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Event { pub(crate) name: &'static str, pub(crate) workspace: Id, pub(crate) revision: u64, pub(crate) status: Status, pub(crate) name_value: String, pub(crate) location: String }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChangeStatus { Changed, Unchanged }
impl ChangeStatus { pub(crate) fn is_changed(self) -> bool { self == Self::Changed } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MutationResult { pub(crate) status: ChangeStatus, pub(crate) workspace: Workspace, pub(crate) event: Option<Event> }
impl MutationResult { pub(crate) fn absent() -> Self { Self { status: ChangeStatus::Unchanged, workspace: Workspace::empty(), event: None } } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RegisterResult { pub(crate) workspace: Workspace, pub(crate) event: Event }
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ForgetResult { pub(crate) removed: bool, pub(crate) revision: u64, pub(crate) event: Option<Event> }
impl ForgetResult { pub(crate) fn absent() -> Self { Self { removed: false, revision: 0, event: None } } }
impl Workspace { fn empty() -> Self { panic!("absent workspace result must not be inspected") } }

pub(crate) fn register(id: Id, name: &str, location: &str, at: SystemTime) -> Result<RegisterResult, Failure> { if !valid_name(name) { return Err(invalid("workspace.invalid_name")); } if !valid_location(location) { return Err(invalid("workspace.invalid_location")); } let at = normalize_time(at)?; let workspace = Workspace { id, name: name.to_owned(), location: location.to_owned(), status: Status::Active, revision: 1, created_at: at, updated_at: at }; Ok(RegisterResult { workspace, event: Event { name: "workspace.registered", workspace: id, revision: 1, status: Status::Active, name_value: name.to_owned(), location: location.to_owned() } }) }
pub(crate) fn rename(current: Workspace, name: &str, expected: Expected, at: SystemTime) -> Result<MutationResult, Failure> { validate_current(&current, expected)?; if !valid_name(name) { return Err(invalid("workspace.invalid_name")); } if current.name == name { return Ok(MutationResult { status: ChangeStatus::Unchanged, workspace: current, event: None }); } let revision = next_revision(current.revision)?; let mut next = current; next.name = name.to_owned(); next.revision = revision; next.updated_at = normalize_time(at)?; Ok(changed(next, "workspace.renamed")) }
pub(crate) fn archive(current: Workspace, expected: Expected, at: SystemTime) -> Result<MutationResult, Failure> { validate_current(&current, expected)?; if current.status == Status::Archived { return Ok(MutationResult { status: ChangeStatus::Unchanged, workspace: current, event: None }); } let revision = next_revision(current.revision)?; let mut next = current; next.status = Status::Archived; next.revision = revision; next.updated_at = normalize_time(at)?; Ok(changed(next, "workspace.archived")) }
pub(crate) fn restore(current: Workspace, expected: Expected, at: SystemTime) -> Result<MutationResult, Failure> { validate_current(&current, expected)?; if current.status == Status::Active { return Ok(MutationResult { status: ChangeStatus::Unchanged, workspace: current, event: None }); } let revision = next_revision(current.revision)?; let mut next = current; next.status = Status::Active; next.revision = revision; next.updated_at = normalize_time(at)?; Ok(changed(next, "workspace.restored")) }
pub(crate) fn forget(current: Workspace, expected: Expected) -> Result<ForgetResult, Failure> { validate_current(&current, expected)?; if current.status != Status::Archived { return Err(invalid("workspace.active_forget")); } let revision = next_revision(current.revision)?; Ok(ForgetResult { removed: true, revision, event: Some(Event { name: "workspace.forgotten", workspace: current.id, revision, status: Status::Archived, name_value: current.name, location: current.location }) }) }
fn changed(workspace: Workspace, name: &'static str) -> MutationResult { MutationResult { status: ChangeStatus::Changed, event: Some(Event { name, workspace: workspace.id, revision: workspace.revision, status: workspace.status, name_value: workspace.name.clone(), location: workspace.location.clone() }), workspace } }
fn validate_current(current: &Workspace, expected: Expected) -> Result<(), Failure> { if !current.valid() { return Err(invalid("workspace.invalid_record")); } if !expected.valid() { return Err(invalid("workspace.invalid_revision")); } if !matches!(expected, Expected::Revision(revision) if revision == current.revision) { return Err(conflict()); } Ok(()) }
fn valid_name(value: &str) -> bool { let mut chars = value.chars(); let Some(first) = chars.next() else { return false }; if first.is_whitespace() || first.is_control() { return false }; let mut last = first; let mut count = 1; for ch in chars { if ch.is_control() { return false }; count += 1; last = ch; } count <= 120 && !last.is_whitespace() }
fn valid_location(value: &str) -> bool { if value.is_empty() || value.contains('\0') { return false }; value.starts_with('/') || value.starts_with("\\\\") || (value.len() >= 3 && value.as_bytes()[0].is_ascii_alphabetic() && value.as_bytes()[1] == b':' && matches!(value.as_bytes()[2], b'/' | b'\\')) }
fn normalize_time(value: SystemTime) -> Result<SystemTime, Failure> { let duration = value.duration_since(UNIX_EPOCH).map_err(|_| invalid("workspace.invalid_time"))?; let ms = duration.as_millis(); if ms > u64::MAX as u128 { return Err(invalid("workspace.invalid_time")); } Ok(UNIX_EPOCH + Duration::from_millis(ms as u64)) }
fn next_revision(value: u64) -> Result<u64, Failure> { value.checked_add(1).ok_or_else(|| invalid("workspace.revision_exhausted")) }
fn invalid(typ: &'static str) -> Failure { Failure::new(Kind::Invalid, "invalid workspace").with_type(typ) }
fn conflict() -> Failure { Failure::new(Kind::Conflict, "workspace changed").with_type("workspace.conflict") }

impl fmt::Display for Status { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(match self { Self::Active => "active", Self::Archived => "archived" }) } }
