# native-errors handoff · 2026-09-11

Contract: `src-tauri/src/shared/errors/CONTRACT.md`, revision 1, unchanged.
State: implemented; individual native integration verified. The combined
errors/clock/secret integration task remains waiting for the other two leaves.
No frontend files or dependency/lockfiles changed in this task.

## Files

`src-tauri/src/shared/errors/mod.rs`, `tests.rs`, module README and this handoff. Coordinator additionally registered only errors in `src-tauri/src/shared/mod.rs` and `src-tauri/src/lib.rs`.

Coordinator metadata: manifest task owner/state and the foundation status note.

## Scenario evidence

| Scenario | Test or review |
| --- | --- |
| E01 | canonical_kinds |
| E02 | reject_noncanonical_names |
| E03 | construction_and_diagnostics |
| E04 | classified_cause_preserves_outer_meaning |
| E05 | foreign_text_does_not_classify |
| E06 | equal_looking_occurrences_retain_distinct_sources; review confirms no PartialEq/Eq for Failure |
| E07 | Source/API review: private fields, declared exports only, stdlib-only imports |
| E08 | construction_and_diagnostics; replacing_source_drops_previous_chain; classified_cause_preserves_outer_meaning |
| E09 | failure_is_send_and_sync |
| E10 | display_excludes_source |

## Checks

- `python3 tools/work/verify_leaf.py errors`: formatting, standalone compile and 9 tests pass.
- `cargo fmt --manifest-path src-tauri/Cargo.toml --check`: passes from atelier-tauri.
- `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib shared::errors::`: 9 integrated tests pass.
- `cargo check --manifest-path src-tauri/Cargo.toml --locked --offline`: passes with 4 expected dead-code warnings; there is no production consumer yet. No warnings suppressed.
- An initial formatting command from the blueprints parent used an incorrect relative manifest path and failed before checking source; rerun from atelier-tauri passed.

## Review and limitations

Reviewed actual production code against the declared API and contract: fixed
classification vocabulary, exact diagnostic preservation, source replacement,
private fields, standard-library-only dependencies, no retry/serialization/public
projection, no hidden IO/time/identity generation, no peer or host imports.
The tests were authored with implementation visibility by the implementing
coordinator; this is not a blind or independently authored oracle.

No contract changes required. Causes remain native error objects and diagnostics
remain private-facing data. Go retains foreign error references; Rust owns a boxed
Send + Sync source. Native bridge mapping is still a separate future contract.
Host behavior is unchanged, so no frontend build or native UI smoke was rerun.
