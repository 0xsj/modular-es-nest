# native-id: UUID values and generation

Contract: [src-tauri/src/shared/id/CONTRACT.md](../../src-tauri/src/shared/id/CONTRACT.md), revision 1.
Dependency: native-errors revision 2. State authority: work/manifest.json.

Implement I01–I09. Own src-tauri/src/shared/id/ source, tests, README and
work/handoffs/native-id.md. Coordinator owns contract, module registration,
dependency/lockfiles and manifest updates. No frontend, provenance, domain IDs
or root runtime wiring in this slice. Use private test clocks for rollback.

Checks:

```sh
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib
cargo check --manifest-path src-tauri/Cargo.toml --locked --offline
```

Coordinator reviews scenario coverage and runs the full native shared suite
before marking complete. Record command results and actual test counts.
