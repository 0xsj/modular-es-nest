# Clock: first contract

Revision: 1 · State: specified · Task: native-clock

## Purpose and boundary

Expose controllable wall time to future application/adapters. Scheduled consumers
are timestamped diagnostics and later tracked work; no current domain must import
this module. Standard library only. Pure transitions receive a timestamp value;
they do not look up a clock internally. This leaf performs only the explicit time
read, never sleeps, starts threads or schedules work.

### Rust API

```rust
pub trait Clock { fn now(&self) -> std::time::SystemTime; }
pub struct System;
pub struct Fixed { /* private timestamp */ }
impl Fixed { pub fn new(at: std::time::SystemTime) -> Self; }
// System and Fixed both implement Clock.
```

System delegates to SystemTime::now(); Fixed returns the exact supplied value.
Both concrete types are Send + Sync; the Clock trait itself does not force every
future implementation to be shareable. Fixed has no Default/Set/Advance. Epoch
conversion and calendar formatting are outside this API. No external runtime or
crate is required. C05 uses scoped threads or owned standard-library sharing.


## Acceptance scenarios

| ID | Given / when | Required observable outcome |
| --- | --- | --- |
| C01 | Fixed timestamp queried repeatedly | Exactly the supplied instant on every read; no drift or advancement |
| C02 | Two differently configured fixed clocks | Independent results; no global clock override |
| C03 | Timestamp before Unix epoch | Accepted and preserved, without unsigned epoch assumptions |
| C04 | System clock called | Returns a native timestamp without application initialization; structural smoke check, no equality-to-now assertion |
| C05 | Read fixed clock from concurrent callers | Same configured instant; no data race/mutation |
| C06 | Inspect API and production imports | Only the declared clock surface; no sleeps, timer/timeout, monotonic duration or native-host APIs |

No ordering between two wall-clock reads is promised. Monotonic measurement,
manual advance, schedulers, calendars/time zones, persistence formats and timestamp
serialization are excluded. Never use real sleeping as a test strategy. Production
consumers own the clock instance; this package does not register itself in root.
