# atelier-tauri

Initial Tauri 2 / Rust scaffold for the Atelier workbench template family.
The sibling builds are independently usable; this repository imports no sibling.

Svelte 5 + TypeScript + Vite renders the component kitchen sink as the working
screen. The frontend foundation includes layered semantic tokens, light/dark/system
themes, desktop density tokens and Bits UI as an unstyled interaction dependency.
On top of that sits a component library (primitives, layout, forms, feedback,
navigation, overlays, collections, data display, content utilities and patterns)
and the workbench UI slice: shell with title bar and activity rail, stacked
sidebar panes, split editor groups with document tabs, quick pick and command palette,
save-changes and confirmation dialogs, and status bar. The workbench model layer (views, layout, snapshot, commands, keybindings)
and app layer (store, command dispatch, keybinding scopes, navigation history,
restoration port) are implemented as TypeScript with vitest tests, and the
gallery's workbench demo runs on them, with native restoration stored as an
atomically replaced `workbench.json` document beside Preferences. The Preferences round
trip is wired end to end: a frontend kernel (Result, closed failure kinds,
presence, identity), total wire codecs, a preferences service with
compare-and-replace and reconcile, a Tauri desktop adapter, an in-memory
preview adapter for the browser, and a preferences feature that persists the
gallery's theme and density through the native store, plus a preview-only
WorkspacePicker over the registry contract. Native Workspace transport and
Jobs remain reserved. Native startup is split into entry, composition root and
host.
Candidate contexts are scaffolded with ownership notes and revision 1 contracts;
see [DOMAIN_CONTRACTS.md](DOMAIN_CONTRACTS.md) and [FOUNDATION.md](FOUNDATION.md).

The earlier [architecture proposal](ARCHITECTURE.proposed.md) records the design
discussion; the current frontend groups reusable modules under `src/lib` (under
`frontend/` in Wails). UI framework selection is now settled as Svelte.

## Setup

Use the Node version in `.nvmrc` and Rust toolchain in `rust-toolchain.toml`.
Rustup selects the project toolchain; it does not change your global default.
Install native prerequisites for your OS using the
[Tauri guide](https://v2.tauri.app/start/prerequisites/).

```sh
npm ci
cargo fetch --manifest-path src-tauri/Cargo.toml --locked
```

The Tauri CLI is a project dependency; a global CLI installation is unnecessary.
Cargo.lock pins native dependencies and package-lock.json pins frontend tools.

## Run

```sh
npm run desktop:dev
```

For the static frontend alone: `npm run dev` at http://127.0.0.1:1420.
A browser preview does not start the Rust host.

## Check and build

```sh
npm run check
npm test
npm run test:browser
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
npm run desktop:build
```

Desktop builds target the current host platform. For a local debug app bundle on
macOS: `npm run desktop:build -- --debug --bundles app`.
`npm test` runs the vitest suite for the pure workbench models and app layer;
`npm run test:browser` runs the rendered Svelte contracts in Chromium. The
other commands verify types, the build and the toolchain.

## Layout

```text
src/              Svelte entry, dev/gallery kitchen sink and lib/ frontend library
src-tauri/src/    Rust entry, root, host and reserved modules
src-tauri/        desktop configuration, capabilities, icons and native lockfile
```

This started from the official create-tauri-app vanilla TypeScript template;
its greeting example and opener plugin were removed to keep the base minimal.

## Bootstrap verification

Verified on macOS arm64, 2026-09-11: frontend typecheck and production build;
Rust formatting, locked offline cargo check, and a debug macOS app bundle.
On 2026-09-11, `npm run desktop:dev` compiled and launched the native process with
the Hello world starter page. The UI automation tool could not resolve this dev
process for visual verification. No cross-platform release validation is claimed.

## Frontend verification

On 2026-09-14 the frontend type check, 82 unit tests, 4 rendered browser tests
and production build pass with the full component library and gallery. The
workbench restoration port now uses an in-memory document in browser previews
and the native file-backed document in Tauri. The browser suite covers
representative DOM semantics, shell landmarks, click handling and activity
keyboard navigation; broad visual and native-window interaction remains
unverified. See [verification evidence](notes/svelte-foundation-verification.md)
for exact commands, results and limitations. The Workspace picker currently
uses an in-memory preview registry; native Workspace transport and Jobs remain
reserved.

See [DOMAIN_GUIDE.md](DOMAIN_GUIDE.md) for backend domain build order,
consumer-owned ports, memory adapters, fixtures and progression to persistence.

See [WORKERS.md](WORKERS.md) for bounded worker tasks, templates,
[build order](work/BUILD_ORDER.md) and [task status](work/manifest.json).
