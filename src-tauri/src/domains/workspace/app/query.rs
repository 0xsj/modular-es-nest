//! Workspace reads and the consumer-owned query port.
use std::sync::Arc;

use crate::domains::workspace::domain::{ListFilter, Workspace};
use crate::shared::{
    errors::{Context, Failure},
    id::Id,
};

pub(crate) type Error = Context<Failure>;

/// Read capability. Absence is a successful `None`; list returns an empty
/// vector when no records match.
pub(crate) trait Store {
    fn read(&self, id: Id) -> Result<Option<Workspace>, Failure>;
    fn list(&self, filter: ListFilter) -> Result<Vec<Workspace>, Failure>;
}

impl<S: Store + ?Sized> Store for &S {
    fn read(&self, id: Id) -> Result<Option<Workspace>, Failure> {
        (**self).read(id)
    }
    fn list(&self, filter: ListFilter) -> Result<Vec<Workspace>, Failure> {
        (**self).list(filter)
    }
}

impl<S: Store + ?Sized> Store for Arc<S> {
    fn read(&self, id: Id) -> Result<Option<Workspace>, Failure> {
        (**self).read(id)
    }
    fn list(&self, filter: ListFilter) -> Result<Vec<Workspace>, Failure> {
        (**self).list(filter)
    }
}

impl<S: Store + ?Sized> Store for Box<S> {
    fn read(&self, id: Id) -> Result<Option<Workspace>, Failure> {
        (**self).read(id)
    }
    fn list(&self, filter: ListFilter) -> Result<Vec<Workspace>, Failure> {
        (**self).list(filter)
    }
}

pub(crate) struct Service<S> {
    store: S,
}

impl<S: Store> Service<S> {
    pub(crate) fn new(store: S) -> Self {
        Self { store }
    }

    pub(crate) fn read(&self, id: Id) -> Result<Option<Workspace>, Error> {
        self.store
            .read(id)
            .map_err(|failure| Context::new("workspace.read", failure))
    }

    pub(crate) fn list(&self, filter: ListFilter) -> Result<Vec<Workspace>, Error> {
        self.store
            .list(filter)
            .map_err(|failure| Context::new("workspace.list", failure))
    }
}
