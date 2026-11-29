# AGENTS.md — packages/partners-api-contract

These instructions add to the repository root `AGENTS.md`; they never relax it. Read the root file first.

## What this package is
- Purpose: the public contract of apps/partners-api: its OpenAPI 3.1 document (`openapi.json`), the reference partners build against (S-15). partners-api also serves the same document at `/openapi.json` and renders it at `/docs`.
- Kind: API contract
- Used by: external partner systems (U-12) and partner developers (U-16); no app in this repository imports it.
- Stack: OpenAPI generated from the Rust handlers with utoipa (ADR-006).

## Rules for this package
- Packages are not deployed or versioned on their own; this one documents partners-api and changes with it.
- Partners' systems can't be updated by RaveConnect, so changes are additive within `/v1`, and anything breaking needs `/v2` (docs/TECHNICAL.md, API compatibility). A removed path, operation, schema or property, or a newly required field, makes the PR high risk (`impact:breaking`).
- Never put secrets, keys or environment-specific values here.
- Generated files, never edited by hand: `openapi.json` is generated from apps/partners-api with `just partners-api contract` (`cargo run -p partners-api --bin partners-api-openapi -- --out packages/partners-api-contract/openapi.json`); `just partners-api contract-check` fails in CI when it is out of date. Commit it in the same PR as the route or schema change.
