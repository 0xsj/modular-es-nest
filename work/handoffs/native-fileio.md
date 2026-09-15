# native-fileio handoff

Contract revision: 1 (`src-tauri/src/shared/fileio/CONTRACT.md`).
Implemented and coordinator-integrated on 2026-09-12.

Files: `src-tauri/src/shared/fileio/mod.rs`, `tests.rs`, `README.md`,
`CONTRACT.md`; `shared/mod.rs` registers the module. Production imports are
std, shared errors and the already-present getrandom crate for the temporary
name.

Scenario coverage: F01 `f01_read_absent_and_directory`, F02
`f02_replace_then_read`, F03 `f03_replace_existing`, F04
`f04_failed_replace_leaves_target` (unix only), F05 `f05_ensure_dir`. F06 is
asserted by `require_failure` in every failure check: kind, type, path
detail, operating system source, and a message without the path.

Verification: `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib shared::fileio::`:
5 passed. `cargo fmt --check`: clean. `cargo check --locked --offline`: finished.

Mechanism: unique temporary name beside the target, `create_new` with mode
0600 on unix, `write_all`, `sync_all`, rename, then directory `sync_all` on
unix. The temporary file is removed on any failure. Crash consistency under
power loss is a property of the mechanism and the filesystem, not proven
here.
