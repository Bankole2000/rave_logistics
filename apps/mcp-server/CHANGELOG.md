# Changelog — mcp-server

All notable changes to this app are recorded here. Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [Semantic Versioning](https://semver.org/) and are tagged `mcp-server-vX.Y.Z`.

## [Unreleased]
### Added
- mcp-server skeleton: MCP over streamable HTTP at `/mcp` (rmcp), with one tool, `platform_status`, which returns api's status, database status and version.
- `GET /health` reporting mcp-server and whether api is reachable (200 when it is, 503 otherwise).
- Tool schema snapshot in `packages/mcp-contract/tools.json`.
### Changed
### Fixed
### Removed
