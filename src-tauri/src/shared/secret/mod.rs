//! Explicit secret exposure with redacted diagnostic formatting.
//! This wrapper does not encrypt, wipe memory or block reflection/debuggers.
use std::fmt;

pub struct Secret {
    value: String,
}
impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
        }
    }
    pub fn expose(&self) -> &str {
        &self.value
    }
}
impl fmt::Display for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}
impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

#[cfg(test)]
mod tests;
