use std::collections::BTreeMap;
use std::sync::RwLock;

use crate::domains::preferences::app::port::PreferenceStore;
use crate::domains::preferences::domain::{decide_remove, decide_replace, Entry, Expected, Key, RemoveResult, ReplaceResult, Scope, Value};
use crate::shared::errors::{Failure, Kind};

pub(crate) struct Store { items: RwLock<BTreeMap<(String, Key), Entry>> }

impl Store { pub(crate) fn new() -> Self { Self { items: RwLock::new(BTreeMap::new()) } } }

impl PreferenceStore for Store {
    fn read(&self, scope: Scope, key: Key) -> Result<Option<Entry>, Failure> {
        if !scope.valid() || !key.valid() { return Err(invalid_input()); }
        Ok(self.items.read().map_err(|_| poisoned())?.get(&(scope.to_string(), key)).cloned())
    }
    fn list(&self, scope: Scope) -> Result<Vec<Entry>, Failure> {
        if !scope.valid() { return Err(invalid_input()); }
        let prefix = scope.to_string();
        Ok(self.items.read().map_err(|_| poisoned())?.iter().filter(|((s, _), _)| *s == prefix).map(|(_, entry)| entry.clone()).collect())
    }
    fn replace(&self, scope: Scope, key: Key, value: Value, expected: Expected) -> Result<ReplaceResult, Failure> {
        if !scope.valid() || !key.valid() || !value.valid() || !expected.valid() { return Err(invalid_input()); }
        let mut items = self.items.write().map_err(|_| poisoned())?;
        let map_key = (scope.to_string(), key);
        let current = items.get(&map_key);
        let result = decide_replace(current, scope, key, value, expected)?;
        if result.status.is_changed() { items.insert(map_key, result.entry.clone()); }
        Ok(result)
    }
    fn remove(&self, scope: Scope, key: Key, expected: Expected) -> Result<RemoveResult, Failure> {
        if !scope.valid() || !key.valid() || !expected.valid() { return Err(invalid_input()); }
        let mut items = self.items.write().map_err(|_| poisoned())?;
        let map_key = (scope.to_string(), key);
        let current = items.get(&map_key);
        let result = decide_remove(current, scope, key, expected)?;
        if result.removed { items.remove(&map_key); }
        Ok(result)
    }
}
fn invalid_input() -> Failure { Failure::new(Kind::Invalid, "invalid preference input").with_type("preferences.invalid_input") }
fn poisoned() -> Failure { Failure::new(Kind::Internal, "preference store unavailable").with_type("preferences.store_poisoned") }
