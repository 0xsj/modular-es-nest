use super::port::WorkspaceStore;
use crate::domains::workspace::domain::{Expected, ForgetResult, MutationResult, RegisterResult};
use crate::shared::{errors::Failure, id::Id};
use std::time::SystemTime;

pub(crate) struct Service<S> { store: S }
impl<S: WorkspaceStore> Service<S> {
    pub(crate) fn new(store: S) -> Self { Self { store } }
    pub(crate) fn register(&self, id: Id, name: &str, location: &str, at: SystemTime) -> Result<RegisterResult, Failure> { self.store.register(id, name, location, at) }
    pub(crate) fn rename(&self, id: Id, name: &str, expected: Expected, at: SystemTime) -> Result<MutationResult, Failure> { self.store.rename(id, name, expected, at) }
    pub(crate) fn archive(&self, id: Id, expected: Expected, at: SystemTime) -> Result<MutationResult, Failure> { self.store.archive(id, expected, at) }
    pub(crate) fn restore(&self, id: Id, expected: Expected, at: SystemTime) -> Result<MutationResult, Failure> { self.store.restore(id, expected, at) }
    pub(crate) fn forget(&self, id: Id, expected: Expected) -> Result<ForgetResult, Failure> { self.store.forget(id, expected) }
}
