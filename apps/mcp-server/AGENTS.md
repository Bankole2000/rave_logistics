# AGENTS.md — mcp-server

These instructions add to the repository root `AGENTS.md`; they never relax it. Read the root file first.

## What this app is
- Purpose: Model Context Protocol tools for AI agents acting for customers or staff (S-16, J-16). It owns no data: tools call api, so business rules stay in api. Agent connections and their scopes (R-31) come with M6.
- Kind: server/API
- Stack: Rust (pinned in the root `rust-toolchain.toml`), the official MCP Rust SDK (`rmcp`) over streamable HTTP, axum, reqwest. Details in docs/TECHNICAL.md, Components (ADR-003, ADR-006).
- Depends on: api (`API_URL`). Its contract is packages/mcp-contract.

## Commands
Use this app's block in the README [Commands](../../README.md#commands) section (`just mcp-server <recipe>` from the repo root).

## Rules for this app
- Configuration: every variable is read in `src/config.rs` and documented in `.env.example`. Secrets (agent connection tokens, service credentials) come from the secret store named in docs/DEPLOYMENT.md and are never logged.
- Tools: define each tool on `McpServer` with `#[tool(name = …, description = …)]`. Return `rmcp::handler::server::wrapper::Json<T>` written with that path (the macro recognises `Json` by name, and only then publishes an output schema). Describe every field with a doc comment, since agents read the schemas.
- Contract: after adding or changing a tool, run `just mcp-server tools` and commit `packages/mcp-contract/tools.json` in the same PR. Changes are additive (packages/mcp-contract/AGENTS.md).
- Tests: `tests/` runs the whole server on a local port and talks to it with a real MCP client over streamable HTTP, against a stub api. No database is needed.
- Directories not to edit by hand: none. `packages/mcp-contract/tools.json` is generated.

## Release
Versioned separately; tags are `mcp-server-vX.Y.Z`. Record user-visible changes in this folder's CHANGELOG.md. Release steps are in docs/DEPLOYMENT.md.
