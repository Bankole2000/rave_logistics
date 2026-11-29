# AGENTS.md — packages/api-contract

These instructions add to the repository root `AGENTS.md`; they never relax it. Read the root file first.

## What this package is
- Purpose: the API contract for apps/api: its OpenAPI 3.1 document (`openapi.json`) and the typed TypeScript client generated from it, published in the workspace as `@rave/api-contract` (`createApiClient({ baseUrl })`, the generated `paths` and `components` types, `Health`, `ErrorBody`).
- Kind: API contract
- Used by: the eight clients, customer-web, customer-app, drivers-web, drivers-app, vendor-web, vendor-app, admin-web and admin-app (TypeScript client), and server to server partners-api, mcp-server and worker (the OpenAPI document), as they are created.
- Stack: OpenAPI generated from the Rust handlers with utoipa (ADR-006); TypeScript types generated with openapi-typescript, the client built on openapi-fetch; Vitest, ESLint, Prettier and tsc.

## Commands
Use the "api-contract" block in the README [Commands](../../README.md#commands) section (`just api-contract <recipe>`).

## Rules for this package
- Packages are not deployed or versioned on their own; they ship inside the apps that use them.
- A change here affects every consumer. Run the checks of every app listed under "Used by" (README [Commands](../../README.md#commands) section), not just this package's.
- Breaking changes must be made additive first. The compatibility rules in docs/TECHNICAL.md apply, because released mobile and desktop apps keep using old versions.
- Never import from an app. Never put secrets or environment-specific values here; clients pass the api URL (`VITE_API_URL`) to `createApiClient`.
- Generated files, never edited by hand:
  - `openapi.json` is generated from apps/api with `just api contract` (`cargo run -p api --bin openapi -- --out packages/api-contract/openapi.json`); `just api contract-check` fails when it is out of date.
  - `src/schema.ts` is generated from `openapi.json` with `just api-contract generate` (openapi-typescript writes it with `-o src/schema.ts`, never through shell redirection). Regenerate it after every api contract change and commit both files in the same PR; `just api-contract check` fails in CI when it is out of date.
- Clients never hand-write request or response shapes: use the client, or `Schema<'Name'>` for a type from the contract.
