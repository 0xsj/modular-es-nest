# preferences-app handoff

Contract revision: 1 (`src-tauri/src/domains/preferences/app/CONTRACT.md`).
Implemented and coordinator-integrated on 2026-09-12.

## Origin

The v0.1 draft had a shared `app/port.rs`, pass-through services with no
publisher, no default merging, ad hoc `preferences.invalid_*` failures for
inputs that the domain now makes unrepresentable, and no tests. This task
replaced it: each service declares the trait it consumes, failures are wrapped
in the shared typed `Context` so classification and the inner failure remain
reachable, events are published after the store returns, and `resolve` merges
a fallback without writing.

## Files

`src-tauri/src/domains/preferences/app/mod.rs`, `command.rs`, `query.rs`,
`tests.rs` (new), `CONTRACT.md` (new), `command/README.md`, `query/README.md`.
Removed: `app/port.rs`. Coordinator integration outside the task:
`infra/memory.rs` now implements `command::Store` and `query::Store` instead
of the removed trait; `preferences/tests.rs` reduced to one draft cross-layer
check. Its contract still waits for preferences-memory.

## Scenario coverage

`app/tests.rs`: A02 `a02_create_publishes_once`, A03
`a03_unchanged_publishes_nothing`, A04
`a04_conflict_leaves_state_and_publishes_nothing`, A06
`a06_remove_present_then_absent`, A07 `a07_store_failure_passes_through`
(command and query sides), A08 `a08_publisher_sees_committed_state`, A09
`a09_read_and_list`, A10 `a10_resolve_never_writes`. A12 is asserted by
`require_failure` in every refusal check: Display equals the operation name,
classification through `Context` keeps kind and type, `inner()` returns the
store failure, and no message echoes key or value text. A01, A05 and A11 are
Go-only by contract: Rust construction cannot miss a dependency, inputs are
valid by construction, and the services take no context.

## Verification

`cargo fmt --manifest-path src-tauri/Cargo.toml --check`: clean.
`cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib domains::preferences::`:
23 passed (14 domain, 8 application, 1 draft cross-layer).
`cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib`:
105 passed, 0 failed.
`cargo check --manifest-path src-tauri/Cargo.toml --locked --offline`: finished;
the 145 warnings are pre-existing unused-import and dead-code warnings in the
shared leaves plus unused-item warnings for application APIs that have no
production caller yet.
`python3 tools/work/verify_manifest.py`: valid.

Coordinator source review: production imports are std, the preferences domain
and shared errors; the memory adapter is reached only from tests. Publication
happens only after the store call returns Changed or Removed. Implementation-
visible verification only.

## Limitations

The publisher is an in-process seam; delivery is not durable and no
subscriber exists yet. The memory adapter remains a draft. No transport,
host or root wiring exists for Preferences; nothing constructs these services
in production yet. The workspace draft is untouched. Frontend files were not
changed.
