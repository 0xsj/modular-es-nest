# preferences-native-slice handoff (backend half)

Coordinator integration on 2026-09-12. State: implemented, not complete. The
Tauri root now composes the preferences slice over the memory adapter, manages
its facade as state and registers the five commands; the frontend adapter,
codecs, service and visible round trip remain with the frontend session.

## Files

`src-tauri/src/host/tauri/preferences.rs` (new facade and commands),
`src-tauri/src/host/tauri/mod.rs` (`run` takes `Facades`, manages the facade,
registers the invoke handler), `src-tauri/src/root/preferences.rs`
(composition and tests), `src-tauri/src/root/mod.rs`. Application ports gained
`Arc` implementations in `app/command.rs` and `app/query.rs` so managed state
can own the store. Transport additions: `read_document` … `resolve_document`
and the object-only document decoder in `transport/desktop.rs`, W13 in
`desktop/tests.rs`. Coordinator-owned dependency change: `serde_json` moved
from dev-dependencies to dependencies in `src-tauri/Cargo.toml`; the lockfile
gained the edge and no new package. The wire contract gained the document
wording and W13 without changing its promises.

## Scenario coverage

N01, N02 `root::preferences::tests::composed_preferences_round_trip`; N03
`composed_preferences_invalid_document`; N05 `compositions_are_independent`;
N04 by `cargo check`, which expands `generate_handler!` and
`generate_context!` with the five commands. W13 `w13_documents` covers the
document entry points, including `[]`, `42`, `null` and a JSON string, which
both hosts now refuse identically.

## Verification

`cargo fmt --manifest-path src-tauri/Cargo.toml --check`: clean.
`cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --lib`:
133 passed, 0 failed (48 under `domains::preferences::`, 3 under
`root::preferences::`).
`cargo check --manifest-path src-tauri/Cargo.toml --locked --offline`: finished;
warnings fell from 194 to 100 now that the application and transport APIs
have production callers.
`python3 tools/work/verify_manifest.py`: valid.

Coordinator review: only `host/tauri` imports Tauri. Root selects
`Store::new()` behind `Arc` explicitly and documents the volatile lifetime.
Commands take one `document: String` argument and return the serialized
envelope.

## Not verified

No native window was launched and no frontend code invokes the commands yet,
so the JavaScript-to-Rust round trip and the visible UI are unproven; a full
`cargo build` of the Tauri binary was not run. The workspace draft is
untouched. Frontend files were not changed.

## Frontend half (frontend session, 2026-09-12)

Files: `kernel/`, `platform/codecs/preferences.ts`, `services/preferences/`,
`platform/preview/preferences.ts`, `platform/desktop/` (Tauri adapter and
host detection), `features/preferences/`, `root/App.svelte`, the gallery's
Preferences section, and tests beside each. The service maps a rejected native
promise to `internal` with commit `unknown` for writes and `none` for reads,
and reconciles an uncertain commit by re-reading before retrying with the
observed revision, as the wire contract requires.

Evidence: `npm test` 14 files, 73 tests; `npm run check` clean; `npm run
build` passes; codec and preview tests pin the contract's create and conflict
fixtures byte for byte. Native launch evidence:

Native round trip, 2026-09-12: screen capture and assistive access were both
denied to the session, so the round trip was proven on disk instead. A probe
build (`VITE_ATELIER_PROBE=preferences npm run desktop:build -- --debug --bundles app`) makes the gallery write one preference at startup through
the real adapter and read it back (`src/dev/probe.ts`, compiled away without
the flag). Launching the built app produced `~/Library/Application Support/com.atelier.tauri/preferences.json`:

```json
{"format":1,"entries":[{"scope":{"kind":"global"},"key":"probe.launch","value":{"kind":"text","text":"Tauri / Rust 2026-09-12T13:24:26.286Z"},"revision":"1"}]}
```

That document is the file-backed store's format 1, written by the native
handler after decoding the request the frontend codec encoded. The probe key
was deleted afterwards and the apps rebuilt without the flag. The visible UI
was not inspected; keyboard and dialog behavior remain unverified in a window.

