use std::collections::HashMap;
use std::sync::RwLock;
use std::time::SystemTime;

use crate::domains::workspace::app::port::WorkspaceStore;
use crate::domains::workspace::domain::{self, Expected, ForgetResult, ListFilter, MutationResult, RegisterResult, Workspace};
use crate::shared::{errors::{Failure, Kind}, id::Id};

pub(crate) struct Store { items: RwLock<HashMap<Id, Workspace>> }
impl Store { pub(crate) fn new() -> Self { Self { items: RwLock::new(HashMap::new()) } } }

impl WorkspaceStore for Store {
    fn register(&self, id: Id, name: &str, location: &str, at: SystemTime) -> Result<RegisterResult, Failure> {
        let mut items = self.items.write().map_err(|_| poisoned())?;
        if items.contains_key(&id) || items.values().any(|w| w.status == domain::Status::Active && w.location == location) { return Err(conflict()); }
        let result = domain::register(id, name, location, at)?;
        items.insert(id, result.workspace.clone());
        Ok(result)
    }
    fn read(&self, id: Id) -> Result<Option<Workspace>, Failure> { Ok(self.items.read().map_err(|_| poisoned())?.get(&id).cloned()) }
    fn list(&self, filter: ListFilter) -> Result<Vec<Workspace>, Failure> {
        if !filter.valid() { return Err(invalid_input()); }
        let mut result: Vec<_> = self.items.read().map_err(|_| poisoned())?.values().filter(|w| filter == ListFilter::All || w.status == domain::Status::Active).cloned().collect();
        result.sort_by_key(|w| w.id.to_string());
        Ok(result)
    }
    fn rename(&self, id: Id, name: &str, expected: Expected, at: SystemTime) -> Result<MutationResult, Failure> { self.mutate(id, expected, |current| domain::rename(current, name, expected, at)) }
    fn archive(&self, id: Id, expected: Expected, at: SystemTime) -> Result<MutationResult, Failure> { self.mutate(id, expected, |current| domain::archive(current, expected, at)) }
    fn restore(&self, id: Id, expected: Expected, at: SystemTime) -> Result<MutationResult, Failure> {
        let mut items = self.items.write().map_err(|_| poisoned())?;
        let Some(current) = items.get(&id).cloned() else { return Ok(MutationResult::absent()); };
        if current.status == domain::Status::Archived && items.iter().any(|(other, w)| *other != id && w.status == domain::Status::Active && w.location == current.location) { return Err(conflict()); }
        let result = domain::restore(current, expected, at)?;
        if result.status.is_changed() { items.insert(id, result.workspace.clone()); }
        Ok(result)
    }
    fn forget(&self, id: Id, expected: Expected) -> Result<ForgetResult, Failure> { let mut items = self.items.write().map_err(|_| poisoned())?; let Some(current) = items.get(&id).cloned() else { return Ok(ForgetResult::absent()); }; let result = domain::forget(current, expected)?; if result.removed { items.remove(&id); } Ok(result) }
}
impl Store {
    fn mutate<F>(&self, id: Id, expected: Expected, f: F) -> Result<MutationResult, Failure> where F: FnOnce(Workspace) -> Result<MutationResult, Failure> { let mut items = self.items.write().map_err(|_| poisoned())?; let Some(current) = items.get(&id).cloned() else { return Ok(MutationResult::absent()); }; let result = f(current)?; if result.status.is_changed() { items.insert(id, result.workspace.clone()); } Ok(result) }
}
fn invalid_input() -> Failure { Failure::new(Kind::Invalid, "invalid workspace input").with_type("workspace.invalid_input") }
fn conflict() -> Failure { Failure::new(Kind::Conflict, "workspace changed").with_type("workspace.conflict") }
fn poisoned() -> Failure { Failure::new(Kind::Internal, "workspace store unavailable").with_type("workspace.store_poisoned") }
