//! Isolated, synchronized preference store implementing the command and
//! query store ports. State lasts only for the instance; root must select it
//! explicitly. Each conditional write runs the domain decision and its state
//! change under one write lock.
#![doc = include_str!("memory/CONTRACT.md")]
use std::collections::BTreeMap;
use std::sync::RwLock;

use crate::domains::preferences::app::{command, query};
use crate::domains::preferences::domain::{
    decide_remove, decide_replace, Entry, Expected, Key, RemoveOutcome, ReplaceOutcome, Scope,
    Value,
};
use crate::shared::errors::{Failure, Kind};

/// One independent in-process preference store.
pub(crate) struct Store {
    items: RwLock<BTreeMap<(Scope, Key), Entry>>,
}

impl Store {
    /// An empty instance. There is no shared default and no seed.
    pub(crate) fn new() -> Self {
        Self {
            items: RwLock::new(BTreeMap::new()),
        }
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
            items.insert(map_key, outcome.entry().clone());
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
            items.remove(&map_key);
        }
        Ok(outcome)
    }
}

fn poisoned() -> Failure {
    Failure::new(Kind::Internal, "preference store unavailable")
        .with_type("preferences.store_poisoned")
}

#[cfg(test)]
mod tests {
    use super::Store;
    use crate::domains::preferences::infra::contract;

    #[test]
    fn m01_fresh_is_empty() {
        contract::m01_fresh_is_empty(Store::new)
    }

    #[test]
    fn m02_create_then_read() {
        contract::m02_create_then_read(Store::new)
    }

    #[test]
    fn m03_duplicate_create_and_equal_replace() {
        contract::m03_duplicate_create_and_equal_replace(Store::new)
    }

    #[test]
    fn m04_revision_conflicts() {
        contract::m04_revision_conflicts(Store::new)
    }

    #[test]
    fn m05_replacement() {
        contract::m05_replacement(Store::new)
    }

    #[test]
    fn m06_remove_then_recreate() {
        contract::m06_remove_then_recreate(Store::new)
    }

    #[test]
    fn m07_deterministic_ordering() {
        contract::m07_deterministic_ordering(Store::new)
    }

    #[test]
    fn m08_scope_isolation() {
        contract::m08_scope_isolation(Store::new)
    }

    #[test]
    fn m09_independent_instances() {
        contract::m09_independent_instances(Store::new)
    }

    #[test]
    fn m10_output_isolation() {
        contract::m10_output_isolation(Store::new)
    }

    #[test]
    fn m11_concurrent_conditional_writes() {
        contract::m11_concurrent_conditional_writes(Store::new)
    }

    #[test]
    fn m12_fault_wrappers() {
        contract::m12_fault_wrappers(Store::new)
    }
}
