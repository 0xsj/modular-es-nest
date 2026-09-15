# workspace-memory handoff

Contract revision: 1 (`src-tauri/src/domains/workspace/infra/memory/CONTRACT.md`).
Implemented and coordinator-integrated on 2026-09-15.

## Delivered

The in-memory Workspace registry now implements the command and query ports
directly. One write lock covers each conditional decision and commit, active
location uniqueness is checked atomically, archived locations can be reused,
restore detects active collisions, and lists are sorted by Workspace ID. Each
store instance has independent state and returned records are owned values.

`infra/contract.rs` is a reusable adapter suite. The memory module runs each
scenario as its own test, so a future persistent adapter can supply a factory
and rerun WM01–WM10 before adding storage-specific evidence.

## Scenario evidence

WM01 fresh state, WM02 register/read/list, WM03 location uniqueness and
restore collision, WM04 lifecycle and stale revision conflict, WM05 absence
and invalid input, WM06 deterministic ordering and filters, WM07 independent
instances, WM08 output isolation, WM09 concurrent registration and WM10
concurrent conditional rename all pass.

## Verification

- `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check`: clean.
- `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib domains::workspace::`: 27 passed, 0 failed; WM01–WM10 are separate passing tests.
- `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib`: 174 passed, 0 failed.
- `cargo check --manifest-path src-tauri/Cargo.toml --locked --offline`: passed.
- `python3 tools/work/verify_manifest.py`: passed after the paired handoffs were added.
- `python3 tools/architecture/check_imports.py`: passed with 0 violations.

## Limits

The adapter is process-local and non-persistent. No Workspace persistence,
transport or root wiring was inferred from this contract.
