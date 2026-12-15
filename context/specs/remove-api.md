# Spec: Remove the JSON API from the Inertia app

Status: IMPLEMENTED

## Goal
This app's only client is its Inertia UI, which uses `web.rs`. The bearer-token API
(added by `api-alongside-ui.md`) is unused here. The API now lives in `stockroom-api`. Remove it.

## Requirements
- R1: No `/api` routes, handlers, guard, token model, migration, tests or docs remain.
- R2: Web behaviour is unchanged; `src/actions/*` (shared business rules) stay.
- R3: `user:password` no longer touches API tokens.
- R4: Drop the `sha2` and `hex` dependencies if nothing else uses them.
- R5: The shared dev database is NOT touched. Its `api_tokens` table and migration record
  belong to `stockroom-api` (same migration file name), so no rollback or drop is run here.

## Files Changed
- Deleted: `src/routes/api.rs`, `src/http/handlers/api/`, `src/http/guards.rs`,
  `src/models/api_token.rs`, `database/migrations/2026_12_13_000000_create_api_tokens_table.rs`,
  `tests/api*.rs`, `tests/common/`
- Edited: `src/routes/mod.rs`, `src/app.rs`, `src/http/mod.rs`, `src/http/handlers/mod.rs`,
  `src/models/mod.rs`, `src/console/set_password.rs`, `Cargo.toml`, `README.md`, `AGENTS.md`,
  `docs/inventory-system.md`, `context/specs/api-alongside-ui.md`, `context/progress-tracker.md`

## Verify
- [x] `cargo test`, `clippy --all-targets`, `fmt --check` pass
- [x] `grep -ri "api_token\|ApiToken\|/api"` finds nothing in src/tests/docs
