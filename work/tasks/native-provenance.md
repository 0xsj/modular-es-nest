# native-provenance: work and execution attribution

Contract: [src-tauri/src/shared/provenance/CONTRACT.md](../../src-tauri/src/shared/provenance/CONTRACT.md), revision 1.
Prerequisites: native-errors revision 2, native-id revision 1, native-clock revision 1.
State authority: work/manifest.json. Own src-tauri/src/shared/provenance/ source/tests/README and handoff.
Coordinator owns contract, shared registration and manifest. Implement the listed
P scenarios only; do not import sibling projects, add replay/transport/persistence,
change frontend code or wire dummy runtime consumers. Map scenarios to focused
tests and record full native integration checks before completion.

```sh
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib
cargo check --manifest-path src-tauri/Cargo.toml --locked --offline
```
