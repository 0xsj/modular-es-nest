//! In-memory Workspace registry. Each instance is isolated and synchronizes
//! uniqueness and revision decisions under one write lock.
use std::collections::HashMap;
use std::sync::RwLock;
use std::time::SystemTime;

use crate::domains::workspace::app::{command, query};
use crate::domains::workspace::domain::{
    self, Expected, Forgotten, ListFilter, MutationOutcome, Registered, Status, Workspace,
};
use crate::shared::{
    errors::{Failure, Kind},
    id::Id,
};

pub(crate) struct Store {
    items: RwLock<HashMap<Id, Workspace>>,
}

impl Store {
    pub(crate) fn new() -> Self {
        Self {
            items: RwLock::new(HashMap::new()),
        }
    }

    /// Runs one decision under the write lock and commits a change.
    fn mutate(
        &self,
        id: Id,
        decide: impl FnOnce(&Workspace, &HashMap<Id, Workspace>) -> Result<MutationOutcome, Failure>,
    ) -> Result<Option<MutationOutcome>, Failure> {
        let mut items = self.items.write().map_err(|_| poisoned())?;
        let Some(current) = items.get(&id).cloned() else {
            return Ok(None);
        };
        let outcome = decide(&current, &items)?;
        if outcome.is_changed() {
            items.insert(id, outcome.workspace().clone());
        }
        Ok(Some(outcome))
    }
}

fn active_location_taken(items: &HashMap<Id, Workspace>, location: &str, except: Id) -> bool {
    items.iter().any(|(other, w)| {
        *other != except && w.status() == Status::Active && w.location() == location
    })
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
        items.insert(id, result.workspace.clone());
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

    fn forget(&self, id: Id, expected: Expected) -> Result<Option<Forgotten>, Failure> {
        let mut items = self.items.write().map_err(|_| poisoned())?;
        let Some(current) = items.get(&id) else {
            return Ok(None);
        };
        let outcome = domain::forget(current, expected)?;
        items.remove(&id);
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
            .filter(|w| filter == ListFilter::All || w.status() == Status::Active)
            .cloned()
            .collect();
        result.sort_by_key(|w| w.id().to_string());
        Ok(result)
    }
}

fn conflict(error_type: &'static str) -> Failure {
    Failure::new(Kind::Conflict, "workspace already registered").with_type(error_type)
}

fn poisoned() -> Failure {
    Failure::new(Kind::Internal, "workspace store unavailable")
        .with_type("workspace.store_poisoned")
}

#[cfg(test)]
mod tests {
    use super::Store;
    use crate::domains::workspace::infra::contract;

    #[test]
    fn wm01_fresh_is_empty() {
        contract::wm01_fresh(Store::new);
    }
    #[test]
    fn wm02_register_read_list() {
        contract::wm02_register_read_list(Store::new);
    }
    #[test]
    fn wm03_location_uniqueness_and_restore_collision() {
        contract::wm03_location_uniqueness_and_restore_collision(Store::new);
    }
    #[test]
    fn wm04_lifecycle_and_revision_conflict() {
        contract::wm04_lifecycle_and_revision_conflict(Store::new);
    }
    #[test]
    fn wm05_absence_and_invalid_input() {
        contract::wm05_absence_and_invalid_input(Store::new);
    }
    #[test]
    fn wm06_deterministic_order_and_filters() {
        contract::wm06_deterministic_order_and_filters(Store::new);
    }
    #[test]
    fn wm07_independent_instances() {
        contract::wm07_independent_instances(Store::new);
    }
    #[test]
    fn wm08_output_isolation() {
        contract::wm08_output_isolation(Store::new);
    }
    #[test]
    fn wm09_concurrent_registers() {
        contract::wm09_concurrent_registers(Store::new);
    }
    #[test]
    fn wm10_concurrent_conditional_renames() {
        contract::wm10_concurrent_conditional_renames(Store::new);
    }
}
