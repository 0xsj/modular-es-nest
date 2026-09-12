//! Native error vocabulary, typed context and transport-neutral public projection.
//! Non-Internal constructor messages/fields must be public-safe. Details and
//! sources remain diagnostic; never serialize the error or use Display as UI copy.
//! Domain enums retain local cases via Classified and Context, not a global registry.
mod classification;
mod context;
mod failure;
mod kind;
mod public;

pub use classification::{Classification, Classified};
pub use context::Context;
pub use failure::Failure;
pub use kind::Kind;
pub use public::{public_info, PublicInfo};

#[cfg(test)]
mod projection_tests;
#[cfg(test)]
mod tests;
