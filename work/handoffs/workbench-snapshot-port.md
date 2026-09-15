# Workbench snapshot port handoff

Date: 2026-09-14 · Scope: frontend restoration and native host document port

The existing consumer-owned `SnapshotPort` now has a JSON document bridge.
Browser previews continue to use `createMemorySnapshotPort`; the Tauri root
injects a desktop adapter backed by `workbench.json` in the app config
directory. The Rust host facade uses the shared atomic `fileio` leaf for reads
and whole-document replacement. Missing files return empty; malformed UTF-8 or
filesystem failures reject as unavailable; malformed JSON remains text so the
workbench model reports its existing invalid outcome.

Files:

- `src/lib/workbench/app/restoration/` — document port, adapter and tests.
- `src/lib/platform/desktop/workbench.ts` — Tauri invoke adapter.
- `src/dev/gallery/WorkbenchDemo.svelte` and `KitchenSink.svelte` — injected
  port wiring and gallery copy.
- `src-tauri/src/host/tauri/workbench.rs` — file facade, commands and tests.
- `src-tauri/src/host/tauri/mod.rs` and `src-tauri/src/root/preferences.rs` —
  host registration and config-path composition.

Verification:

- `npm test`: 14 files, 74 tests passed.
- `npm run check`: 0 errors, 0 warnings.
- `npm run build`: passed.
- `cargo fmt --manifest-path src-tauri/Cargo.toml --check`: passed.
- `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib`:
  159 tests passed.
- `cargo check --manifest-path src-tauri/Cargo.toml --locked --offline`:
  passed with the existing unused-item warnings.

- `VITE_ATELIER_PROBE=workbench npm run desktop:build -- --debug --bundles
  app`: passed; the built Tauri app launched and restored `probe.snapshot`
  through the real invoke boundary. The resulting `workbench.json` was read
  from the Tauri config directory and moved to
  `/private/tmp/atelier-workbench-probe-tauri.json` afterwards.

Not verified: native window interaction and visual UI behavior. Screen capture
and assistive access remain unavailable to the terminal session.
