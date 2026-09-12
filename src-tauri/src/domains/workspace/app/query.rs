use super::port::WorkspaceStore;
use crate::domains::workspace::domain::{ListFilter, Workspace};
use crate::shared::{errors::Failure, id::Id};

pub(crate) struct Service<S> { store: S }
impl<S: WorkspaceStore> Service<S> {
    pub(crate) fn new(store: S) -> Self { Self { store } }
    pub(crate) fn read(&self, id: Id) -> Result<Option<Workspace>, Failure> { self.store.read(id) }
    pub(crate) fn list(&self, filter: ListFilter) -> Result<Vec<Workspace>, Failure> { self.store.list(filter) }
}
