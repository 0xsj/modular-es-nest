# native-root-bootstrap: compose the foundation at startup

This coordination task wires the existing clock, ID, provenance and logger
packages into the Tauri composition root. It does not add a domain, transport,
frontend behavior or persistence.

The root creates one UUIDv7 generator, opens one `app.startup` provenance scope,
binds the scope to the console logger and uses that bound logger for startup and
shutdown records. If bootstrap cannot create an ID, the root reports a fixed
diagnostic and still starts the existing host; logger delivery failures likewise
never prevent host invocation.

Checks:

```sh
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib
cargo check --manifest-path src-tauri/Cargo.toml --locked --offline
```
