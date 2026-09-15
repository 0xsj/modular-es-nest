# preferences-persistence handoff

Contract revision: 1
(`src-tauri/src/domains/preferences/infra/persistence/CONTRACT.md`).
Implemented and coordinator-integrated on 2026-09-12. Storage decision:
`decisions/2026-09-12-preferences-file-persistence.md`.

## Files

`src-tauri/src/domains/preferences/infra/persistence.rs`,
`persistence/tests.rs`, `persistence/README.md`, `persistence/CONTRACT.md`
(new); `infra/mod.rs` registers the module. Root now selects this adapter:
`root/preferences.rs` takes the config directory, ensures it, opens the
store and boxes it behind the ports; the Tauri host resolves the directory
through the path API in its setup hook and manages the facade, aborting
startup on a composition failure. The application ports gained `Box`
implementations so the host sees only the port types.

## Scenario coverage

S01 `s01_contract_m01_to_m10_and_m12` and `s01_contract_m11_concurrency` run
the shared suite over fresh temporary paths. S02 `s02_restart`, S03
`s03_absent_file`, S04 `s04_corrupt_documents` (eight documents), S05
`s05_write_failures` (unix only), S06 `s06_deterministic_bytes` with the
exact document bytes. S07 is asserted by `require_failure` in every failure
check. Root: `composed_preferences_survive_restart` and
`corrupt_document_refuses_composition` prove the default selection.

## Verification

`cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib`:
147 passed, 0 failed (7 persistence, 5 fileio, 5 root composition).
`cargo fmt --check`: clean. `cargo check --locked --offline`: finished; 101
warnings, none from these files. `python3 tools/work/verify_manifest.py`:
valid.

Coordinator review: production imports are std, serde, the domain, the
application ports, shared errors, shared IDs and shared fileio. Every change
clones the map, encodes the whole document, replaces the file, and only then
commits memory. Decoding is strict through `deny_unknown_fields` and the
domain's validated construction.

## Limitations

One process owns the file; no cross-process coordination. No migration,
backup or recovery flow: a corrupt document aborts startup. A full `cargo
build` of the Tauri binary was not run; `cargo check` expands the setup hook
and command handler. The native window and frontend round trip remain
unverified. Frontend files were not changed.
