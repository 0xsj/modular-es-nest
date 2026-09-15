//! Workspace mutations and the consumer-owned ports they require.
use std::time::SystemTime;

use std::sync::Arc;

use crate::domains::workspace::domain::{Event, Expected, Forgotten, MutationOutcome, Registered};
use crate::shared::{
    errors::{Context, Failure, Kind},
    id::Id,
};

pub(crate) type Error = Context<Failure>;

/// Conditional write capability. The adapter owns the atomic decision and
/// state change; `None` means that the requested workspace is absent.
pub(crate) trait Store {
    fn register(
        &self,
        id: Id,
        name: &str,
        location: &str,
        at: SystemTime,
    ) -> Result<Registered, Failure>;
    fn rename(
        &self,
        id: Id,
        name: &str,
        expected: Expected,
        at: SystemTime,
    ) -> Result<Option<MutationOutcome>, Failure>;
    fn archive(
        &self,
        id: Id,
        expected: Expected,
        at: SystemTime,
    ) -> Result<Option<MutationOutcome>, Failure>;
    fn restore(
        &self,
        id: Id,
        expected: Expected,
        at: SystemTime,
    ) -> Result<Option<MutationOutcome>, Failure>;
    fn forget(&self, id: Id, expected: Expected) -> Result<Option<Forgotten>, Failure>;
}

impl<S: Store + ?Sized> Store for &S {
    fn register(
        &self,
        id: Id,
        name: &str,
        location: &str,
        at: SystemTime,
    ) -> Result<Registered, Failure> {
        (**self).register(id, name, location, at)
    }
    fn rename(
        &self,
        id: Id,
        name: &str,
        expected: Expected,
        at: SystemTime,
    ) -> Result<Option<MutationOutcome>, Failure> {
        (**self).rename(id, name, expected, at)
    }
    fn archive(
        &self,
        id: Id,
        expected: Expected,
        at: SystemTime,
    ) -> Result<Option<MutationOutcome>, Failure> {
        (**self).archive(id, expected, at)
    }
    fn restore(
        &self,
        id: Id,
        expected: Expected,
        at: SystemTime,
    ) -> Result<Option<MutationOutcome>, Failure> {
        (**self).restore(id, expected, at)
    }
    fn forget(&self, id: Id, expected: Expected) -> Result<Option<Forgotten>, Failure> {
        (**self).forget(id, expected)
    }
}

impl<S: Store + ?Sized> Store for Arc<S> {
    fn register(
        &self,
        id: Id,
        name: &str,
        location: &str,
        at: SystemTime,
    ) -> Result<Registered, Failure> {
        (**self).register(id, name, location, at)
    }
    fn rename(
        &self,
        id: Id,
        name: &str,
        expected: Expected,
        at: SystemTime,
    ) -> Result<Option<MutationOutcome>, Failure> {
        (**self).rename(id, name, expected, at)
    }
    fn archive(
        &self,
        id: Id,
        expected: Expected,
        at: SystemTime,
    ) -> Result<Option<MutationOutcome>, Failure> {
        (**self).archive(id, expected, at)
    }
    fn restore(
        &self,
        id: Id,
        expected: Expected,
        at: SystemTime,
    ) -> Result<Option<MutationOutcome>, Failure> {
        (**self).restore(id, expected, at)
    }
    fn forget(&self, id: Id, expected: Expected) -> Result<Option<Forgotten>, Failure> {
        (**self).forget(id, expected)
    }
}

impl<S: Store + ?Sized> Store for Box<S> {
    fn register(
        &self,
        id: Id,
        name: &str,
        location: &str,
        at: SystemTime,
    ) -> Result<Registered, Failure> {
        (**self).register(id, name, location, at)
    }
    fn rename(
        &self,
        id: Id,
        name: &str,
        expected: Expected,
        at: SystemTime,
    ) -> Result<Option<MutationOutcome>, Failure> {
        (**self).rename(id, name, expected, at)
    }
    fn archive(
        &self,
        id: Id,
        expected: Expected,
        at: SystemTime,
    ) -> Result<Option<MutationOutcome>, Failure> {
        (**self).archive(id, expected, at)
    }
    fn restore(
        &self,
        id: Id,
        expected: Expected,
        at: SystemTime,
    ) -> Result<Option<MutationOutcome>, Failure> {
        (**self).restore(id, expected, at)
    }
    fn forget(&self, id: Id, expected: Expected) -> Result<Option<Forgotten>, Failure> {
        (**self).forget(id, expected)
    }
}

/// Receives returned events synchronously after the store has committed.
pub(crate) trait Publisher {
    fn publish(&self, event: &Event);
}

impl<P: Publisher + ?Sized> Publisher for &P {
    fn publish(&self, event: &Event) {
        (**self).publish(event)
    }
}

pub(crate) struct Discard;

impl Publisher for Discard {
    fn publish(&self, _: &Event) {}
}

pub(crate) struct Service<S, P> {
    store: S,
    publisher: P,
}

impl<S: Store, P: Publisher> Service<S, P> {
    pub(crate) fn new(store: S, publisher: P) -> Self {
        Self { store, publisher }
    }

    pub(crate) fn register(
        &self,
        id: Id,
        name: &str,
        location: &str,
        at: SystemTime,
    ) -> Result<Registered, Error> {
        let result = self
            .store
            .register(id, name, location, at)
            .map_err(|failure| Context::new("workspace.register", failure))?;
        self.publisher.publish(&result.event);
        Ok(result)
    }

    pub(crate) fn rename(
        &self,
        id: Id,
        name: &str,
        expected: Expected,
        at: SystemTime,
    ) -> Result<MutationOutcome, Error> {
        let result = self
            .store
            .rename(id, name, expected, at)
            .map_err(|failure| Context::new("workspace.rename", failure))?;
        let result = result.ok_or_else(|| Context::new("workspace.rename", absent()))?;
        if let Some(event) = result.event() {
            self.publisher.publish(event);
        }
        Ok(result)
    }

    pub(crate) fn archive(
        &self,
        id: Id,
        expected: Expected,
        at: SystemTime,
    ) -> Result<MutationOutcome, Error> {
        let result = self
            .store
            .archive(id, expected, at)
            .map_err(|failure| Context::new("workspace.archive", failure))?;
        let result = result.ok_or_else(|| Context::new("workspace.archive", absent()))?;
        if let Some(event) = result.event() {
            self.publisher.publish(event);
        }
        Ok(result)
    }

    pub(crate) fn restore(
        &self,
        id: Id,
        expected: Expected,
        at: SystemTime,
    ) -> Result<MutationOutcome, Error> {
        let result = self
            .store
            .restore(id, expected, at)
            .map_err(|failure| Context::new("workspace.restore", failure))?;
        let result = result.ok_or_else(|| Context::new("workspace.restore", absent()))?;
        if let Some(event) = result.event() {
            self.publisher.publish(event);
        }
        Ok(result)
    }

    pub(crate) fn forget(&self, id: Id, expected: Expected) -> Result<Option<Forgotten>, Error> {
        let result = self
            .store
            .forget(id, expected)
            .map_err(|failure| Context::new("workspace.forget", failure))?;
        if let Some(forgotten) = &result {
            self.publisher.publish(&forgotten.event);
        }
        Ok(result)
    }
}

fn absent() -> Failure {
    Failure::new(Kind::NotFound, "workspace not found").with_type("workspace.not_found")
}
