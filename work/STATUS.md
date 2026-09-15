# Backend status journal

One dated entry per working session. Newest first. Written so that a fresh
agent can continue without the previous conversation. The manifest is the
task authority; this journal records why things are the way they are and
what to do next. Frontend status is not tracked here.

## How to resume

1. Read AGENTS.md, WORKERS.md, DOMAIN_GUIDE.md and this file.
2. Run the two gates before and after any change:

   ```sh
   python3 tools/work/verify_manifest.py
   python3 tools/architecture/check_imports.py
   ```

3. Run the full native suite. Use absolute manifest paths or `builtin cd`
   if your shell aliases `cd`:

   ```sh
   cargo fmt --manifest-path src-tauri/Cargo.toml --check
   cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib
   cargo check --manifest-path src-tauri/Cargo.toml --locked --offline
   ```

   A new direct dependency needs one unlocked `cargo check --offline` to
   record it in `Cargo.lock` before the locked commands pass again; only
   the coordinator edits `Cargo.toml` and the lockfile.
4. Every task follows one pattern: a `CONTRACT.md` beside the module with a
   `Revision: N · State: specified · Task: <id>` header and numbered
   scenarios; a task file in `work/tasks/<id>.md`; implementation with one
   test per scenario; a handoff in `work/handoffs/<id>.md` with the exact
   commands and counts; the manifest entry moved to `complete`; a note in
   `work/BUILD_ORDER.md` and FOUNDATION.md. The sibling Wails repository
   carries the same task IDs and scenario IDs so the two stay in step.
5. Do not touch the root README.md, AGENTS.md or
   `notes/svelte-foundation-verification.md`. Frontend work is in progress in
   the working tree by a separate effort; this slice's Workspace desktop
   adapter and root selection are the explicitly scoped exception. Do not
   commit or revert unrelated frontend files.

## 2026-09-15

### Completed today

| Task | What it delivered | Evidence |
| --- | --- | --- |
| workspace-app | Consumer-owned command/query ports, explicit absence policy, post-commit publisher, operation-preserving `Context<Failure>` and cross-layer service tests | WA02, WA03, WA05–WA08 in `domains/workspace/app/tests.rs`; [handoff](handoffs/workspace-app.md) |
| workspace-memory | Isolated synchronized registry and reusable adapter suite with deterministic ordering, uniqueness/restore collision and concurrency guarantees | WM01–WM10 in `domains/workspace/infra/contract.rs`; [handoff](handoffs/workspace-memory.md) |
| workspace-native-transport | Framework-free Workspace wire handler, Tauri facade/root composition over process-local memory, and native frontend adapter selection | WT01–WT07 in `domains/workspace/transport/desktop/tests.rs`; [handoff](handoffs/workspace-native-transport.md) |
| workspace-persistence | Atomic versioned Workspace document, restart preservation, corruption refusal, failed-write isolation, and durable Tauri root composition | WP01–WP07 in `domains/workspace/infra/persistence`; [handoff](handoffs/workspace-persistence.md) |
| workspace-runtime-open | Re-read/validate selected Workspace metadata and hand the active session into the Workbench in preview and desktop roots | RO01–RO03 in `src/lib/services/workspace/runtime.test.ts`; [handoff](handoffs/workspace-runtime-open.md) |

The paired Tauri/Wails batch uses the same WA and WM scenario promises. The
Tauri focused Workspace infrastructure suite is 16/16 green, including
WM01–WM10 plus WP01–WP06; root composition adds the WP07 restart proof. The
full native library suite is 188/188 green. Manifest and architecture gates
are clean. Manifest: 25 tasks complete, 1 implemented, 0 planned.

### Decisions

- Rename, archive and restore map absent records to application
  `not_found / workspace.not_found`; Forget remains an idempotent absence
  no-op.
- Publishers receive only committed transition events; unchanged, refused,
  absent and failed operations do not publish.
- The memory contract is deliberately adapter-shaped so persistence can rerun
  WM01–WM10 before adding storage-specific behavior.

### Next task: workspace-runtime-open

Workspace state now survives restart through the versioned native document. The
runtime-open workflow now re-reads the authoritative record and activates the
Workbench context without coupling persistence to window orchestration. The
next bounded slice is workspace-scoped Workbench restoration. Jobs remains
contract-only.

## 2026-09-12

### Starting point

The v0.1 commit contained unrecorded draft code for the preferences and
workspace contexts (domain, application services, memory adapters) while
the manifest still called those tasks planned and the directory READMEs
said reserved. The crate's test build did not compile, the preferences key
leaked an allocation per construction, and the workspace registry panicked
on an absent workspace. The user chose to reconcile the drafts task by task
against written contracts rather than delete them. Everything below was
done in that spirit and nothing has been committed yet: the backend changes
sit in the working tree alongside the separate frontend work.

### Completed today, in order

| Task | What it delivered | Evidence |
| --- | --- | --- |
| preferences-domain | Constructor-only validity, compare-and-replace decisions as outcome enums, returned events | `domains/preferences/domain/tests.rs`, P01–P15 |
| preferences-app | Command and query services generic over their port traits, publisher seam, `Context<Failure>` annotation, `resolve` with fallback | A02–A12 in `domains/preferences/app/tests.rs` |
| preferences-memory | Memory adapter plus the `cfg(test)` scenario suite `infra/contract.rs` and fault wrappers | M01–M12 |
| desktop-wire-contract | serde wire shapes mirrored field for field with Go, decode vocabulary, public projection, commit field, framework-free handler; serde and serde_json added as dependencies | W01–W13 in `transport/desktop/tests.rs` |
| preferences-native-slice (backend half, state `implemented`) | Tauri commands `preferences_read` … `preferences_resolve` taking one `document` string, facade behind boxed ports as managed state, root composition in the setup hook | N01–N05 in `root/preferences.rs` |
| native-fileio | Read with absence, atomic durable replace, ensure directory | F01–F06 in `shared/fileio` |
| preferences-persistence | One JSON document per store replaced atomically; root selects it under the Tauri app config directory | S01–S07 in `infra/persistence`; decision record `decisions/2026-09-12-preferences-file-persistence.md` |
| workspace-domain | Workspace vocabulary and lifecycle decisions; the registry panic replaced by `Option` absence | WD01–WD12 in `domains/workspace/domain/tests.rs` |
| architecture-checks | Executable layer import rules with fixture tests | `tools/architecture/RULES.md`, C01–C05 |

Manifest: 20 tasks complete, 1 implemented, 0 planned. Native suite at end
of day: 157 lib tests green, fmt and locked check clean. Architecture
check: 75 files, 340 internal imports, 0 violations. `cargo check` still
reports about 100 pre-existing warnings, mostly unused items in shared
leaves; none from today's files.

### Decisions worth knowing

- Revision exhaustion, forgetting an active workspace and similar
  state-based refusals are `conflict` kind with their own type, so callers
  do not loop on re-read and retry.
- Wire and storage carry every 64-bit integer as a decimal string.
- Native commands take the request as one JSON string argument, so the
  contract's decode failure is produced by the transport, never by Tauri's
  argument deserialization.
- The host sees only the port traits (`Box<dyn Store + Send + Sync>`);
  root chooses the adapter. `Arc` and `Box` implementations of the store
  ports exist for that.
- The publisher is an in-process seam; root wires `Discard` until a
  subscriber exists.
- Preferences persist as a file, not SQLite; SQLite remains the candidate
  for multi-record metadata and jobs. A corrupt document aborts startup
  from the setup hook rather than starting empty.

### Known limits and open items

- preferences-native-slice stays `implemented`: no native window was
  launched, no frontend code invokes the commands, and a full `cargo build`
  of the Tauri binary was not run. The frontend half must land its adapter,
  codecs and a visible round trip before the task is complete.
- Preferences persistence: one process owns the file, no migration or
  recovery flow, real power-loss durability rests on the fileio mechanism.
- Workspace application services and memory registry are drafts adapted
  to compile, not specified. Location uniqueness lives in the registry
  draft and is untested beyond one lifecycle check.
- Jobs is a contract only.
- The architecture check does not cover the frontend and is not wired into
  CI. Rust test modules in separate files must be named `tests.rs` or end
  in `_test.rs` / `_tests.rs` to receive the test exemption.
- The root README still says no behavioral test suite exists; left alone
  because the frontend effort is editing it.

### Next task: workspace-app

Follow the preferences-app pattern exactly. Write
`domains/workspace/app/CONTRACT.md` with scenarios, declare the store
trait beside the command service and the read trait beside the query
service (remove `app/port.rs`), decide what absence means on rename,
archive, restore and forget at the application boundary (the domain
contract leaves it open; the registry draft returns `None`), add a
publisher trait, wrap failures in `Context<Failure>` with the operation
name, and test over the memory registry draft with a recording publisher
and a fault store. Then workspace-memory: a `cfg(test)` suite like
`infra/contract.rs` including the location-uniqueness and
restore-collision scenarios from the parent contract. Do not add a
workspace transport or host commands until a UI or workflow consumer
exists.
