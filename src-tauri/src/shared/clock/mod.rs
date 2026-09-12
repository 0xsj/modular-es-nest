//! Explicit wall-clock reads. Pure transitions receive timestamps as values.
use std::time::SystemTime;

pub trait Clock {
    fn now(&self) -> SystemTime;
}

pub struct System;
impl Clock for System {
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }
}

pub struct Fixed {
    at: SystemTime,
}
impl Fixed {
    pub fn new(at: SystemTime) -> Self {
        Self { at }
    }
}
impl Clock for Fixed {
    fn now(&self) -> SystemTime {
        self.at
    }
}

#[cfg(test)]
mod tests;
