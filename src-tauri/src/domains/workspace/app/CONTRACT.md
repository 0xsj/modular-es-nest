# Workspace application contract

Revision: 1 · State: implemented · Task: workspace-app
Owner: coordinator · Parent: [../CONTRACT.md](../CONTRACT.md) revision 1 ·
Domain: [../domain/CONTRACT.md](../domain/CONTRACT.md) revision 1

## Purpose and boundary

The application owns Workspace use cases over consumer-owned store and
publisher ports. It does not inspect the filesystem, canonicalize paths,
generate IDs or persist records. The memory adapter is the first consumer;
desktop transport and root wiring follow only after this contract and its
scenario suite pass.

## Ports and absence policy

The command store provides Register, Rename, Archive, Restore and Forget.
Single-record mutations report store absence as `None`; the application maps
absence on Rename, Archive and Restore to `not_found / workspace.not_found`.
Forget treats absence as a successful no-op. Register and every successful
mutation return the domain result.

The query store provides Read and List. Read returns `Option<Workspace>` and
List returns an ordered vector; absence and an empty list are successful.

The publisher receives each returned event synchronously after the store has
committed. It cannot fail and is not durable delivery. `Discard` is provided
for roots without subscribers. Events are published for Register and Changed
Rename, Archive and Restore results; Unchanged, absent, refused and failed
operations publish nothing. A successful Forget also publishes its returned
event; an absent Forget publishes nothing.

Every store failure leaves through `Context<Failure>` with an operation name:
`workspace.register`, `.rename`, `.archive`, `.restore`, `.forget`, `.read` or
`.list`. The original kind, type and source remain reachable. Missing mutation
records are classified `not_found / workspace.not_found` at their operation
boundary.

## Acceptance scenarios

The IDs below are shared with the Go implementation; signatures remain
language-local.

| ID | Given / when | Required outcome |
| --- | --- | --- |
| WA01 | Construct the services and use `Discard` | Rust construction is total; Go rejects nil store/publisher with `workspace.missing_dependency` |
| WA02 | Register a valid workspace, then read and list it | One registered event after commit; revision 1; query finds the record and active list contains it |
| WA03 | Rename to the same name, then to a new name | Unchanged publishes nothing; Changed advances revision and publishes one renamed event |
| WA04 | Archive and restore with matching revisions | Each Changed transition publishes once; repeated target status is Unchanged and publishes nothing |
| WA05 | Rename, archive or restore an absent ID; forget an absent ID | First three return `not_found / workspace.not_found`; forget returns successful absence; no events |
| WA06 | Forget an active workspace or use a stale expected revision | Domain conflict passes through; state and event stream remain unchanged |
| WA07 | A store fails before effect on every operation | The operation name is present; kind, type and source remain intact; no failure becomes absence or success |
| WA08 | Publisher reads the store while receiving an event | It observes the committed workspace at the event revision |
| WA09 | Read present/absent IDs and list populated/empty filters | Found and absent remain distinct; empty lists succeed; ordering comes from the query port |
| WA10 | Call Resolve-like feature behavior is not part of this context | The application does not invent fallback/default or filesystem-open behavior |

## Verification

Rust:

```sh
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib domains::workspace::
cargo check --manifest-path src-tauri/Cargo.toml --locked --offline
```

Go uses the matching commands in `internal/workspace/app` and preserves
`context.Canceled` and `context.DeadlineExceeded` through the operation frame.

## Exclusions

No path capability, Open/Close runtime notification, durable event delivery,
transport mapping, persistence, retry, batching or cross-context workflow is
selected here. Those require a concrete consumer and their own scenarios.
