# preferences-domain handoff

Contract revision: 1 (`src-tauri/src/domains/preferences/domain/CONTRACT.md`).
Implemented and coordinator-integrated on 2026-09-12.

## Origin

The v0.1 commit carried unrecorded draft code for the preferences domain,
application services and memory adapter with no task, contract or handoff, and
the crate's test build did not compile. This task reconciled the domain against
a written contract instead of building on the draft as-is. Defects removed from
the draft: every key construction leaked a heap allocation, scope and expected
validity checks always returned true, variants were constructible with invalid
payloads, and the files were unformatted.

## Files

`src-tauri/src/domains/preferences/domain/mod.rs` (rewritten), `tests.rs`
(new), `README.md`, `CONTRACT.md` (new). Coordinator integration outside the
task: `app/port.rs`, `app/command.rs`, `app/query.rs` and `infra/memory.rs`
adapted to the outcome enums, borrowed keys and constructor-only validation;
`preferences/tests.rs` rewritten against the new API. `app/port.rs` and
`workspace/app/port.rs` gained a blanket implementation for borrowed stores,
which is what made the crate's test build compile again. `cargo fmt` was
applied to the whole crate, so the workspace draft files and `lib.rs` show
formatting-only diffs.

## Scenario coverage

P01–P14 map to `p01_scopes` … `p14_validation_precedes_state` in
domain/tests.rs. P15 is asserted by `require_failure` inside every refusal
check. Rust cannot represent a zero scope, key, value, expected revision or
entry, so P14 verifies that the constructors refuse before a decision exists.

## Verification

`cargo fmt --manifest-path src-tauri/Cargo.toml --check`: clean.
`cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib domains::preferences::`:
16 passed (14 domain scenarios, 2 draft cross-layer checks).
`cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib`:
98 passed, 0 failed.
`cargo check --manifest-path src-tauri/Cargo.toml --locked --offline`: finished;
the 140 warnings are pre-existing unused-import and dead-code warnings in the
shared leaves, not introduced here.
`python3 tools/work/verify_manifest.py`: valid.

Coordinator source review: production imports are std, shared errors and shared
IDs only. Decisions borrow the current entry and return owned values. Every
refusal is a shared Failure with a fixed message; the revision-exhausted refusal
is a conflict with its own type. Implementation-visible verification only.

## Limitations

No adapter, native bridge or rendered UI evidence exists for Preferences. The
memory adapter and services beside this module remain unreviewed drafts. The
workspace draft still returns a panicking placeholder for an absent workspace
on rename, archive and restore; that is the first item for its own reconcile
task. Frontend files were not changed by this task.
