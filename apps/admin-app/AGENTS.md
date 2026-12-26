# AGENTS.md — admin-app

These instructions add to the repository root `AGENTS.md`; they never relax it. Read the root file first.

## What this app is
- Purpose: the app for staff (S-13): the back-office tools of the admin website (S-11) on Android, iOS and desktop, each role seeing only its tools. For now a skeleton whose home screen shows api's health.
- Kind: mobile client, desktop client
- Stack: Tauri 2 (ADR-005) with a Vue 3 + TypeScript UI built with Vite, Vue Router and Pinia. Minimum Android 9 (API 28) and iOS 16; desktop on Windows 10, macOS 15 and Ubuntu 24.04 LTS. The UI has the same layout as the web apps: Vitest with @vue/test-utils, ESLint (eslint-plugin-vue, typescript-eslint), Prettier, vue-tsc. `src-tauri` is a Cargo workspace member (crate `admin-app`), checked with clippy (warnings as errors) and rustfmt. Details in docs/TECHNICAL.md, Components.
- Depends on: api (through `packages/api-contract`), `packages/ui`.

## Commands
Use this app's block in the README [Commands](../../README.md#commands) section. Run them from the repo root as `just admin-app <recipe>`; the UI recipes build `packages/ui` first, since the app imports its built `dist/`.

## Rules for this app
- Configuration: every variable in `.env.example` ships to users and is public; never put secrets here. Public variables start with `VITE_`; read them only in `src/config.ts`.
- UI dev server: port 13014 with a strict port (`tauri.conf.json`, `build.devUrl`). `tauri android dev` sets `TAURI_DEV_HOST` so the device can reach it.
- Data access: only through `@rave/api-contract` (`src/api.ts` creates the client); the webview calls api over HTTP, so the Rust shell has no commands for it. Never hand-write request or response shapes. Components and tokens come from `@rave/ui`; app styles use only the `--rave-*` tokens.
- State: Pinia stores in `src/stores/`; views take the client through the store so tests can pass a mocked one.
- Tauri permissions: `src-tauri/capabilities/` allows only what the app uses (now `core:default`). Add a plugin or permission only with the feature that needs it, and say why in the PR.
- The app identifier `com.raveconnect.admin` (`tauri.conf.json`) is the Android package name, the iOS and macOS bundle ID and the Windows app ID. App stores fix it at the first release, so change it only before then, and regenerate `src-tauri/gen/android` when you do.
- Generated, never edited by hand: `src-tauri/gen/android` comes from `pnpm tauri android init` (committed; regenerate rather than hand-edit, except for deliberate Android settings); `src-tauri/gen/schemas` (gitignored) and `src-tauri/gen/apple` (from `pnpm tauri ios init`, on macOS only, not generated yet). `dist/` is build output.
- Release and signing: no store builds or signing material in the repository or in agent sessions (docs/DEPLOYMENT.md).

## Release
Versioned separately; tags are `admin-app-vX.Y.Z`. Record user-visible changes in this folder's CHANGELOG.md. Release steps are in docs/DEPLOYMENT.md; signed builds for mobile and desktop apps run in `.github/workflows/release.yml`, never on a developer machine or in an agent session.
