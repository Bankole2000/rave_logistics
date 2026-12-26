# AGENTS.md — admin-web

These instructions add to the repository root `AGENTS.md`; they never relax it. Read the root file first.

## What this app is
- Purpose: the web app for staff (S-11): the back office for every staff role (support, operations, admin, finance, HR and management), each role seeing only its tools. For now a skeleton whose home page shows api's health.
- Kind: web client
- Stack: Vue 3 + TypeScript SPA built with Vite, Vue Router and Pinia (ADR-004). Vitest with @vue/test-utils, ESLint (eslint-plugin-vue, typescript-eslint), Prettier, vue-tsc. Details in docs/TECHNICAL.md, Components.
- Depends on: api (through `packages/api-contract`), `packages/ui`.

## Commands
Use this app's block in the README [Commands](../../README.md#commands) section. Run them from the repo root as `just admin-web <recipe>`; the recipes build `packages/ui` first, since the app imports its built `dist/`.

## Rules for this app
- Configuration: every variable in `.env.example` ships to users and is public; never put secrets here. Public variables start with `VITE_`; read them only in `src/config.ts`.
- Dev server: 127.0.0.1:13004 with a strict port, because api's `API_CORS_ORIGINS` allows exactly that origin.
- Data access: only through `@rave/api-contract` (`src/api.ts` creates the client); never hand-write request or response shapes. Components and tokens come from `@rave/ui`; app styles use only the `--rave-*` tokens.
- State: Pinia stores in `src/stores/`; views take the client through the store so tests can pass a mocked one.
- Directories not to edit by hand: `dist/` (build output).

## Release
Versioned separately; tags are `admin-web-vX.Y.Z`. Record user-visible changes in this folder's CHANGELOG.md. Release steps are in docs/DEPLOYMENT.md; signed builds for mobile and desktop apps run in `.github/workflows/release.yml`, never on a developer machine or in an agent session.
