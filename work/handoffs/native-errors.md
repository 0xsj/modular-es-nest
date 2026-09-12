# Native errors revision 2 handoff · 2026-09-11

Contract: `src-tauri/src/shared/errors/CONTRACT.md`, revision 2.
State: complete after the combined errors/clock/secret integration gate.
Revision 1 evidence remains in [native-errors.v1.md](native-errors.v1.md).

## Changes

Split responsibilities to match n2f; add condition identifiers, public fields,
private details, annotation/classification and independent public projection.
Go preserves sentinel identity across derivation. Rust retains typed domain cases
through Context<E> and explicit Classified frames. Keep original exact diagnostic
formatting and kind parsing/Go numeric normalization. Go inspection is bounded to
128 frames and stops at aggregates; Rust does not infer through arbitrary sources.
Implementations adapt the local n2f-go/n2f-rs error modules into independent Atelier
files, without sibling imports or dependency changes.

Code edits are confined to the errors module. Coordinator updates contract/task
revision, manifests, READMEs, this handoff, and decision/foundation notes. Existing
native registration stays unchanged. No frontend files or lockfiles edited.

## Scenario mapping

All 9 original tests still pass; original E01–E10 mapping remains in the v1 handoff.
The original E07 exclusion on additional APIs is superseded by revision 2, and
Go's explicit condition-identity rule replaces the earlier derivation behavior.

| Scenario | Evidence |
| --- | --- |
| P01–P02 | projection_and_internal_redaction; unknown_and_success_remain_distinct |
| P03 | empty_values_and_snapshot_ownership; borrowed_classification_is_copied_and_normalized |
| P04–P05 | moved_input_maps_and_repeated_merges; empty_values_and_snapshot_ownership; borrowed_classification_is_copied_and_normalized |
| P06, R01 | typed_context_retains_domain_case |
| P07 | explicit_translation_selects_one_frame |
| P08, R02 | source_replacement_and_box_preserve_metadata |
| P09, R03 | unknown_and_success_remain_distinct; aggregate_order_does_not_classify |
| P10 | cancellation_and_timeout_survive_context; original foreign-cause test |

## Checks

- python3 tools/work/verify_leaf.py errors: 19 tests pass, standalone compile/format pass.
- cargo fmt --manifest-path src-tauri/Cargo.toml --check: passes.
- cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib shared::errors::: 19 tests pass.
- cargo check --manifest-path src-tauri/Cargo.toml --locked --offline: passes.
- One unused PublicInfo reexport warning in library tests; 13 unused/dead-code warnings in ordinary cargo check because production consumers are not implemented. No blanket suppressions or artificial consumers added.

## Review

Coordinator reviewed private field ownership, immutable Go builders, consuming
Rust builders, exact outer-frame selection, safe fallback, source retention and
absence/unknown distinctions against revision 2. Production imports remain stdlib
only and no native host or domain registry is introduced. Tests were authored with
implementation visibility; no claim of independent or blind verification.

The constructor-message semantic change is explicit: non-Internal messages are
now public-safe input. Existing consumers are only leaf tests; no live application
caller requires migration. Bridge DTO/codec design and native runtime UI behavior
are not exercised or claimed by these tests. Rust's unused warnings are expected
until a real consumer arrives; no warning suppressions added.
