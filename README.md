# atelier-tauri

Initial Tauri 2 / Rust scaffold for the Atelier workbench template family.
The sibling builds are independently usable; this repository imports no sibling.

Svelte 5 + TypeScript + Vite renders the Hello world screen. The first frontend
foundation slice now includes layered semantic tokens, light/dark/system themes,
desktop density tokens and Bits UI as an unstyled interaction dependency. Native
startup is split into entry, composition root and host. Candidate contexts are
scaffolded with ownership notes and revision 1 contracts; see
[DOMAIN_CONTRACTS.md](DOMAIN_CONTRACTS.md) and [FOUNDATION.md](FOUNDATION.md).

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
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
npm run desktop:build
```

Desktop builds target the current host platform. For a local debug app bundle on
macOS: `npm run desktop:build -- --debug --bundles app`.
No behavioral test suite exists yet; these commands verify the scaffold/toolchain.

## Layout

```text
src/              Svelte entry and lib/ foundation scaffold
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

## Svelte foundation verification

Both frontend checking and production build pass. The updated native host was
compiled and its Hello world screen verified in a native macOS window.
See [verification evidence](notes/svelte-foundation-verification.md) for exact
commands and limitations. Reserved modules have no behavior or tests yet.

See [DOMAIN_GUIDE.md](DOMAIN_GUIDE.md) for backend domain build order,
consumer-owned ports, memory adapters, fixtures and progression to persistence.

See [WORKERS.md](WORKERS.md) for bounded worker tasks, templates,
[build order](work/BUILD_ORDER.md) and [task status](work/manifest.json).
