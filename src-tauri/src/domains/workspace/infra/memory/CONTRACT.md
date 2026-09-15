# Workspace memory adapter contract

Revision: 1 · State: implemented · Task: workspace-memory

The in-memory registry is the reference implementation of the Workspace
command and query store ports. A persistent adapter reruns these same logical
scenarios before adding storage-specific evidence.

## Guarantees

- each `Store::new` instance starts empty and remains isolated;
- registration atomically rejects duplicate IDs and active locations;
- archived locations may be reused, while restore refuses an active collision;
- conditional lifecycle mutations are atomic and preserve stale revisions;
- reads and lists return owned values, with deterministic ID ordering;
- concurrent duplicate registration and conditional rename have one winner;
- refusal, absence and invalid-input outcomes do not mutate state.

## Shared scenarios

| ID | Guarantee |
| --- | --- |
| WM01 | fresh store is empty |
| WM02 | register then read/list |
| WM03 | location uniqueness and restore collision |
| WM04 | lifecycle transitions and revision conflicts |
| WM05 | absence and invalid input |
| WM06 | deterministic ordering and filters |
| WM07 | independent instances |
| WM08 | output isolation |
| WM09 | concurrent registrations |
| WM10 | concurrent conditional renames |

The suite lives in `infra::contract`; the memory adapter runs it as a
test-only consumer. Its factory shape is reusable by a future persistent
adapter without changing the scenario promises.

## Verification

```sh
cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib domains::workspace::
```
