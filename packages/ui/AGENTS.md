# AGENTS.md — packages/ui

These instructions add to the repository root `AGENTS.md`; they never relax it. Read the root file first.

## What this package is
- Purpose: the Vue components and design tokens every client app shares, so the eight clients look the same and customer-web's possible move to Nuxt stays cheap (TECHNICAL.md, Components; ADR-004).
- Kind: UI components and design tokens
- Used by: customer-web, drivers-web, vendor-web, admin-web, customer-app, drivers-app, vendor-app, admin-app (none exist yet; each adds `"@rave/ui": "workspace:*"` to its package.json)
- Stack: Vue 3 + TypeScript, built as a library with Vite (`vite-plugin-dts` for the types); tests with Vitest and @vue/test-utils; ESLint with eslint-plugin-vue and typescript-eslint.
- Commands: `just ui test`, `just ui lint`, `just ui typecheck`, `just ui build` (README, Commands, "ui").

## Public API
- Import only from `@rave/ui` (`src/index.ts`): `AppShell`, `UiButton`, `UiCard`, `StatusBadge`, `statusLabels` and the types `Status`, `UiButtonVariant`. Apps never import from `src/` or `dist/` paths.
- Styles: an app imports `@rave/ui/style.css` once in its entry; it holds the tokens and the component styles. `@rave/ui/tokens.css` is the tokens alone.
- Tokens are CSS custom properties named `--rave-*` in `src/tokens.css`. docs/DESIGN.md does not define them yet, so every value is a neutral default marked as such, and the brand colours are grey until the design work sets them. Change values there, never in an app.
- `StatusBadge` takes the `status` values of the `GET /health` contract (`ok`, `unavailable`); anything else, including a missing value, shows as `unknown`.

## Rules for this package
- Packages are not deployed or versioned on their own; they ship inside the apps that use them.
- A change here affects every consumer. Run the checks of every app listed under "Used by" (README [Commands](../../README.md#commands) section), not just this package's. CI runs every app job when `packages/**` changes.
- Breaking changes (renamed or removed exports or props, changed slot names, renamed tokens) must update every consumer in the same PR, or be made additive first.
- Never import from an app. Never put secrets or environment-specific values here (no API URLs: apps read `VITE_API_URL` themselves).
- Only components the apps need: no feature screens and no general component library. Component styles use only the `--rave-*` tokens, and interactive elements keep a visible focus ring and the `--rave-target-size` minimum height.
- Generated files: `dist/` is built by `just ui build` and is gitignored; never edit it by hand.
- `consumer-check/` compiles against the built `dist/` types through the package name, so `just ui build` fails if a client app could not `import { UiButton } from '@rave/ui'` with types.
