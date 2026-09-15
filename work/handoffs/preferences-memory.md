# preferences-memory handoff

Contract revision: 1
(`src-tauri/src/domains/preferences/infra/memory/CONTRACT.md`). Implemented
and coordinator-integrated on 2026-09-12.

## Origin

The v0.1 draft adapter already held a `RwLock<BTreeMap>` with the domain
decision inside the write lock, but had no scenario suite and, before the
preferences-domain task, ran its checks against a trait that did not
compile under test. This task kept the shape and delivered the test-only
scenario suite and fault wrappers a persistent adapter reruns.

## Files

`src-tauri/src/domains/preferences/infra/memory.rs` (doc, test module),
`infra/memory/CONTRACT.md` (new), `infra/contract.rs` (new, `cfg(test)`),
`infra/mod.rs` (registers the test-only module).

## Scenario coverage

`infra/contract.rs` defines `m01_fresh_is_empty` … `m12_fault_wrappers` as
functions generic over any adapter satisfying both ports; the memory test
module lists one `#[test]` per scenario with the same names. M11 uses
`std::thread::scope` with a `Barrier` so eight contenders start together for
each of the three races. M12 exercises `FailBefore` and
`LoseAcknowledgement`, including the retry at revision 1 that commits behind
a second lost acknowledgement and the equal write that must not lose its
acknowledgement.

## Verification

`cargo fmt --manifest-path src-tauri/Cargo.toml --check`: clean.
`cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib domains::preferences::`:
35 passed (14 domain, 8 application, 12 memory, 1 draft cross-layer).
`cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib`:
117 passed, 0 failed.
`cargo check --manifest-path src-tauri/Cargo.toml --locked --offline`: finished;
145 pre-existing warnings, none from these files.
`python3 tools/work/verify_manifest.py`: valid.

Coordinator source review: production imports are std, the domain, the
application ports and shared errors; the suite is compiled only for tests.
Each conditional write holds the write lock across the domain decision and
the map change; reads take the read lock and return clones. The poisoned-lock
path is documented and not exercised. Implementation-visible verification
only.

## Limitations

Memory evidence only: no restart, corruption, migration or IO failure has
been exercised, and none is claimed. Root does not yet construct this store;
the native slice must select it explicitly. The workspace draft is untouched
and still returns a panicking placeholder for an absent workspace. Frontend
files were not changed.
