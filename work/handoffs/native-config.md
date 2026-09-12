# Native config handoff · 2026-09-11

Contract: `src-tauri/src/shared/config/CONTRACT.md`, revision 1. State: complete after native integration
and coordinator source review. Dependencies: errors revision 2 and secret revision 1.

## Changes and scope

Added captured map/OS sources, exact typed readers, aggregated safe problems and
owned redacted manifests. Adapted n2f's environment module locally under config;
all imports target standard library or Atelier's own errors/secret modules.
Rust additionally registers shared::config. No new dependencies or lockfile edits.
No frontend source edits, startup behavior changes or invented application settings.
Coordinator owns contract/task/manifest/status updates.

## Evidence

| Scenario | Tests / review |
| --- | --- |
| V01 | v01_presence; required_secret_presence |
| V02 | v02_parsers; boolean_exactness_and_defaults |
| V03 | v03_definitions; definition_and_lookup_precedence |
| V04 | v04_failures; failures_redacted_and_owned |
| V05 | v05_manifest; empty_manifest_and_declared_settings_only |
| V06 | v06_duplicate; captured_native_input_is_owned |
| V07 | definition_and_lookup_precedence |
| V08 | invalid_native_text_is_redacted; real_os_capture_smoke; source capture ownership test and review |
| V09 | integer_boundaries_and_canonicalization |
| V10 | empty_manifest_and_declared_settings_only; failures_redacted_and_owned; nil callback unrepresentable in Fn API |

- cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib shared::config::: 15 tests pass.
- cargo fmt --manifest-path src-tauri/Cargo.toml --check: passes.
- cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib shared::: 43 tests pass.
- cargo check --manifest-path src-tauri/Cargo.toml --locked --offline: passes. 30 unused/dead-code warnings before root consumers exist; test target has 3 unused reexport warnings. No suppressions added.

## Review and limitations

Reviewed lookup/definition ordering, absent versus empty behavior, exact parser
bounds, canonical output, snapshot ownership, copied failure metadata and redaction.
Native source capture errors contain neither raw values nor raw keys. No arbitrary
callback panic recovery is promised. V08 invalid-byte tests were run on macOS;
Go's invalid native text fixture is excluded on Windows and Rust's is Unix-only.
No claim of cross-platform invalid-text evidence. Reader callbacks are trusted and
readers are not concurrent mutable settings stores.

These tests have implementation visibility, including adapted n2f tests. They are
not an independently authored oracle. Root consumers must check Err/check before
using read values; the API does not enforce that through typestate. No root settings
are selected in this slice. Native UI/frontend builds were not rerun because host
startup and frontend code are unchanged; Go vet and Rust Cargo integration pass.
