use super::port::PreferenceStore;
use crate::domains::preferences::domain::{Entry, Key, Scope};
use crate::shared::errors::{Failure, Kind};

pub(crate) struct Service<S> { store: S }

impl<S: PreferenceStore> Service<S> {
    pub(crate) fn new(store: S) -> Self { Self { store } }
    pub(crate) fn read(&self, scope: Scope, key: Key) -> Result<Option<Entry>, Failure> {
        if !scope.valid() || !key.valid() { return Err(invalid_query()); }
        self.store.read(scope, key)
    }
    pub(crate) fn list(&self, scope: Scope) -> Result<Vec<Entry>, Failure> {
        if !scope.valid() { return Err(invalid_query()); }
        self.store.list(scope)
    }
}
fn invalid_query() -> Failure { Failure::new(Kind::Invalid, "invalid preference query").with_type("preferences.invalid_query") }
