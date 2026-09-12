# native-logger: console with swappable sinks

Contract: [src-tauri/src/shared/logger/CONTRACT.md](../../src-tauri/src/shared/logger/CONTRACT.md), revision 1.
Prerequisites: errors revision 2; clock, secret and provenance revision 1.
State authority: work/manifest.json. Own src-tauri/src/shared/logger/ and the handoff.
Coordinator owns contract, registration, root logging, manifests and build guides.
Implement L01–L10. Do not copy n2f queues, tracing, colors or remote output.
No frontend changes. Run focused tests then the full native integration gate:

```sh
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib
cargo check --manifest-path src-tauri/Cargo.toml --locked --offline
```
