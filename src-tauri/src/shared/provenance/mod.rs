//! Logical work, execution scopes and explicit attribution.
#![doc = include_str!("CONTRACT.md")]
mod actor;
mod attribution;
mod factory;
mod operation;
mod reference;
mod scope;
mod work;
pub use actor::{Actor, ActorKind};
pub use attribution::{Attribution, AttributionSpec};
pub use factory::{prepare, ExecutionSpec, Factory, RootSpec, StepSpec, WorkSpec};
pub use operation::Operation;
pub use reference::{Reference, ReferenceKind};
pub use scope::{restore_scope, Scope, ScopeSnapshot};
pub use work::{restore_work, CorrelationSource, Origin, WorkContext, WorkSnapshot};
#[cfg(test)]
mod collision_tests;
#[cfg(test)]
mod tests;
