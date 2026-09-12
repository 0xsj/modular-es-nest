# Logger

Implemented synchronous console logging with swappable sinks. Native root uses
stderr at info level and records startup/shutdown. There is no process-global
logger. See [contract](CONTRACT.md) for record, ownership and delivery guarantees.

```rust
let log = Logger::new(
    || System.now(),
    Arc::new(Console::new(std::io::stderr())),
    "atelier".into(),
    Level::Info,
)?;
let result = log.with(Fields::from([
    ("component".into(), Value::Text("imports".into())),
])).log(Level::Info, "import.started", Fields::from([
    ("files".into(), Value::Int(3)),
]));
// Handle result as diagnostic delivery, separately from import results.
```

Imports come from this module, `shared::clock::{Clock, System}` and `std::sync::Arc`.
Implement `Sink` to replace console output; inject `Arc<Memory>` to inspect owned
records or `Arc<Discard>` to disable logging. No tracing/global subscriber is required.

Bind provenance explicitly with WithScope/with_scope. Bind errors through the
safe projection API; raw diagnostic causes and internal details are not emitted.
Explicit secret values redact; arbitrary caller strings are not auto-sanitized.
Ordinary fields stay separate from envelope, scope and error fields.

Calls and Flush/flush are synchronous. Delivery errors preserve their cause; a
blocked writer blocks the caller. Root reports failures without replacing the
host result. Flush does not close the sink or prevent later logging. Queueing,
rotation, remote export and durable audit history remain future adapters.
