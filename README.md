# Rave Connect Logistics

Lets customers place orders for food and items from nearby restaurants and stores and have them delivered.

## Using this template (delete this section after setup)
This repository was created from an idea-to-MVP starter kit for solo developers and teams of 2–5. It assumes a monorepo with one or more apps (e.g. web, API, mobile); a single-app project simply has one app. The kit does not provision GitHub configuration or deployment; the CI and Dependabot files are intentionally disabled (`.example`) until real commands are configured.

### Start a new project
You need Git, Node.js 20 or later (the scripts and the doc reviewer install nothing), the GitHub CLI signed in (`gh auth login`; add `gh auth refresh -s project` to use a GitHub Project) and, to run the agents, Claude Code (or another agent CLI, see `--cmd` in docs/GITHUB.md).

Once, make the kit a template repository: on GitHub, Settings → General → **Template repository**, or `gh repo edit Bankole2000/mvp-starter-template --template`. Keep that copy clean: improve the kit there, not in the projects made from it.

Then, for each new project:

```bash
gh repo create <owner>/<project> --template Bankole2000/mvp-starter-template --private --clone
cd <project>
scripts/agent doctor
```

Or, on GitHub, open the kit and choose **Use this template** → **Create a new repository**, then `git clone` it. Either way the project starts from one fresh commit rather than the kit's history, and `origin` is the new repository. Without GitHub's template feature: copy the files (not `.git/`), run `git init` and commit, then `gh repo create <owner>/<project> --private --source . --push`.

### Set it up
`scripts/agent doctor` (`node scripts/agent.mjs doctor`; in cmd or PowerShell, `scripts\agent.cmd doctor`) checks every step below that it can see and prints the next one; run it whenever you're unsure where you are.

1. Run `node tools/review.mjs` and fill in **Project setup** in the doc reviewer (see [Reviewing documents](#reviewing-documents)): name, repository, owners and apps.
2. Draft `docs/FEATURES.md` first: the users, actions, resources and surfaces, then the features built from them, grouped into journeys. An agent can draft it from a short description of the idea; a human reviews it, adding features with the reviewer's "+ Add item". The approved features feed every other document.
3. Draft the rest only as deep as the first milestone needs: the PRD's vision, scope, requirements (each listing its features) and open decisions; TECHNICAL's stack and the decisions it forces (which apps exist, ADR-001 monorepo tooling); the M0 and first slice of `docs/ROADMAP.md`. Everything else stays a short stub that is filled in when its milestone is planned. Customize `AGENTS.md`, `docs/GITHUB.md` and `.github/CODEOWNERS`.
4. Review decisions, not prose: the reviewer shows the items that need a decision first (placeholders, TBDs, open decisions, proposed ADRs), and "Approve as drafted" accepts the rest of a document in one step. Each later milestone's planning reviews the document sections it needs.
5. Create the repository. For the GitHub Project, pass `--project-from <number of your template Project>` below to copy it (fields, Status options and views included), `--project <number>` to use one you made, or neither for the label fallback in `docs/GITHUB.md`. Run `bash scripts/setup-github.sh --all --apps <app1,app2,…> --approvals <0 solo, 1 team> [--project <number>] --dry-run` to see what it will do, then again without `--dry-run`. It checks your `gh` login first, then creates labels, the milestones from ROADMAP.md, the branch ruleset and the Project fields (or labels in their place), removes GitHub's unused default labels, and ends with a summary of anything left for you. The project setup review prints the exact command. Write the Project in `docs/GITHUB.md` as `- Project: <owner> #<number>` (or `none` for the label fallback): `scripts/agent` reads it there. Once CI and the risk gate have each run on a pull request, re-run it with `--required-check ci-ok,risk-gate`; from then on, PRs merge by themselves once their checks and agent review pass, except high-risk ones (docs/GITHUB.md, Merging and the risk gate).
6. In milestone M0, work through the M0 checklist in `docs/ROADMAP.md`: create each app from `templates/app/` and each shared package from `templates/package/` (see [Repository layout](#repository-layout)), set up `infra/` if the project uses infrastructure-as-code, and fill in the [Commands](#commands). Then rename `.github/workflows/ci.yml.example` to `ci.yml`, `.github/workflows/release.yml.example` to `release.yml` and `.github/dependabot.yml.example` to `dependabot.yml`, adjusting each to your apps.
7. Approve `docs/FEATURES.md` and `docs/ROADMAP.md` in the doc reviewer: approved documents approve the tasks they cover, so most journeys need no further approval from you. Then ask a planning agent to plan the next milestone with `scripts/agent plan --file <plan.json> --dry-run` and then without `--dry-run` (docs/GITHUB.md, Milestone plans). It checks every approved feature has a task, orders the tasks into waves that run in parallel, writes one plan issue per journey with its wave contract, and says what waits for you (Platform work, open questions: `scripts/agent approve-journey`, run in your own terminal).
8. Start the agents: `scripts/agent swarm --workers 2 --reviewers 1 --wait 120`. Workers claim tasks into their own worktrees and open PRs; reviewers review PRs they didn't write. `scripts/agent digest` (or the "Needs me" Project view) lists what needs you: high-risk merges, questions and approvals.


## Repository layout
```
apps/<app>/          Deployable apps, e.g. apps/web, apps/api, apps/android, apps/desktop
  AGENTS.md          App-specific agent instructions (stack, commands, boundaries)
  CLAUDE.md          Imports AGENTS.md for Claude Code
  CHANGELOG.md       The app's release history; each app is versioned separately
  .env.example       The app's configuration variables
packages/<name>/     Shared code, e.g. packages/api-contract, packages/design-tokens
  AGENTS.md          Purpose, consumers and change rules
  CLAUDE.md          Imports AGENTS.md for Claude Code
infra/               Infrastructure-as-code for all environments (optional)
  AGENTS.md          Infrastructure rules: plan, never apply without approval
docs/                Project-wide documents; one set for all apps
templates/app/       Starting files for a new app; copy to apps/<app>/
templates/package/   Starting files for a new package; copy to packages/<name>/
templates/infra/     Starting files for infra/
.github/workflows/   ci.yml (every PR) and release.yml (tagged releases, signed native builds)
tools/, scripts/     Repository tooling
```

App, package and infra folders are created by M0 tasks, not shipped empty. The workspace tool (pnpm/npm workspaces, Turborepo, Nx, uv, Gradle, …) is chosen in `docs/TECHNICAL.md` (ADR-001), and the infrastructure tool in ADR-002.

## Conventions
- **Placeholders:** text wrapped in double curly braces marks something to fill in. Run `bash scripts/check-placeholders.sh` to list any that remain (`templates/` and `docs/reviews/` are skipped). Write `TBD` for genuine unknowns; TBD is never an approved decision. A value that could be a setting (a threshold, interval, limit or period) isn't a TBD: write it as a configurable setting with a default (AGENTS.md).
- **Document status:** every document in `docs/` has a header with Status, Owner, Version and Last updated. Status moves Draft → In review → Approved → Superseded. Material changes to an Approved document return it to In review and bump the version.
- **IDs:** feature IDs (`U-` users, `A-` actions, `R-` resources, `S-` surfaces, `J-` journeys, `FT-` features) and requirement and artifact IDs (`OBJ-`, `FR-`, `NFR-`, `BR-`, `FLOW-`, `UI-`, `API-`, `ADR-`, `TC-`, `TASK-`) are stable. Never renumber or reuse an ID; mark removed items as deprecated instead.
- **Apps:** app names (`web`, `api`, `android`, `desktop`, …) are used consistently in folder names, `app:` labels, commit scopes (`feat(web): …`), CI job names and release tags (`web-v1.2.0`). Packages and `infra` use the same names as commit scopes.
- **Configuration:** anything in a web, mobile or desktop app's configuration ships to users and is public. Only server-side apps may hold secrets.
- **Scripts:** run scripts as `bash scripts/<name>.sh`. This works on Windows (Git Bash), macOS and Linux without needing the executable bit, which Git on Windows does not set.
- **Single sources of truth:** what the product does lives in `docs/FEATURES.md`; commands in [Commands](#commands) below; milestones in `docs/ROADMAP.md`; task status in the GitHub Project (or its labels).
- **Checks:** `bash scripts/check-placeholders.sh` and `node scripts/check-features.mjs` (FEATURES.md references, PRD links and its generated parts; `--write` regenerates them) run in CI.

## Reviewing documents
Documents drafted or changed by an agent are reviewed by a human with `tools/doc-reviewer.html`:

1. Run `node tools/review.mjs`. It opens the doc reviewer in your browser, straight onto the documents: `README.md`, `AGENTS.md`, `docs/*.md` and the saved reviews in `docs/reviews/` (shown read-only). Documents are read fresh every time you press **reload**, and reviews save straight into `docs/reviews/`, in any browser. The groups and folders are set at the top of `tools/build-bundle.mjs`; add more there (e.g. an `experiments/` group). Type your name at the top so your reviews record it. (Without the server: run `node tools/build-bundle.mjs` and open `tools/doc-reviewer.html` from disk; Chrome and Edge then ask once for the project folder when saving.)
2. Fill in **Project setup** first: project name, repository, owners, apps and conventions. These facts are used across many files, including CODEOWNERS, CI and the GitHub setup script; the repository and default branch are detected from `.git` where possible. They answer the matching placeholders in every document.
3. Each document card has **Read** and **Review**. **Read** shows the document rendered, with contents, search, Mermaid diagrams and working links between documents; double-click a paragraph, row or list item (or use its **Review** button) to decide on it. **Review** goes item by item (keys `1` `2` `3` decide, arrows move, `A` adds an item). Only what changed is shown: items you accepted in an earlier review and that are unchanged since are carried forward (the review files in `docs/reviews/` record them), and boilerplate (the document header, introduction, "How this file works", "Approval") is approved with the document. Items that need a decision, and items the agent asks you to look at, come first ("Decisions first"; switch to "Document order" in the review header). Flag or modify what needs to change, fill in short placeholders (commands, names, URLs), add missing items, and give the document a verdict. Open placeholders are highlighted; those answered by setup or filled in turn green. **More options** on a card holds the bulk actions: **✓ Accept rest** accepts everything you haven't decided on (also in the review header, and **✓ All** next to a section heading; the review file notes how many items were accepted that way), **Approve as drafted** accepts everything undecided and sets the verdict to Approved in one step (the agent then records that approval in the document), and **Review everything** shows every item again. In `FEATURES.md`, **+ Add item** builds a feature from the lists with dropdowns ("+ New" adds a user, action, resource, surface or journey) or takes one described in words. Progress is saved in the browser, so you can stop and come back.
4. Open **Export reviews**. The setup and each reviewed document get one file for `docs/reviews/` (e.g. `2026-11-25-project-setup.md`, `2026-11-25-PRD.md`). **Save** writes it there; a document whose review asks for nothing new since its last file is not saved again. **Submit as pull request** (shown once the repository is known) opens GitHub with the file ready in `docs/reviews/`: choose *Create a new branch… and start a pull request*, or *Propose changes* without write access; long reviews are copied to the clipboard to paste in. Or **Download** the files and move them into `docs/reviews/`. Commit them (or merge the pull request).
5. The editor agent in `scripts/agent swarm` applies open reviews (or ask an agent to). It edits the documents, records a resolution for each entry (see AGENTS.md, "Applying doc reviews") and opens a pull request, which you review and merge: document changes are high risk.
6. Repeat until the verdict is Approved. A verdict of Approved with changes counts as approval once the agent has applied every requested change as written; the agent then sets Status to Approved.

## Local development
- Prerequisites:
  - Rust: the toolchain in `rust-toolchain.toml` (rustup installs it on first use).
  - Node: the version in `.nvmrc`, and pnpm at the version in the root `package.json` (`packageManager`; `corepack enable` provides it).
  - just 1.31 or later (modules), the task runner for every app (ADR-001).
  - Docker, for the local database (`docker-compose.yml`).
  - Installed apps also need the Tauri prerequisites: the Android SDK and NDK for Android, and Xcode on macOS for iOS. Each app's Commands block lists what it needs.
- Configure: for each app, copy `apps/<app>/.env.example` to `apps/<app>/.env` and supply local values. The root `.env.example` covers repository-wide tooling only.
- Local services: `docker compose up -d` starts the databases and services in `docker-compose.yml` (from `docker-compose.yml.example` in M0). Put your own extra services in `docker-compose.override.yml` (gitignored; Compose loads it automatically). Defaults for ports, hosts and CORS are in `docs/TECHNICAL.md`, Local development.

### Trying the api by hand (Bruno)
`tools/bruno/api` is a [Bruno](https://www.usebruno.com/) collection with a request for every api operation.
1. Start api (`just api dev`), open Bruno, choose **Open Collection** and select `tools/bruno/api`, then pick the **local** environment.
2. Run **auth / Request code**. api's console sender prints the code in the terminal running api (`[dev message sender] sms to … Your RaveConnect sign-in code is …`).
3. Put that code in the environment's `code` variable and run **auth / Sign in**. It saves the session token, which every other request uses.
4. Staff requests need a staff account: invite the first admin with `cargo run -p api --bin invite-admin -- --phone <number>` and sign in with that number.

When an api operation is added or removed, add or remove its request in the same PR; `just bruno-check` fails in CI otherwise.

## Commands
This section is the single source of truth for project commands. Other documents and agents refer here. Use "All apps" to check everything before a PR; use an app's block when working inside that app. There is one block per app, package with its own checks, and `infra`; add or delete blocks to match. Write N/A where a command doesn't apply. Keep the blocks separate (blank lines between them), so changes to different apps don't conflict.

### Repository scripts
- Setup status and the next step: `scripts/agent doctor`
- Review documents: `node tools/review.mjs` (the doc reviewer, live, saving into `docs/reviews/`)
- Agent workflow: `scripts/agent <command>` (or `node scripts/agent.mjs`; in cmd or PowerShell, `scripts\agent.cmd`); `scripts/agent help` lists the commands (docs/GITHUB.md, Agent workflow)
- Run agents: `scripts/agent swarm --wait 120` (workers, reviewers, fixers and editors), or one loop: `scripts/agent loop --role work --name worker-1` (docs/GITHUB.md, Running agents)
- What needs you: `scripts/agent digest` (`--watch 300` to keep it open), or the "[Digest] Needs me" issue
- Tidy up and catch stalled work: `scripts/agent cleanup`
- Test the scripts: `node --test scripts/test/`
- Features check: `node scripts/check-features.mjs`
- Bruno collection check: `just bruno-check` (every api operation has a request in `tools/bruno/api`, and every request matches an operation)
- GitHub setup: `bash scripts/setup-github.sh --all --project 6 --dry-run` (without `--dry-run` it changes GitHub: owner only)

### All apps (repo root)
Every app has the same recipes, so `just <app> <recipe>` works for each (e.g. `just api test`), and the commands below run the recipe in every app. `just` alone lists the recipes.
- Install: `just install`
- Test: `just test` (api's tests need `docker compose up -d`)
- E2E: N/A
- Lint: `just lint`
- Typecheck: `just typecheck`
- Build: `just build`

### customer-web
The web app for customers (apps/customer-web; see its AGENTS.md): Vue 3 SPA built with Vite. Run from the repo root after `just install`; each recipe builds `packages/ui` first. The api URL comes from `VITE_API_URL` (default http://127.0.0.1:18082; `.env.example`).
- Run locally: `just customer-web dev` (http://127.0.0.1:13001; start api with `just api dev` to see its health)
- Test: `just customer-web test` (Vitest with @vue/test-utils)
- E2E: N/A
- Lint: `just customer-web lint` (ESLint and Prettier)
- Typecheck: `just customer-web typecheck` (vue-tsc)
- Build: `just customer-web build` (typecheck, then `dist/`)

### customer-app
The app for customers (apps/customer-app; see its AGENTS.md): Tauri 2 with a Vue 3 UI, for Android (9+, API 28) and iOS (16+). Run from the repo root after `just install`; the UI recipes build `packages/ui` first. The api URL comes from `VITE_API_URL` (`.env.example`; on the Android emulator use http://10.0.2.2:18082).
- Prerequisites: Rust (rust-toolchain.toml) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS. For Android: Android Studio with the SDK, NDK and the Rust Android targets (`rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android`), and `ANDROID_HOME`, `NDK_HOME` and `JAVA_HOME` (Android Studio's JBR) set. For iOS: macOS with Xcode; the iOS project isn't generated yet (run `pnpm --filter customer-app tauri ios init` once on a Mac).
- Run locally: `just customer-app android` (emulator or device; start api with `just api dev`), `just customer-app ios` (macOS only), or `just customer-app dev` (a desktop window, for quick UI work)
- Test: `just customer-app test` (Vitest with @vue/test-utils)
- E2E: N/A
- Lint: `just customer-app lint` (ESLint and Prettier; rustfmt for `src-tauri`)
- Typecheck: `just customer-app typecheck` (vue-tsc)
- Build: `just customer-app build` (the UI, then clippy with warnings as errors and `cargo build` of `src-tauri`; no Android or iOS packages)

### drivers-web
The web app for drivers (apps/drivers-web; see its AGENTS.md): Vue 3 SPA built with Vite. Run from the repo root after `just install`; each recipe builds `packages/ui` first. The api URL comes from `VITE_API_URL` (default http://127.0.0.1:18082; `.env.example`).
- Run locally: `just drivers-web dev` (http://127.0.0.1:13002; start api with `just api dev` to see its health)
- Test: `just drivers-web test` (Vitest with @vue/test-utils)
- E2E: N/A
- Lint: `just drivers-web lint` (ESLint and Prettier)
- Typecheck: `just drivers-web typecheck` (vue-tsc)
- Build: `just drivers-web build` (typecheck, then `dist/`)

### drivers-app
- Run locally: {{command}}
- Test: {{command}}
- E2E: {{command or N/A}}
- Lint: {{command}}
- Typecheck: {{command or N/A}}
- Build: {{command}}

### admin-app
The app for staff (apps/admin-app; see its AGENTS.md): Tauri 2 with a Vue 3 UI, for Android (9+, API 28), iOS (16+) and desktop (Windows 10, macOS 15, Ubuntu 24.04 LTS). Run from the repo root after `just install`; the UI recipes build `packages/ui` first. The api URL comes from `VITE_API_URL` (`.env.example`; on the Android emulator use http://10.0.2.2:18082).
- Prerequisites: Rust (rust-toolchain.toml) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS. For Android: Android Studio with the SDK, NDK and the Rust Android targets (`rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android`), and `ANDROID_HOME`, `NDK_HOME` and `JAVA_HOME` (Android Studio's JBR) set. For iOS: macOS with Xcode; the iOS project isn't generated yet (run `pnpm --filter admin-app tauri ios init` once on a Mac).
- Run locally: `just admin-app android` (emulator or device; start api with `just api dev`), `just admin-app ios` (macOS only), or `just admin-app desktop` (the desktop app on Windows, macOS or Linux; `dev` is the same)
- Test: `just admin-app test` (Vitest with @vue/test-utils)
- E2E: N/A
- Lint: `just admin-app lint` (ESLint and Prettier; rustfmt for `src-tauri`)
- Typecheck: `just admin-app typecheck` (vue-tsc)
- Build: `just admin-app build` (the UI, then clippy with warnings as errors and `cargo build` of `src-tauri`; no Android or iOS packages)

### admin-web
The web app for staff (S-11) (apps/admin-web; see its AGENTS.md): Vue 3 SPA built with Vite. Run from the repo root after `just install`; each recipe builds `packages/ui` first. The api URL comes from `VITE_API_URL` (default http://127.0.0.1:18082; `.env.example`).
- Run locally: `just admin-web dev` (http://127.0.0.1:13004; start api with `just api dev` to see its health)
- Test: `just admin-web test` (Vitest with @vue/test-utils)
- E2E: N/A
- Lint: `just admin-web lint` (ESLint and Prettier)
- Typecheck: `just admin-web typecheck` (vue-tsc)
- Build: `just admin-web build` (typecheck, then `dist/`)

### api
Run from the repo root. First time: `docker compose up -d` (local PostgreSQL with PostGIS on 127.0.0.1:15482) and `cp apps/api/.env.example apps/api/.env`.
- Run locally: `just api dev`, or `cargo run -p api` (listens on http://127.0.0.1:18082; try `GET /health`)
- Test: `just api test`, or `cargo test -p api` (needs the local database)
- Lint: `just api lint`, or `cargo fmt --all -- --check` and `cargo clippy -p api --all-targets -- -D warnings`
- Typecheck: N/A (covered by the build)
- Build: `just api build`, or `cargo build -p api --release`
- Migrations: run when api starts; manually `sqlx migrate run --source apps/api/migrations` (needs DATABASE_URL)
- Contract: `just api contract` (`just api contract-check` verifies it is up to date), or `cargo run -p api --bin openapi -- --out packages/api-contract/openapi.json` (add `--check`)
- First admin: `cargo run -p api --bin invite-admin -- --phone <number>` (or `--email <address>`), then sign in with that number or address

### api-contract
The api contract package `@rave/api-contract` (packages/api-contract): `openapi.json` from api and the typed TypeScript client generated from it. Run from the repo root after `just install`.
- Run locally: N/A (a package; `just api dev` runs the api it calls)
- Test: `just api-contract test`, or `pnpm --filter @rave/api-contract test`
- Lint: `just api-contract lint`, or `pnpm --filter @rave/api-contract lint` (ESLint and Prettier)
- Typecheck: `just api-contract typecheck`, or `pnpm --filter @rave/api-contract typecheck`
- Build: `just api-contract build`, or `pnpm --filter @rave/api-contract build`
- Client types: `just api-contract generate` after every api contract change (openapi-typescript writes `src/schema.ts` with `-o`); `just api-contract check` fails when they are out of date

### ui
Shared Vue components and design tokens, `@rave/ui` in `packages/ui` (see its AGENTS.md). Run from the repo root after `pnpm install`. A change here also needs the checks of every client app that uses it.
- Run locally: `just ui dev` (rebuilds `dist/` on every change)
- Test: `just ui test` (Vitest with @vue/test-utils)
- E2E: N/A
- Lint: `just ui lint`
- Typecheck: `just ui typecheck`
- Build: `just ui build` (also compiles `consumer-check/` against the built types)

### worker
Run from the repo root. First time: `docker compose up -d` (PostgreSQL on 127.0.0.1:15482 and Redis on 127.0.0.1:16382) and copy `apps/worker/.env.example` to `apps/worker/.env`. api must have run its migrations once (`just api dev`), since the outbox table is api's.
- Run locally: `just worker dev` (listens on http://127.0.0.1:18083: `GET /health`, and the jobs dashboard at `/`)
- Test: `just worker test` (needs PostgreSQL and Redis)
- Lint: `just worker lint`
- Typecheck: N/A (covered by the build)
- Build: `just worker build`

### vendor-web
The web app for vendors (S-08) (apps/vendor-web; see its AGENTS.md): Vue 3 SPA built with Vite. Run from the repo root after `just install`; each recipe builds `packages/ui` first. The api URL comes from `VITE_API_URL` (default http://127.0.0.1:18082; `.env.example`).
- Run locally: `just vendor-web dev` (http://127.0.0.1:13003; start api with `just api dev` to see its health)
- Test: `just vendor-web test` (Vitest with @vue/test-utils)
- E2E: N/A
- Lint: `just vendor-web lint` (ESLint and Prettier)
- Typecheck: `just vendor-web typecheck` (vue-tsc)
- Build: `just vendor-web build` (typecheck, then `dist/`)

### vendor-app
The app for vendors (apps/vendor-app; see its AGENTS.md): Tauri 2 with a Vue 3 UI, for Android (9+, API 28), iOS (16+) and desktop (Windows 10, macOS 15, Ubuntu 24.04 LTS). Run from the repo root after `just install`; the UI recipes build `packages/ui` first. The api URL comes from `VITE_API_URL` (`.env.example`; on the Android emulator use http://10.0.2.2:18082).
- Prerequisites: Rust (rust-toolchain.toml) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS. For Android: Android Studio with the SDK, NDK and the Rust Android targets (`rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android`), and `ANDROID_HOME`, `NDK_HOME` and `JAVA_HOME` (Android Studio's JBR) set. For iOS: macOS with Xcode; the iOS project isn't generated yet (run `pnpm --filter vendor-app tauri ios init` once on a Mac).
- Run locally: `just vendor-app android` (emulator or device; start api with `just api dev`), `just vendor-app ios` (macOS only), or `just vendor-app desktop` (the desktop app on Windows, macOS or Linux; `dev` is the same)
- Test: `just vendor-app test` (Vitest with @vue/test-utils)
- E2E: N/A
- Lint: `just vendor-app lint` (ESLint and Prettier; rustfmt for `src-tauri`)
- Typecheck: `just vendor-app typecheck` (vue-tsc)
- Build: `just vendor-app build` (the UI, then clippy with warnings as errors and `cargo build` of `src-tauri`; no Android or iOS packages)

### partners-api
Run from the repo root. Copy `apps/partners-api/.env.example` to `apps/partners-api/.env` for local settings (the defaults work).
- Run locally: `just partners-api dev` (listens on http://127.0.0.1:18086: `GET /health`, and the API reference at `/docs`; start api with `just api dev` for a healthy check)
- Test: `just partners-api test` (no database: tests use a stub api)
- Lint: `just partners-api lint`
- Typecheck: N/A (covered by the build)
- Build: `just partners-api build`
- Contract: `just partners-api contract` writes `packages/partners-api-contract/openapi.json`; `just partners-api contract-check` fails when it is out of date

### mcp-server
Run from the repo root. Copy `apps/mcp-server/.env.example` to `apps/mcp-server/.env` for local settings (the defaults work).
- Run locally: `just mcp-server dev` (MCP over streamable HTTP at http://127.0.0.1:18085/mcp, and `GET /health`; start api with `just api dev` for a healthy status). Try it with MCP Inspector: `npx @modelcontextprotocol/inspector`, transport "Streamable HTTP", URL `http://127.0.0.1:18085/mcp`
- Test: `just mcp-server test` (no database: a real MCP client against a stub api)
- Lint: `just mcp-server lint`
- Typecheck: N/A (covered by the build)
- Build: `just mcp-server build`
- Tool schemas: `just mcp-server tools` writes `packages/mcp-contract/tools.json`; `just mcp-server tools-check` fails when it is out of date

Infrastructure (if `infra/` exists): plan {{command}} · validate/lint {{command}}. Applying is a release step; see `docs/DEPLOYMENT.md`.

## Documentation
- [Features](docs/FEATURES.md)
- [Product requirements](docs/PRD.md)
- [Design](docs/DESIGN.md)
- [Technical specification](docs/TECHNICAL.md)
- [Roadmap](docs/ROADMAP.md)
- [Testing](docs/TESTING.md)
- [Deployment and operations](docs/DEPLOYMENT.md)
- [GitHub protocol](docs/GITHUB.md)
- [Agent instructions](AGENTS.md) (each app, package and `infra/` also has its own AGENTS.md)
- Changelogs: `apps/<app>/CHANGELOG.md`
- [Document reviews](docs/reviews/)

## License
MIT. See [LICENSE](LICENSE).
