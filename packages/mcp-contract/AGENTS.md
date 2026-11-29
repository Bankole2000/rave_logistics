# AGENTS.md — packages/mcp-contract

These instructions add to the repository root `AGENTS.md`; they never relax it. Read the root file first.

## What this package is
- Purpose: the contract of apps/mcp-server: a snapshot (`tools.json`) of every MCP tool's name, description, input schema and output schema (JSON Schema), as AI agents see them (ADR-006).
- Kind: API contract
- Used by: AI agents and MCP clients (U-13); no app in this repository imports it.
- Stack: generated from the Rust tool definitions (rmcp's `#[tool]` macros and schemars).

## Rules for this package
- Packages are not deployed or versioned on their own; this one documents mcp-server and changes with it.
- Agents and their prompts rely on tool names and schemas, so changes are additive: add a tool or an optional parameter; renaming or removing a tool, a parameter or an output field is breaking and needs a new tool name (docs/TECHNICAL.md, API compatibility).
- Never put secrets or environment-specific values here.
- Generated files, never edited by hand: `tools.json` is written by `just mcp-server tools` (`cargo run -p mcp-server --bin mcp-tools -- --out packages/mcp-contract/tools.json`); `just mcp-server tools-check` fails in CI when it is out of date. Commit it in the same PR as the tool change.
