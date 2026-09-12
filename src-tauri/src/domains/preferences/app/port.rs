use crate::domains::preferences::domain::{Entry, Event, Expected, Key, RemoveResult, ReplaceResult, Scope, Value};
use crate::shared::errors::Failure;

pub(crate) trait PreferenceStore {
    fn read(&self, scope: Scope, key: Key) -> Result<Option<Entry>, Failure>;
    fn list(&self, scope: Scope) -> Result<Vec<Entry>, Failure>;
    fn replace(&self, scope: Scope, key: Key, value: Value, expected: Expected) -> Result<ReplaceResult, Failure>;
    fn remove(&self, scope: Scope, key: Key, expected: Expected) -> Result<RemoveResult, Failure>;
}

pub(crate) type PreferenceEvent = Event;
