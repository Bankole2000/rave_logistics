# Technical Specification

Status: In review | Owner: @bankole2000 | Version: 0.7 | Last updated: 2026-12-11
References: FEATURES.md, PRD.md, DESIGN.md, Starpath (`starpath.md` in the Starpath repository)
<!-- review:focus ADR-007, ADR-009, customer-app, admin-app, vendor-app, "Development stand-ins", "Minimum operating system versions", "Geospatial services (Starpath)", "Live tracking", "packages/geo" -->

## Architecture overview
Accepted (ADR-001 to ADR-008). All eight client apps use one Vue UI stack. The four web apps run in the browser. The four installed apps wrap the same kind of Vue UI in Tauri for Android, iOS and, for admin-app and vendor-app, desktop. Every client calls `api`, the only owner of the database. `partners-api` and `mcp-server` are thin Rust services. They authenticate their own callers (partner API keys, agent connections) and call `api` with service credentials, so business rules live in one place. `worker` runs the timed and background work: order acceptance timeouts, driver offers, notifications, payout calculation and partner webhooks. It takes jobs from a queue in Redis, which also fans live updates out between api instances (ADR-007). Routing, maps, geocoding and live tracking come from Starpath (ADR-009). Jobs are first written to an outbox table in PostgreSQL in the same transaction as the change that needs them, then relayed to Redis, so no job is lost if a process stops in between.

```mermaid
flowchart LR
  subgraph Clients["Vue clients"]
    W["customer-web, drivers-web,<br/>vendor-web, admin-web<br/>(browser)"]
    T["customer-app, drivers-app,<br/>vendor-app, admin-app<br/>(Tauri: mobile / desktop)"]
  end
  P["Partner systems"] --> PA["partners-api"]
  AG["AI agents"] --> MCP["mcp-server"]
  W -- "HTTPS + WebSocket" --> API["api"]
  T -- "HTTPS + WebSocket" --> API
  PA -- "service credentials" --> API
  MCP -- "service credentials" --> API
  API --> DB[("PostgreSQL + PostGIS<br/>data and job outbox")]
  API --> RD[("Redis<br/>job queue, live-update fan-out")]
  WK["worker"] --> RD
  WK --> DB
  WK --> API
  API --> EXT["Payment, SMS/OTP,<br/>push (FCM/APNs)"]
  WK --> EXT
  API --> SP["Starpath<br/>routing, maps, places,<br/>tracking"]
  WK --> SP
  T -- "driver positions<br/>(device token)" --> SP
  EXT -- "webhooks" --> API
```

Live tracking (FR-010, FR-024) goes over WebSockets from `api`, which relays driver positions from Starpath. drivers-app sends positions (R-10) straight to Starpath tracking with a session-scoped device token that api issues when a driver goes online. Nearest-store sourcing (FR-006) and nearest-driver dispatch (FR-021) find candidates (PostGIS for stores, Starpath for online drivers) and rank them by road time with Starpath (Geospatial services).

## Components
One row per deployable app in `apps/`, per shared package in `packages/`, and for `infra/` if used. App names match folder names, `app:` labels and release tags. Kinds: web client, mobile client, desktop client, server/API, worker, shared package, infrastructure.

| Component | Path | Kind | Stack and version | Deploys to | Owner | Requirements |
|---|---|---|---|---|---|---|
| customer-web | apps/customer-web | Web client | Vue 3 + TypeScript SPA built with Vite (Vue Router, Pinia), see ADR-004; may move to Nuxt if SEO becomes important | {{hosting}} | @bankole2000 | {{FR IDs}} |
| customer-app | apps/customer-app | Mobile client | Tauri 2 shell (Rust) with a Vue 3 + TypeScript UI, see ADR-005; minimum Android 9 (API 28), iOS 16 | {{App Store / Google Play}} | @bankole2000 | {{FR IDs}} |
| drivers-web | apps/drivers-web | Web client | Vue 3 + TypeScript SPA built with Vite (Vue Router, Pinia), see ADR-004 | {{hosting}} | @bankole2000 | {{FR IDs}} |
| drivers-app | apps/drivers-app | Mobile client | Tauri 2 shell (Rust) with a Vue 3 + TypeScript UI, see ADR-005; minimum Android 9 (API 28), iOS 16; background location and push depend on the M0 spike | {{App Store / Google Play}} | @bankole2000 | {{FR IDs}} |
| admin-app | apps/admin-app | Mobile client, Desktop client | Tauri 2 shell (Rust) with a Vue 3 + TypeScript UI, see ADR-005; minimum Android 9 (API 28), iOS 16, Windows 10, macOS 15, Linux (Ubuntu 24.04 LTS) | {{App Store / Google Play; desktop download or store}} | @bankole2000 | {{FR IDs}} |
| admin-web | apps/admin-web | Web client | Vue 3 + TypeScript SPA built with Vite (Vue Router, Pinia), see ADR-004 | {{hosting}} | @bankole2000 | {{FR IDs}} |
| api | apps/api | Server/API | Rust (stable, pinned in `rust-toolchain.toml`), axum on tokio, sqlx, PostgreSQL with PostGIS; OpenAPI generated with utoipa, see ADR-003 and ADR-006 | {{hosting}} | @bankole2000 | {{FR IDs}} |
| worker | apps/worker | Worker | Rust, sharing crates with api; jobs from a Redis queue fed by a PostgreSQL outbox, see ADR-007 | {{hosting}} | @bankole2000 | {{FR IDs}} |
| vendor-web | apps/vendor-web | Web client | Vue 3 + TypeScript SPA built with Vite (Vue Router, Pinia), see ADR-004 | {{hosting}} | @bankole2000 | {{FR IDs}} |
| vendor-app | apps/vendor-app | Mobile client, Desktop client | Tauri 2 shell (Rust) with a Vue 3 + TypeScript UI, see ADR-005; minimum Android 9 (API 28), iOS 16, Windows 10, macOS 15, Linux (Ubuntu 24.04 LTS) | {{App Store / Google Play; desktop download or store}} | @bankole2000 | {{FR IDs}} |
| partners-api | apps/partners-api | Server/API | Rust, axum; OpenAPI generated with utoipa; also serves the developer docs (S-15) | {{hosting}} | @bankole2000 | {{FR IDs}} |
| mcp-server | apps/mcp-server | Server/API | Rust, official MCP Rust SDK (`rmcp`) | {{hosting}} | @bankole2000 | {{FR IDs}} |
| api-contract | packages/api-contract | Shared package | OpenAPI 3.1 spec generated from api, plus a generated TypeScript client (openapi-typescript, openapi-fetch) | Not deployed | @bankole2000 | — |
| partners-api-contract | packages/partners-api-contract | Shared package | OpenAPI 3.1 spec generated from partners-api; the public reference | Not deployed | @bankole2000 | — |
| mcp-contract | packages/mcp-contract | Shared package | Snapshot of the MCP tool schemas (JSON Schema) | Not deployed | @bankole2000 | — |
| ui | packages/ui | Shared package | Vue components and design tokens shared by every client | Not deployed | @bankole2000 | — |
| domain | packages/domain | Shared package | Rust crate: domain types and rules shared by api, worker, partners-api and mcp-server | Not deployed | @bankole2000 | — |
| geo | packages/geo (created with the first task that needs it) | Shared package | Rust crate: the `GeoProvider` interface, its Starpath implementation (types generated from Starpath's published OpenAPI, pinned version) and the development stand-in (ADR-009); used by api and worker | Not deployed | @bankole2000 | FR-002, FR-004 to FR-007, FR-010, FR-014, FR-021, FR-024, FR-033 |
| infra | infra/ | Infrastructure | OpenTofu, see ADR-002 | {{cloud accounts / environments}} | @bankole2000 | — |

## Local development
Defaults that avoid the usual clashes on a developer machine; change them only with a reason.
- **Ports:** uncommon ones, so the apps don't collide with other local tools (3000, 5173, 8000 and 8080 are often taken): api 18082, worker 18083, partners-api 18086 (moved from 18084 on 2026-12-11, which family-story's api uses), mcp-server 18085; local PostgreSQL 15482 and Redis 16382 (`docker-compose.yml`); web dev servers 13001 to 13004; Tauri UIs 13011 to 13014. A local Starpath uses 19400 to 19499. Record each app's port in its `.env.example`.
- **Host:** use `127.0.0.1`, not `localhost`, in URLs and bind addresses. `localhost` can resolve to IPv6 first, which adds a delay to every database connection on some systems and makes some dev servers listen on IPv6 only.
- **Databases and other services** run in `docker-compose.yml` (committed) with trust authentication on `127.0.0.1` for local use and CI only, so no password sits in the repository. Each developer's extra services (caches, queues, other databases) go in a gitignored `docker-compose.override.yml`, which Compose loads automatically; commented-out services there cost nothing until needed. Turn off automatic restarts for local containers.
- **CORS:** each server reads the allowed client origins from configuration (e.g. `API_CORS_ORIGINS`), with defaults for every local client: the web dev server and the desktop and mobile shells.
- **Maps and location:** locally and in CI, api uses the geo stand-in (`GEO_PROVIDER=stand-in`), so no Starpath is needed. To run against a real one, set `GEO_PROVIDER=starpath`, `STARPATH_URL` and `STARPATH_API_KEY` (Geospatial services, below). A local Starpath uses its own port block, 19400 to 19499 (gateway 19480, tracking 19482), so it runs beside this project without clashes.

## Repository and workspace
- Monorepo tooling: see ADR-001. There are two workspaces at the root and one task runner across both:
  - **pnpm workspaces** for the Vue apps and the TypeScript packages (`packages/ui`, `packages/api-contract` client).
  - **A Cargo workspace** for the Rust apps (`apps/api`, `apps/worker`, `apps/partners-api`, `apps/mcp-server`), each Tauri app's `src-tauri` crate and the Rust packages (`packages/domain`).
  - **`just`** runs tasks across both from one root `justfile`, with the same recipe names for every app (e.g. `just test api`, `just lint vendor-web`, and `just test` for every app). A recipe calls `cargo` or `pnpm --filter <app>` as the app needs. CI picks the apps a change affects with path filters, not with the task runner.
- Dependency rules: apps may depend on packages; packages never depend on apps; apps never import from another app's folder.
- Code style:
  - Rust: `rustfmt`, and `clippy` with warnings as errors.
  - TypeScript and Vue: ESLint (with `eslint-plugin-vue`) and Prettier, typechecked with `vue-tsc`.
- Generated code is committed, and each generator writes its own output file:
  - The OpenAPI specs in `packages/api-contract` and `packages/partners-api-contract` come from a binary in each server (`--out <file>`).
  - The TypeScript client comes from openapi-typescript (`-o <file>`).
  - CI fails when any of these is out of date.
- Toolchains are pinned: `rust-toolchain.toml`, `.nvmrc` and `packageManager` in the root `package.json`; the README lists the minimum `just` version.

Commands are listed in the README [Commands](../README.md#commands) section, not here.

## Modules
Significant modules within each component.

| Component | Module | Responsibility | Dependencies | Requirements |
|---|---|---|---|---|
| {{Component}} | {{Module}} | {{Purpose}} | {{Dependencies}} | FR-001 |

## Domain and data model
Start from the resources (R-) in FEATURES.md: each stored resource becomes an entity, "Belongs to" becomes a relationship, and derived resources become queries or views. The users (U-) and the actions each may take (the coverage matrix) become the roles and permissions.

api owns the database; other components go through its API. Migrations are in `apps/api/migrations/`.

- **users, sign_in_codes and sessions** (R-30, ADR-008): `users` is one row per person (a verified phone number, unique, and `suspended_at`). Customer, driver, vendor and staff details will be separate tables pointing at it, so one number is one identity. `sign_in_codes` holds a hash of each one-time code, its attempts and expiry. `sessions` holds a SHA-256 hash of each session token, the device name, `last_seen_at` and `revoked_at`.
- **staff_members and staff_invitations** (R-22): a staff member is a user with one role (support, operations, admin, hr, finance or management) and `suspended_at`. An invitation names a phone number or an email address, a role and an expiry (`STAFF_INVITATION_DAYS`, default 7); it is accepted when that number or address signs in. A new invitation replaces a pending one for the same destination. Users now have a phone number, an email address or both.
- {{Other entities, fields, relationships, constraints and indexes, as they are added.}}

## API and integrations
| ID | Operation | Input/output | Auth and errors | Requirement |
|---|---|---|---|---|
| API-001 | {{Method/path or operation}} | {{Contract}} | {{Policy/errors}} | FR-001 |

{{External integrations, timeouts, retries, idempotency, events/workflows where needed}}

### API contracts
Every server app has a contract package. List every consumer, including other servers.

| Provider | Contract | Consumers | Consumer auth | Compatibility rule |
|---|---|---|---|---|
| api | packages/api-contract | customer-web, customer-app, drivers-web, drivers-app, vendor-web, vendor-app, admin-web, admin-app | {{user sessions/tokens}} | {{Installed-client window (below)}} |
| api | packages/api-contract | partners-api, mcp-server, worker (server-to-server) | {{service credentials, never a user's token}} | {{Rolling-deploy window}} |
| partners-api | packages/partners-api-contract | External partner systems (U-12) | {{partner API keys}} | {{Public API versioning, e.g. /v1 additive only}} |
| mcp-server | packages/mcp-contract | AI agents (U-13) | {{agent connection tokens (R-31)}} | {{Tool schema versioning}} |
| Starpath gateway and tracking (external, provider) | Starpath's `packages/contracts` (`openapi/gateway.v1.yaml`, `openapi/tracking.v1.yaml`, `asyncapi/tracking.v1.yaml`), pinned in packages/geo | api, worker (through packages/geo); drivers-app sends positions to Starpath tracking only, with a session-scoped device token | RaveConnect's Starpath application credential (api and worker only); device tokens issued per driver session | Starpath's rules: additive within `/v1`, `COMPAT_WINDOW_MONTHS` (default 12) for installed clients |

### API compatibility
- Clients and servers use generated or shared types from the contract package; they don't hand-write request shapes.
- Versioning: additive changes only within `/v1`; breaking changes need `/v2`. This applies to api and to partners-api, whose consumers are external systems that RaveConnect can't update.
- Installed clients (mobile, desktop) cannot be force-updated instantly. A provider with installed-client consumers supports every client version released in the last {{N months / N versions}}.
- Server-to-server: services deploy independently, so for the duration of a rollout both the old and new version of each service are live. Every change must work with the previous version of each consumer and provider.
- Breaking a field or endpoint: add the replacement → release consumers that use it → wait out the compatibility window → remove the old one. Record each step in an ADR.
- Forced upgrade: {{how an installed client learns its version is unsupported, e.g. a minimum-version endpoint checked at startup}}.

## Geospatial services (Starpath)
Routing, maps, geocoding and live tracking come from Starpath, the shared self-hosted geospatial platform (ADR-009), not from a commercial maps provider. Service zones (R-21), stores' locations and delivery radii, and customers' saved addresses stay in RaveConnect's own PostGIS: they are RaveConnect's business data, not shared geography.

| RaveConnect needs | Requirements | Starpath capability | Starpath milestone |
|---|---|---|---|
| Delivery fee and ETA: road distance and duration from store to drop-off | FR-004, FR-005, FR-033 | `POST /v1/routes` (motorcycle or car profile, by vehicle type) | M3 |
| The nearest open store with the items, and the nearest available driver, by road time | FR-004, FR-006, FR-021 | `POST /v1/matrix` to rank candidates; `GET /v1/tracking/nearby` for online drivers | M3, M6 |
| Address search and the address of a map pin (customer addresses, store locations) | FR-002, FR-014 | `GET /v1/geocode`, `/v1/reverse-geocode`, `/v1/places` | M5 |
| Maps in the customer, recipient, driver, vendor and staff apps | FR-002, FR-007, FR-010, FR-014, FR-024 | Vector tiles and styles, rendered with MapLibre | M4 |
| Driver positions, live tracking and position history | FR-007, FR-010, FR-021, FR-024, FR-033 | Tracking sessions, position ingest, WebSocket stream, history | M6 |

How RaveConnect uses it:
- **Only api and worker call Starpath,** through `packages/geo`: a `GeoProvider` interface with a Starpath implementation and a development stand-in. Clients, partners-api and mcp-server never hold a Starpath credential: they go through api, which applies RaveConnect's own permissions first. Partners get quotes and tracking (FT-085, FT-091) and agents get tracking (FT-094) the same way.
- **Credentials and isolation:** each environment has its own Starpath application (e.g. `raveconnect-staging`, `raveconnect-production`) whose credential, `STARPATH_API_KEY`, is a secret of api and worker only, with just the scopes RaveConnect uses. Starpath derives the application from the credential, so RaveConnect's drivers and positions are never visible to other applications on the same deployment.
- **Driver positions:** when an approved driver goes online, api opens a Starpath tracking session for them and gives drivers-app a session-scoped device token. The app sends its position straight to Starpath tracking every `LOCATION_INTERVAL_SECONDS` (default 10), in the background too (the M0 spike, ADR-005, proves background location; the target is Starpath's ingest URL), and buffers it while offline. Going offline, suspension and sign-out close the session.
- **Following a delivery:** customers, the recipient's SMS link (FR-007), operations, partners and agents follow it through api's WebSocket (ADR-007). api checks RaveConnect's permissions and relays the driver's position from Starpath's stream, with the ETA recalculated by `DELIVERY_ETA_REFRESH_SECONDS` (default 30). Nobody but api and the driver's app connects to Starpath.
- **Quotes:** the delivery fee applies the zone's pricing to Starpath's road distance; the ETA is the store's prep time plus road time. An order stores the distance, duration and Starpath dataset version it was quoted on, so a later map update never changes a confirmed fee.
- **Sourcing and dispatch:** PostGIS still finds candidate stores (open, delivering to the address within their radius, every item in stock) and Starpath finds online drivers within `DISPATCH_RADIUS_METERS` (default 5000). Up to `MATCH_CANDIDATES` (default 10) of each are ranked by road time with one matrix call. "Nearest" means the shortest road time, not the shortest straight line.
- **Saved places stay in RaveConnect:** customers' addresses and landmark notes are personal data, stored in RaveConnect's database; Starpath only answers searches and reverse lookups.
- **Maps in the clients:** MapLibre (`maplibre-gl`) in the shared Vue UI (`packages/ui`), so web and Tauri apps share one map component, with styles from Starpath. Every map shows "© OpenStreetMap contributors" with Starpath's attribution, as OpenStreetMap's licence requires. How clients load tiles without a credential is open (below).
- **Failures:** each call has a timeout (`STARPATH_TIMEOUT_MS`, default 3000) and only idempotent reads are retried. While Starpath is unavailable, new quotes and orders are refused with 503 `maps_unavailable`; deliveries in progress continue, and drivers-app keeps buffering positions.
- **Development stand-in:** `GEO_PROVIDER=stand-in` (the default locally and in CI) gives deterministic answers: straight-line distance × `STANDIN_ROUTE_FACTOR` (default 1.3) at `STANDIN_SPEED_KMH` (default 25), a small fixture list of places for search, and in-process tracking. Release builds refuse it, like the other development stand-ins (Security and privacy). Tests never call a real Starpath.
- **Coverage:** the Starpath deployment RaveConnect uses must hold a dataset covering every state with a service zone.

Open:
- **When Starpath is ready.** Starpath is in its M1. RaveConnect's M1 needs maps and address search for store locations (Starpath M4, M5); M2 needs routing, maps, places and tracking (M3 to M6); M3's operations map needs M4 and M6. Drafted: build against the stand-in and launch only once those Starpath milestones are deployed where RaveConnect runs. The alternative is a temporary commercial provider behind `GeoProvider`. Owner: @bankole2000. Needed before M1 is planned.
- **Map tiles in the clients.** Starpath serves tiles to authenticated applications, and RaveConnect's clients can't hold a credential. Either Starpath issues short-lived, read-only client tokens per application (Starpath FT-097, proposed for its M4), or api proxies tiles with caching. Owner: @bankole2000. Needed before the first map is built.

## Infrastructure
- Tool and layout: see ADR-002 and `infra/AGENTS.md`. {{e.g. modules/ plus environments/<env>/}}
- What it manages: {{networks, databases, hosting, DNS, queues, secret store entries; per environment}}
- What it does not manage: {{e.g. app stores, third-party SaaS configured by hand; list them so nothing is forgotten}}
- State: {{remote backend and locking}}. Applying changes is a release step (DEPLOYMENT.md).

## Third-party services and costs
| Service | Used by | Purpose | Plan / tier | Expected monthly cost | Limits and lock-in notes |
|---|---|---|---|---|---|
| {{Service}} | {{component}} | {{Purpose}} | {{Free / paid tier}} | {{Estimate}} | {{Quotas, exit path}} |
| Starpath (internal, self-hosted) | api, worker (packages/geo); drivers-app (position ingest); every client that shows a map | Routing, matrices, geocoding, map tiles and styles, live tracking (Geospatial services, ADR-009) | Internal: a RaveConnect application on a shared Starpath deployment | No per-request fee; RaveConnect's share of running the Starpath host | Limits are Starpath's per-application rate limits and request bounds. The `GeoProvider` interface is the exit path |
| OpenStreetMap data (through Starpath) | every client that shows a map | The map, roads and places behind routing and geocoding | Open data | Free | ODbL: every map shows "© OpenStreetMap contributors" |

## Error handling
{{How errors are classified, surfaced to users (messages, codes) and to developers; retry and fallback rules; offline behavior for mobile and desktop; what must never be shown to users}}

## Logging and observability
{{What each component logs and at which level, structured format, request/correlation IDs passed from client to server and between services, crash reporting for mobile and desktop, what must never be logged (secrets, personal data), metrics and tracing. Alerting and dashboards are in DEPLOYMENT.md.}}

## Security and privacy
- Client apps (web, mobile, desktop) are public: their code and configuration ship to users. They hold no secrets; anything they can access, an attacker can too. All authorization is enforced server-side.
- Internal apps (e.g. admin, ops) are still public on the internet unless the network says otherwise; they rely on server-side authorization like any other client.
- Server-to-server calls use service credentials scoped to what the caller needs, never a forwarded user token.
- **Identity and sessions** (ADR-008): everyone signs in with a phone number and a one-time code. Limits are settings: `AUTH_CODE_TTL_SECONDS` (300), `AUTH_CODE_MAX_ATTEMPTS` (5), `AUTH_CODE_RESEND_SECONDS` (60), `AUTH_CODE_MAX_PER_HOUR` (5) and `AUTH_SESSION_IDLE_DAYS` (90). Requesting a code answers the same way whether or not the number has an account. Only hashes of codes and tokens are stored, and codes and tokens are never logged; phone numbers are logged masked.
- **Email sign-in:** codes go to an email address only when it belongs to a user or has a pending staff invitation, so email is never a way to sign up; the answer is the same either way.
- **Staff roles and permissions:** each staff role has a fixed list of permissions (`apps/api/src/auth/roles.rs`), taken from the staff rows of the coverage matrix in FEATURES.md. Every staff endpoint checks its permission on the server; clients get the list from `GET /v1/me` only to show the right tools. Suspending a staff member (FT-073) revokes all their sessions and blocks sign-in until they are reinstated. The first admin of an environment is invited with the `invite-admin` command.
- **Development stand-ins for providers** (owner, 2026-11-28): until the SMS, email and payment providers are chosen, api uses console stand-ins behind the provider interfaces. The message sender (`MessageSender`, `AUTH_CODE_SENDER=console`) prints SMS and email messages, one-time codes included, to the console. The payment stand-in, built with the payment features, logs each charge, transfer and refund and confirms it as the provider would. Release builds refuse every stand-in, so a deployed environment can't run without real providers. Choosing a provider later means adding an implementation of the same interface.
- **Location data:** drivers' live positions and position history are held by Starpath, in RaveConnect's application scope; RaveConnect keeps each delivery's route and addresses. Retention and deletion of location history must be applied in both, through Starpath's retention settings and deletion APIs for its part. Positions are never logged in full; logs carry delivery and driver ids, not coordinates.
- {{Input validation, secrets storage, sensitive data, threat mitigations, retention}}

## Technical decisions
| ID | Decision | Rationale | Status |
|---|---|---|---|
| ADR-001 | Monorepo tooling: one repository with pnpm workspaces and a Cargo workspace at the root, and `just` alone as the task runner across both (owner, 2026-11-28). | The repo has two languages, and each is best served by its own native workspace. Tauri's `src-tauri` crates join the Cargo workspace like any other crate. A root `justfile` gives every app the same commands without wrapper `package.json` files for the Rust apps. `just` has no build cache or affected-app filtering: cargo and Vite cache their own builds, and CI picks the affected apps with path filters. Alternatives: Turborepo (caching and `--filter`, but wrapper files for the Rust apps); Nx (heavier, Rust support is a plugin); separate repositories (rejected: contracts drift between them). | Accepted |
| ADR-002 | Infrastructure-as-code: OpenTofu, with remote state and locking in the chosen cloud's storage. | One tool across providers, open source, Terraform-compatible. Which hosting provider to use is an open decision (below), and the IaC tool doesn't depend on it. Alternatives: Terraform (same model, BSL license); Pulumi (code instead of HCL, a second runtime); no IaC with hand-configured managed hosting (fastest start, but drift and no review of changes). | Accepted |
| ADR-003 | Backend: Rust (stable) with axum on tokio, sqlx and PostgreSQL with PostGIS for api, worker, partners-api and mcp-server. | Owner preference. Predictable latency and low cost per instance for location ingest (every online driver every `LOCATION_INTERVAL_SECONDS`) and dispatch. sqlx checks SQL at compile time. PostGIS gives indexed nearest-neighbour queries for nearest-store sourcing and nearest-driver dispatch, plus zone polygons (R-21). The costs are slower iteration and longer builds than TypeScript, and a smaller hiring pool. Alternative: TypeScript on Node (one language across the stack, faster to start). | Accepted |
| ADR-004 | Web clients: Vue 3 + TypeScript single-page apps built with Vite. No server-side rendering for now. | Owner preference, and SEO doesn't matter yet: every web app except customer-web sits behind sign-in. If customer-web later needs store and product pages indexed by search engines, it moves to Nuxt (Vue with SSR). Keeping components in `packages/ui` and data access in `packages/api-contract` keeps that move cheap. Alternative: Nuxt from the start (SEO ready, but a server to run for every web app). | Accepted |
| ADR-005 | Installed apps: Tauri 2 with a Vue UI for customer-app, drivers-app, admin-app and vendor-app. Mobile (Android, iOS) for all four, and desktop for admin-app and vendor-app. | One UI stack with the web apps, a Rust core that matches the backend, small binaries, and desktop plus mobile from one project. Risk: drivers-app needs location updates while backgrounded or locked (FT-053) and reliable push for offers that time out in `DRIVER_OFFER_TIMEOUT` (FT-050). Tauri's official geolocation plugin is foreground-only, and remote push (FCM, APNs) needs community plugins or a custom native plugin. Mitigation: a spike in M0 (ROADMAP.md) proves both on real Android and iOS devices before drivers-app work starts. If the spike fails, drivers-app uses Capacitor with the same Vue code, whose background geolocation and push plugins are mature. Alternatives: Capacitor for every mobile app (mobile only, so desktop would still need Tauri or Electron); Flutter or native (a second UI stack). | Accepted |
| ADR-006 | API contracts: OpenAPI 3.1 generated from the Rust handlers with utoipa and committed in the contract packages. A typed TypeScript client is generated with openapi-typescript and openapi-fetch. MCP tool schemas are committed as a snapshot. | The code is the single source of truth, clients never hand-write request shapes, and CI fails when a spec or client is out of date. Alternative: spec-first with generated Rust stubs (harder to keep idiomatic in axum). | Accepted |
| ADR-007 | Background jobs and live updates: Redis from the start (owner, 2026-11-28), run in `docker-compose.yml` locally and as the hosting provider's managed Redis when deployed. Redis holds the job queue consumed by worker (e.g. apalis with its Redis backend, including scheduled jobs for timeouts such as `DRIVER_OFFER_TIMEOUT`), with a web dashboard showing queued, running, failed and retried jobs. It fans live updates (WebSockets from api) out between api instances with pub/sub, and kept each online driver's latest position until ADR-009 moved positions to Starpath. **Outbox:** api never enqueues directly. It writes each job to an `outbox` table in the same PostgreSQL transaction as the change that needs it, and a relay in worker moves outbox rows to Redis and marks them sent, so no job is lost and none is created for a change that rolled back. Jobs are idempotent, because the relay may deliver one twice. | People can see and act on jobs (queue depth, failures, retries) from the start, and live updates, driver positions and caching need Redis anyway, so one service covers all of them. The outbox keeps the transactional guarantee a PostgreSQL queue gave. Alternatives: a PostgreSQL queue with `LISTEN/NOTIFY` (no extra service, but little visibility into jobs); RabbitMQ (better built-in queue monitoring and delivery guarantees, but weak delayed delivery, and Redis would still be needed for live updates, so two services); a cloud queue such as SQS (tied to the hosting choice, and an emulator locally). | Accepted |
| ADR-008 | Authentication: one identity per person (`users`, keyed by verified phone number), signed in with a one-time code. Sessions are opaque random bearer tokens (`rcs_` prefix, 256 bits) stored as SHA-256 hashes and checked on every request; no JWTs. The same token works for web, mobile and desktop clients. Code delivery sits behind a `CodeSender` interface; until the SMS provider is chosen, only a console sender exists and release builds refuse it. Roles and permissions (FT-072) build on `users`. | A session can be revoked at once, which sign-out (FT-005) and suspension (FT-073) need. A database lookup per request is cheap at MVP scale. One identity lets a person be a customer and a driver without two accounts. Email codes, two-factor and social sign-in (FT-098 to FT-102; FR-015, FR-028, FR-036, FR-037) add methods to the same users and sessions. Alternatives: signed JWTs (no lookup, but can't be revoked before expiry without a deny list); a hosted identity service such as Cognito or Auth0 (less code, but a vendor, a cost per user, and SMS still to choose). | Accepted |
| ADR-009 | Geospatial services: routing, maps, geocoding and live tracking come from Starpath, through its gateway and tracking APIs, behind a `GeoProvider` interface (`packages/geo`) with a development stand-in. Only api and worker hold Starpath credentials; drivers-app sends positions with session-scoped device tokens, and api relays them to followers over its WebSockets. Zones, stores and saved addresses stay in RaveConnect's PostGIS (Geospatial services). Replaces the driver positions in Redis (ADR-007) and the "maps provider" open decision | Shared, self-hosted infrastructure with no per-request fees, isolated per application, used by the owner's other location products. Alternatives: Google Maps Platform or Mapbox (fast to start, but per-request costs and lock-in), or running Valhalla, tiles and a geocoder inside RaveConnect (duplicates Starpath). Costs: RaveConnect depends on Starpath's milestones and on a Starpath deployment in every environment | Accepted (@bankole2000, 2026-12-11); the integration details are drafted for review |

## Open decisions and approval
Open decisions:
- Hosting provider and region, chosen for latency to Nigeria, cost, and managed PostgreSQL with PostGIS. Needed before M0 deployment work. Owner: @bankole2000.
- Payment, SMS/one-time-code, email and push providers (PRD, Open decisions). Maps, routing, geocoding and tracking: Starpath (ADR-009); its timing and how clients load map tiles are open (Geospatial services). They don't block development: SMS, email and payments use console stand-ins until then (Security and privacy).

Decided (owner, 2026-11-28):
- **Minimum operating system versions** (Components table), so the installed apps run on devices made since 2020: Android 9 (API 28; most 2020 phones shipped with Android 10, some budget models with Android 9), iOS 16 (iPhone 8 and later), Windows 10, macOS 15 (runs on every Mac sold since 2020) and, for Linux, the second-latest Ubuntu LTS, 24.04. The Linux minimum moves up when a new Ubuntu LTS is released.

Unresolved risk: Tauri mobile background location and push for drivers-app (ADR-005), settled by the M0 spike.

Revision 0.5 reviewed by Bankole on 2026-11-28 with verdict Approved, asking for changes to ADR-001 and ADR-007 (docs/reviews/2026-11-28-TECHNICAL.md). Revision 0.6 applies them, ADR-007 as the owner clarified it on 2026-11-28 (Redis alone, with an outbox), and adds the owner's decisions of the same day (minimum operating system versions, development stand-ins for providers). It is In review for those items.
