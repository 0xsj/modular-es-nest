# native-leaves-integrate: coordinator gate

State: waiting · Depends on native-errors, native-clock, native-secret
This task owns integration, not redefinition of the three contracts. Read all
three handoffs and inspect actual changed files before integrating.

Check scenario coverage, no new dependencies, no framework imports, diagnostic
versus public data, fixed-clock semantics and explicit secret exposure. Investigate
any undeclared edits. Do not treat test counts as a substitute for scenario coverage.

Allowed wiring edits: `src-tauri/src/lib.rs` and
`src-tauri/src/shared/mod.rs`. Register `mod shared;` and `pub(crate) mod errors;`,
`pub(crate) mod clock;`, `pub(crate) mod secret;`. The leaf APIs stay internal to
the native library. Until consumers arrive, unused-item warnings may occur; report
them rather than suppressing warnings globally or inventing consumers. Keep native
launch and the Svelte screen unchanged. The standalone runner is not this gate.

Run from the repository root:

```sh
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml --locked --lib shared::
cargo check --manifest-path src-tauri/Cargo.toml --locked
npm run build
```

Verify every leaf's tests actually ran (a zero-test filtered pass is insufficient).
Save evidence in `work/handoffs/native-leaves-integrate.md`; coordinator may then
mark reviewed leaf tasks and this task complete. Dependencies may be integrated
from implemented handoffs together for this gate; ordinary later tasks require
complete prerequisites. Native window smoke checking is required if startup or
host behavior changes beyond module registration.
