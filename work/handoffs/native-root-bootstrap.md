# native-root-bootstrap handoff

Coordinator integration completed 2026-09-12. The Tauri root now composes
`System`, `id::V7`, `provenance::Factory` and the console `Logger`.

`root::run` opens an `app.startup` scope with a generated UUIDv7 used as scope,
work and local correlation identity. The bound logger emits lifecycle records
with operation, executor and start time. If bootstrap ID generation fails, the
root reports a fixed diagnostic and still starts the existing host; sink and
flush failures likewise never prevent host invocation.

Verification: `cargo fmt --manifest-path src-tauri/Cargo.toml --check` passed;
`cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib`
passed 80 tests; `cargo check --manifest-path src-tauri/Cargo.toml --locked
--offline` passed. Root tests cover generated scope fields, ID sequence failure,
host invocation and sink failure behavior.

No frontend, domain, persistence or transport code changed. The generated scope
is process bootstrap context, not a claim about a user, workspace or durable
operation. Later domain operations create their own scopes.
