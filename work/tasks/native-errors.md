# native-errors: implement the errors leaf

State: ready · Contract: [src-tauri/src/shared/errors/CONTRACT.md](../../src-tauri/src/shared/errors/CONTRACT.md) revision 2
Dependencies: none · Manifest: ../manifest.json

## Read and scope

Read AGENTS.md, WORKERS.md and the linked contract. Implement the exact public
surface and all acceptance scenarios. Allowed edits: `src-tauri/src/shared/errors/` production files,
tests and README.md, plus `work/handoffs/native-errors.md`. The CONTRACT.md is read-only
for workers. Do not edit dependencies/lockfiles, other leaves, root/host wiring,
manifest state or shared module registration. No new external packages.

Private representation and test organization are your decisions within the
contract. A public API contradiction goes to the coordinator with a proposed
revision; do not weaken the contract or implement guessed adjacent behavior.

## Checks from repository root

```sh
python3 tools/work/verify_leaf.py errors
```

Formatting output must be empty. Record nonzero test counts and scenario-to-test
mapping. Where a scenario requires source/API review, report that separately.
Tests authored with implementation access are ordinary regression evidence.

The standard-library-only leaf starts at `mod.rs`. The standalone runner compiles
and executes its unit tests without requiring shared root registration. Use local
`self`/`super` module paths, not `crate::shared` paths inside leaf unit tests. This
is a local gate; the coordinator separately verifies the module inside Cargo.

## Handoff

Write `work/handoffs/native-errors.md`: contract revision, files changed, each scenario's
test/review evidence, exact commands/results/counts, limitations and any proposed
contract changes. Report implemented, not integrated/complete. The coordinator
owns shared wiring and final source/dependency review.
