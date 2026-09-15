# workspace-app handoff

Contract revision: 1 (`src-tauri/src/domains/workspace/app/CONTRACT.md`).
Implemented and coordinator-integrated on 2026-09-15.

## Delivered

The draft shared `app/port.rs` was removed. `command` now owns the
consumer-facing conditional write port, publisher seam, `Discard` publisher
and `Service<S, P>`; `query` owns its read port and `Service<S>`. Store
failures retain their typed `Failure` through `Context<Failure>` with the
operation name. Rename, archive and restore map store absence to
`not_found / workspace.not_found`; Forget treats absence as a successful
no-op. Events are published only after the store returns a committed result:
Register and changed lifecycle transitions, including successful Forget.

The memory registry was adapted to the two application ports, and the old
cross-layer draft test now verifies that command and query services share one
registry. No transport, host, root, persistence or runtime-open behavior was
added.

## Scenario evidence

`app/tests.rs` covers WA02, WA03, WA05, WA06, WA07 and WA08. Construction,
validity-by-construction and context-free behavior remain Rust-native
properties called out in the contract. The matching Wails suites cover WA01,
WA02, WA03, WA04, WA05, WA06, WA07, WA08, WA09 and WA10 with context
cancellation and pre-port validation.

## Verification

- `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check`: clean.
- `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib domains::workspace::`: 27 passed, 0 failed (10 WD, 6 WA, 10 WM and 1 cross-layer smoke test).
- `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib`: 174 passed, 0 failed.
- `cargo check --manifest-path src-tauri/Cargo.toml --locked --offline`: passed; existing unused-item warnings remain because Workspace has no production consumer yet.
- `go test -count=1 -v ./internal/workspace/app/... ./internal/workspace/infra/memory`: 13 top-level tests passed; the memory test contains 10 named WM subtests.
- `go test -race -count=1 ./...`: all packages passed.
- `go vet ./...`: clean.
- `gofmt -l internal/workspace`: no output.
- `python3 tools/work/verify_manifest.py`: passed after the paired handoffs were added.
- `python3 tools/architecture/check_imports.py`: passed with 0 violations.

## Limits

The publisher is an in-process, non-durable seam wired to `Discard` until a
real subscriber exists. Workspace native transport, root composition,
persistence and runtime opening remain future slices.
