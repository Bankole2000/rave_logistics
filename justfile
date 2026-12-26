# Task runner for every app (ADR-001; README, Commands). Needs just 1.31 or later.
#   just --list               every recipe, with each app module
#   just <app> <recipe>       one app, e.g. `just api test`
#   just <recipe>             that recipe in every app: install, test, lint, typecheck, build
#
# Each app has apps/<app>/justfile with the recipes dev, test, lint, typecheck and build, and
# one `mod` line below. The all-app recipes find the modules themselves (scripts/each-app.mjs),
# so a new app adds only its `mod` line.

set windows-shell := ["cmd.exe", "/c"]

mod api 'apps/api/justfile'
mod api-contract 'packages/api-contract/justfile'
mod ui 'packages/ui/justfile'
mod worker 'apps/worker/justfile'
mod partners-api 'apps/partners-api/justfile'
mod mcp-server 'apps/mcp-server/justfile'
mod customer-web 'apps/customer-web/justfile'
mod drivers-web 'apps/drivers-web/justfile'
mod customer-app 'apps/customer-app/justfile'
mod admin-web 'apps/admin-web/justfile'
mod vendor-app 'apps/vendor-app/justfile'
mod vendor-web 'apps/vendor-web/justfile'
mod admin-app 'apps/admin-app/justfile'

each := 'node scripts/each-app.mjs --just "' + just_executable() + '" --justfile "' + justfile() + '"'

# List the recipes
default:
    @"{{just_executable()}}" --justfile "{{justfile()}}" --list --list-submodules

# Install dependencies: the pnpm workspace, the Cargo crates, then any app's own install recipe
install:
    pnpm install --frozen-lockfile
    cargo fetch
    {{each}} install --optional

# Test every app
test:
    {{each}} test

# Lint every app
lint:
    {{each}} lint

# Typecheck every app
typecheck:
    {{each}} typecheck

# Build every app
build:
    {{each}} build

# Check the Bruno collection (tools/bruno/api) against the api contract
bruno-check:
    node scripts/bruno-check.mjs --spec packages/api-contract/openapi.json --collection tools/bruno/api
