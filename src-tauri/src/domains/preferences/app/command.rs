//! Preference mutations and the ports they consume: a conditional store and an
//! in-process publisher for returned event facts.
use crate::domains::preferences::domain::{
    Event, Expected, Key, RemoveOutcome, ReplaceOutcome, Scope, Value,
};
use crate::shared::errors::{Context, Failure};
use std::sync::Arc;

/// Failures leave the service annotated with the operation name; the inner
/// failure keeps its classification and source.
pub(crate) type Error = Context<Failure>;

/// Conditional write capability. An adapter applies the domain decision and
/// its state change as one atomic operation and returns refusals unchanged.
pub(crate) trait Store {
    fn replace(
        &self,
        scope: Scope,
        key: &Key,
        value: Value,
        expected: Expected,
    ) -> Result<ReplaceOutcome, Failure>;
    fn remove(&self, scope: Scope, key: &Key, expected: Expected)
        -> Result<RemoveOutcome, Failure>;
}

impl<S: Store + ?Sized> Store for &S {
    fn replace(
        &self,
        scope: Scope,
        key: &Key,
        value: Value,
        expected: Expected,
    ) -> Result<ReplaceOutcome, Failure> {
        (**self).replace(scope, key, value, expected)
    }

    fn remove(
        &self,
        scope: Scope,
        key: &Key,
        expected: Expected,
    ) -> Result<RemoveOutcome, Failure> {
        (**self).remove(scope, key, expected)
    }
}

/// A store shared by ownership, as a native host's managed state requires.
impl<S: Store + ?Sized> Store for Arc<S> {
    fn replace(
        &self,
        scope: Scope,
        key: &Key,
        value: Value,
        expected: Expected,
    ) -> Result<ReplaceOutcome, Failure> {
        (**self).replace(scope, key, value, expected)
    }

    fn remove(
        &self,
        scope: Scope,
        key: &Key,
        expected: Expected,
    ) -> Result<RemoveOutcome, Failure> {
        (**self).remove(scope, key, expected)
    }
}

/// A store owned through a box, so a host can hold any adapter behind the port.
impl<S: Store + ?Sized> Store for Box<S> {
    fn replace(
        &self,
        scope: Scope,
        key: &Key,
        value: Value,
        expected: Expected,
    ) -> Result<ReplaceOutcome, Failure> {
        (**self).replace(scope, key, value, expected)
    }

    fn remove(
        &self,
        scope: Scope,
        key: &Key,
        expected: Expected,
    ) -> Result<RemoveOutcome, Failure> {
        (**self).remove(scope, key, expected)
    }
}

/// Receives each returned event once, synchronously, after the store has
/// committed. Publication cannot fail and is not durable delivery.
pub(crate) trait Publisher {
    fn publish(&self, event: &Event);
}

impl<P: Publisher + ?Sized> Publisher for &P {
    fn publish(&self, event: &Event) {
        (**self).publish(event)
    }
}

/// Publisher for roots without subscribers.
pub(crate) struct Discard;

impl Publisher for Discard {
    fn publish(&self, _: &Event) {}
}

/// Executes preference mutations over its ports.
pub(crate) struct Service<S, P> {
    store: S,
    publisher: P,
}

impl<S: Store, P: Publisher> Service<S, P> {
    pub(crate) fn new(store: S, publisher: P) -> Self {
        Self { store, publisher }
    }

    /// Conditionally create or replace one preference; publish only on change.
    pub(crate) fn replace(
        &self,
        scope: Scope,
        key: &Key,
        value: Value,
        expected: Expected,
    ) -> Result<ReplaceOutcome, Error> {
        let outcome = self
            .store
            .replace(scope, key, value, expected)
            .map_err(|failure| Context::new("preferences.replace", failure))?;
        if let Some(event) = outcome.event() {
            self.publisher.publish(event);
        }
        Ok(outcome)
    }

    /// Conditionally remove one preference; an absent entry publishes nothing.
    pub(crate) fn remove(
        &self,
        scope: Scope,
        key: &Key,
        expected: Expected,
    ) -> Result<RemoveOutcome, Error> {
        let outcome = self
            .store
            .remove(scope, key, expected)
            .map_err(|failure| Context::new("preferences.remove", failure))?;
        if let RemoveOutcome::Removed { event, .. } = &outcome {
            self.publisher.publish(event);
        }
        Ok(outcome)
    }
}
