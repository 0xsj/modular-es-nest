# desktop-wire-contract handoff

Contract revision: 1
(`src-tauri/src/domains/preferences/transport/desktop/CONTRACT.md`).
Specified, implemented and coordinator-integrated on 2026-09-12.

## Scope

The task specified the JSON wire shapes, the decode-failure vocabulary, the
public failure projection and the commit rule, and implemented them as the
framework-free `desktop::Handler`. It did not add Tauri commands, root
wiring, a native window or a frontend codec; those consume this contract in
preferences-native-slice. The frontend kernel is coordinated through the
contract document and its fixtures, not through frontend edits.

## Files

`src-tauri/src/domains/preferences/transport/mod.rs`, `desktop.rs`,
`desktop/tests.rs`, `desktop/README.md`, `desktop/CONTRACT.md` (all new);
`preferences/mod.rs` registers the transport module. Coordinator-owned
dependency change: `src-tauri/Cargo.toml` adds `serde` with `derive` as a
dependency and `serde_json` as a dev-dependency, both pinned to the versions
Tauri already locked; `Cargo.lock` gained the two dependency edges and no new
package. `DOMAIN_CONTRACTS.md` gained a pointer to the wire contract.

## Scenario coverage

W01 `w01_scopes` … W12 `w12_fixtures`, one test per scenario. W12 compares
the create and conflict outcomes byte for byte with the fixtures in the
contract, proves a JSON number in an int field fails deserialization, and
proves unknown request keys are ignored. W11 runs the handler over the store
fault wrappers and walks the reconciliation path.

## Verification

`cargo fmt --manifest-path src-tauri/Cargo.toml --check`: clean.
`cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib domains::preferences::`:
47 passed (14 domain, 8 application, 12 memory, 12 transport, 1 cross-layer).
`cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib`:
129 passed, 0 failed.
`cargo check --manifest-path src-tauri/Cargo.toml --locked --offline`: finished;
the 194 warnings are unused-item warnings for APIs without a production
caller yet plus the pre-existing shared-leaf warnings.
`python3 tools/work/verify_manifest.py`: valid.

Coordinator source review: production imports are std, serde, the domain,
the application services, shared errors and shared IDs; the memory adapter
and fault wrappers are reached only from tests. Shapes mirror the Go structs
field for field so both languages emit identical JSON. Implementation-
visible verification only.

## Limitations

No native binding, window or frontend evidence exists. Events are returned
inline; push over the native event channel is deferred. The Tauri facade
will need the handler behind managed state, which likely means store port
implementations for `Arc`; that is the native slice's decision. The
workspace draft is untouched. Frontend files were not changed.
