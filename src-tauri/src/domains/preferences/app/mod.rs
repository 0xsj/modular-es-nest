//! Preferences application layer: use cases and the consumer-owned ports they
//! need. Adapters implement the traits declared beside each service; nothing
//! here constructs an adapter.
#![doc = include_str!("CONTRACT.md")]

pub(crate) mod command;
pub(crate) mod query;

#[cfg(test)]
mod tests;
