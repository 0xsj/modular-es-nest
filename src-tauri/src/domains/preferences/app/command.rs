use super::port::PreferenceStore;
use crate::domains::preferences::domain::{Expected, Key, RemoveResult, ReplaceResult, Scope, Value};
use crate::shared::errors::{Failure, Kind};

pub(crate) struct Service<S> { store: S }

impl<S: PreferenceStore> Service<S> {
    pub(crate) fn new(store: S) -> Self { Self { store } }
    pub(crate) fn replace(&self, scope: Scope, key: Key, value: Value, expected: Expected) -> Result<ReplaceResult, Failure> {
        if !scope.valid() || !key.valid() || !value.valid() || !expected.valid() { return Err(invalid_command()); }
        self.store.replace(scope, key, value, expected)
    }
    pub(crate) fn remove(&self, scope: Scope, key: Key, expected: Expected) -> Result<RemoveResult, Failure> {
        if !scope.valid() || !key.valid() || !expected.valid() { return Err(invalid_command()); }
        self.store.remove(scope, key, expected)
    }
}
fn invalid_command() -> Failure { Failure::new(Kind::Invalid, "invalid preference command").with_type("preferences.invalid_command") }
