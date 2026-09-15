# workspace-domain handoff

Contract revision: 1 (`src-tauri/src/domains/workspace/domain/CONTRACT.md`).
Implemented and coordinator-integrated on 2026-09-12.

## Origin

The v0.1 commit carried an unrecorded workspace draft whose memory registry
returned a deliberately panicking placeholder for an absent workspace on
rename, archive and restore, whose list-filter validity check always
returned true, and whose files were unformatted. This task reconciled the
domain against a written contract and removed the panic: absence is now
`None` from every single-workspace store operation.

## Files

`src-tauri/src/domains/workspace/domain/mod.rs` (rewritten), `tests.rs`
(new), `README.md`, `CONTRACT.md` (new). Coordinator integration outside the
task: `app/port.rs`, `app/command.rs`, `app/query.rs` and `infra/memory.rs`
adapted to the outcome enums, borrowed current workspaces and `Option`
absence; the memory draft classifies ID and location collisions as
`conflict / workspace.id_taken` and `workspace.location_taken`;
`workspace/tests.rs` rewritten against the new API.

## Scenario coverage

WD01 `wd01_names` … WD10 `wd10_rebuild`; WD12 is asserted by
`require_failure` in every refusal check. WD03 covers millisecond
truncation and the pre-epoch refusal with `invalid_time`. WD11 is Go-only
by contract: a Rust workspace is valid by construction.

## Verification

`cargo fmt --manifest-path src-tauri/Cargo.toml --check`: clean.
`cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib domains::workspace::`:
12 passed (10 domain scenarios, 2 draft cross-layer checks).
`cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib`:
157 passed, 0 failed.
`cargo check --manifest-path src-tauri/Cargo.toml --locked --offline`: finished.
`python3 tools/work/verify_manifest.py`: valid.

Coordinator source review: production imports are std, shared errors and
shared IDs. Decisions borrow the current workspace and return owned values.
Implementation-visible verification only.

## Limitations

The application services and memory registry remain drafts with no
contract; workspace-app and workspace-memory must follow the preferences
pattern before any consumer. No transport, host or root wiring exists for
Workspace. Frontend files were not changed.
