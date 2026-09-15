//! Preference reads and the read port they consume. `resolve` merges a
//! caller-supplied fallback and never writes.
use crate::domains::preferences::domain::{Entry, Key, Scope, Value};
use crate::shared::errors::{Context, Failure};
use std::sync::Arc;

/// Failures leave the service annotated with the operation name.
pub(crate) type Error = Context<Failure>;

/// Read capability. `read` reports found-or-absent distinctly from failure;
/// `list` returns entries sorted by key.
pub(crate) trait Store {
    fn read(&self, scope: Scope, key: &Key) -> Result<Option<Entry>, Failure>;
    fn list(&self, scope: Scope) -> Result<Vec<Entry>, Failure>;
}

impl<S: Store + ?Sized> Store for &S {
    fn read(&self, scope: Scope, key: &Key) -> Result<Option<Entry>, Failure> {
        (**self).read(scope, key)
    }

    fn list(&self, scope: Scope) -> Result<Vec<Entry>, Failure> {
        (**self).list(scope)
    }
}

/// A store shared by ownership, as a native host's managed state requires.
impl<S: Store + ?Sized> Store for Arc<S> {
    fn read(&self, scope: Scope, key: &Key) -> Result<Option<Entry>, Failure> {
        (**self).read(scope, key)
    }

    fn list(&self, scope: Scope) -> Result<Vec<Entry>, Failure> {
        (**self).list(scope)
    }
}

/// A store owned through a box, so a host can hold any adapter behind the port.
impl<S: Store + ?Sized> Store for Box<S> {
    fn read(&self, scope: Scope, key: &Key) -> Result<Option<Entry>, Failure> {
        (**self).read(scope, key)
    }

    fn list(&self, scope: Scope) -> Result<Vec<Entry>, Failure> {
        (**self).list(scope)
    }
}

/// Where a resolved value came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    Stored { revision: u64 },
    Fallback,
}

/// A value merged with a fallback.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Resolved {
    pub(crate) value: Value,
    pub(crate) source: Source,
}

/// Executes preference reads over its port.
pub(crate) struct Service<S> {
    store: S,
}

impl<S: Store> Service<S> {
    pub(crate) fn new(store: S) -> Self {
        Self { store }
    }

    pub(crate) fn read(&self, scope: Scope, key: &Key) -> Result<Option<Entry>, Error> {
        self.store
            .read(scope, key)
            .map_err(|failure| Context::new("preferences.read", failure))
    }

    pub(crate) fn list(&self, scope: Scope) -> Result<Vec<Entry>, Error> {
        self.store
            .list(scope)
            .map_err(|failure| Context::new("preferences.list", failure))
    }

    /// The stored value with its revision, or the fallback marked as such.
    pub(crate) fn resolve(
        &self,
        scope: Scope,
        key: &Key,
        fallback: Value,
    ) -> Result<Resolved, Error> {
        let entry = self
            .store
            .read(scope, key)
            .map_err(|failure| Context::new("preferences.resolve", failure))?;
        Ok(match entry {
            Some(entry) => Resolved {
                source: Source::Stored {
                    revision: entry.revision(),
                },
                value: entry.value().clone(),
            },
            None => Resolved {
                value: fallback,
                source: Source::Fallback,
            },
        })
    }
}
