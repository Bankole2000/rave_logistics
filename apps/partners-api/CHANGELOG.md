# Changelog — partners-api

All notable changes to this app are recorded here. Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [Semantic Versioning](https://semver.org/) and are tagged `partners-api-vX.Y.Z`.

## [Unreleased]
### Added
- partners-api skeleton: `GET /health` reporting partners-api and whether api is reachable (200 when it is, 503 otherwise), with the request ID passed on to api.
- Standard error body (`{"error": {"code", "message"}}`) for every error, including unknown routes; `x-request-id` on every response, keeping one the partner sends.
- CORS for the origins in `PARTNERS_API_CORS_ORIGINS` (none by default: partners call from their servers).
- Developer docs: `/docs` renders the API reference from `/openapi.json`; the same OpenAPI document is committed in `packages/partners-api-contract`.
### Changed
- partners-api listens on `127.0.0.1:18086` by default (was 18084, which another local project uses).
### Fixed
### Removed
