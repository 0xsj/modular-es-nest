//! Synchronous structured diagnostics with caller-owned, swappable sinks.
mod projection;
mod sinks;
use crate::shared::errors::{Failure, Kind};
use crate::shared::secret::Secret;
pub use projection::ErrorInfo;
pub use sinks::{Console, Discard, Memory};
use std::{
    collections::BTreeMap,
    error::Error,
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};
pub type SinkError = Box<dyn Error + Send + Sync + 'static>;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Debug,
    Info,
    Warn,
    Error,
}
impl Level {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
    pub fn parse(s: &str) -> Result<Self, Failure> {
        [Self::Debug, Self::Info, Self::Warn, Self::Error]
            .into_iter()
            .find(|l| l.as_str() == s)
            .ok_or_else(invalid)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Text(String),
    Int(i64),
    Bool(bool),
}
impl Value {
    pub fn secret(_: &Secret) -> Self {
        Self::Text("[REDACTED]".into())
    }
}
pub type Fields = BTreeMap<String, Value>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub timestamp_ms: u64,
    pub level: Level,
    pub message: String,
    pub service: String,
    pub fields: Fields,
    pub scope: Fields,
    pub error: Fields,
    pub error_fields: Fields,
}
/// Concurrent adapters own delivery synchronization. Enabled has no effects.
pub trait Sink: Send + Sync {
    fn enabled(&self, level: Level) -> bool;
    fn write(&self, record: Record) -> Result<(), SinkError>;
    fn flush(&self) -> Result<(), SinkError>;
}
struct State {
    clock: Box<dyn Fn() -> SystemTime + Send + Sync>,
    sink: Arc<dyn Sink>,
    gate: Mutex<()>,
}
#[derive(Clone)]
pub struct Logger {
    state: Arc<State>,
    floor: Level,
    service: String,
    fields: Fields,
    scope: Fields,
    error: Fields,
    error_fields: Fields,
}
fn invalid() -> Failure {
    Failure::new(Kind::Invalid, "invalid logger configuration")
        .with_type("logger.invalid_configuration")
}
fn delivery(e: SinkError) -> Failure {
    Failure::new(Kind::Unavailable, "logger output unavailable")
        .with_type("logger.sink")
        .with_boxed_source(e)
}
impl Logger {
    pub fn new(
        clock: impl Fn() -> SystemTime + Send + Sync + 'static,
        sink: Arc<dyn Sink>,
        service: String,
        floor: Level,
    ) -> Result<Self, Failure> {
        if service.is_empty() {
            return Err(invalid());
        }
        Ok(Self {
            state: Arc::new(State {
                clock: Box::new(clock),
                sink,
                gate: Mutex::new(()),
            }),
            floor,
            service,
            fields: Fields::new(),
            scope: Fields::new(),
            error: Fields::new(),
            error_fields: Fields::new(),
        })
    }
    pub fn with(&self, fields: Fields) -> Self {
        let mut n = self.clone();
        n.fields.extend(fields);
        n
    }
    pub fn enabled(&self, level: Level) -> bool {
        level >= self.floor && self.state.sink.enabled(level)
    }
    pub fn log(&self, level: Level, message: &str, fields: Fields) -> Result<(), Failure> {
        if !self.enabled(level) {
            return Ok(());
        }
        let _guard = self.state.gate.lock().expect("logger dependency panicked");
        let ms = (self.state.clock)()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| bad_time())?
            .as_millis();
        if ms > ((1u128 << 48) - 1) {
            return Err(bad_time());
        }
        let mut merged = self.fields.clone();
        merged.extend(fields);
        self.state
            .sink
            .write(Record {
                timestamp_ms: ms as u64,
                level,
                message: message.into(),
                service: self.service.clone(),
                fields: merged,
                scope: self.scope.clone(),
                error: self.error.clone(),
                error_fields: self.error_fields.clone(),
            })
            .map_err(delivery)
    }
    pub fn flush(&self) -> Result<(), Failure> {
        let _guard = self.state.gate.lock().expect("logger dependency panicked");
        self.state.sink.flush().map_err(delivery)
    }
}
fn bad_time() -> Failure {
    Failure::new(Kind::Invalid, "invalid logger time").with_type("logger.invalid_time")
}
#[cfg(test)]
mod tests;
