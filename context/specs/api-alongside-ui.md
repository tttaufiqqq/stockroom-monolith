# Spec: JSON API alongside the Inertia UI

Status: SUPERSEDED. Implemented on 2026-12-13, then removed from this app by `remove-api.md`.
The API now lives in the separate `stockroom-api` repo.

## Goal

Add a JSON API under `/api` that exposes the same features as the Inertia UI, so other clients (mobile,
scanners, scripts, or a future separate frontend) can use Stockroom. The UI keeps working unchanged.

Decided with the user: keep the Inertia/React UI (Option A), add the API in the same repo, authenticate API
clients with bearer tokens. A later split into separate backend and frontend is expected, so business logic
must live in `src/actions/`, not in handlers.

## Requirements

| ID | Requirement |
|----|-------------|
| API-1 | `POST /api/login` takes `email` and `password` and returns `{ token, user }`. Same rate limits as the web login (5/min per account+IP, 20/min per IP). Bad credentials return 401/422 JSON, never a redirect. |
| API-2 | `POST /api/logout` revokes only the token used for the request. Returns 204. |
| API-3 | Tokens are random, shown once at login, and stored only as a SHA-256 hash. One user may hold many tokens (one per device). |
| API-4 | Every `/api` route except login requires `Authorization: Bearer <token>`. Missing or invalid token returns 401 JSON. |
| API-5 | Same roles as the UI. Admin-only actions (adjust stock, resolve alert, create/edit products and suppliers, delete categories and suppliers) return 403 JSON for staff. The existing policies are reused, not copied. |
| API-6 | Read endpoints: `GET /api/products` (the stock list), `/api/products/{id}`, `/api/alerts?status=`, `/api/suppliers`, `/api/categories`. |
| API-7 | Write endpoints: products (store, update), `POST /api/products/{id}/transactions`, alert acknowledgement and resolution, suppliers (store, update, destroy), categories (store, destroy). |
| API-8 | Validation failures return 422 with field errors as JSON. Business rules are identical to the UI: stock cannot go below zero, ledger is append-only, a supplier with products cannot be deleted. |
| API-9 | Creating a product, updating a product or supplier, and recording a movement still call `reorder::raise_alerts()` exactly as the UI does. |
| API-10 | Web routes, Inertia handlers and the React pages keep their current behaviour. |
| API-11 | `GET /api/version` stays public. |

## Design

- **One handler module per resource under `src/http/handlers/api/`** (`products`, `stock_transactions`,
  `alerts`, `suppliers`, `categories`, `tokens`). Each returns `Json<...>` / `Created` / `NoContent`.
  No shared "API base" abstraction.
- **Reuse input structs.** `ProductInput`, `SupplierInput`, `StockMovement` become `pub(crate)` and are used
  by both web and API handlers. Open question to verify first: `Valid<T>` must accept a JSON body as well as
  a form body. If it does not, add a thin API-only input type instead of changing the web one.
- **Move `signed_quantity`** from `handlers/stock_transactions.rs` into `actions/stock.rs` so both handlers
  share one copy of the sign rules.
- **Auth guard.** `ApiTokens` implements the framework's `RequestGuard` (see `authentication.md`, "Request
  Guards"). API routes use `Authenticate::via::<ApiTokens>()`. The `api` route group has no session, so
  `login`/`logout` on the session guard cannot be used there; `tokens` handles it directly.
- **Tokens table.** New migration `api_tokens` (`id`, `user_id` FK, `token_hash` unique, `created_at`). New model `ApiToken` in `src/models/api_token.rs`. Changing a password revokes
  all of the user's tokens (matches "signs that user out everywhere" in the docs).
- **Pagination.** List endpoints use the framework paginator, 10 per page for transactions as in the UI.
- **CORS.** `src/config/cors.rs` already covers `api/*` with `origins: Any` and `credentials: false`, which
  is fine for bearer tokens. Tighten `origins` when a real frontend origin exists. No change now.

## Files Changed

New:
- `context/specs/api-alongside-ui.md` (this file)
- `database/migrations/<date>_create_api_tokens_table.rs`
- `src/models/api_token.rs`
- `src/http/guards.rs`
- `src/http/handlers/api/mod.rs`
- `src/http/handlers/api/{tokens,products,stock_transactions,alerts,suppliers,categories}.rs`
- `tests/api_{auth,inventory,catalog}.rs`, `tests/products.rs`

Modified:
- `src/routes/api.rs` (routes)
- `src/http/mod.rs`, `src/http/handlers/mod.rs`, `src/models/mod.rs` (module declarations)
- `src/app.rs` (register the guard if the framework requires it)
- `src/http/handlers/{products,suppliers,categories,stock_transactions,reorder_alerts}.rs` (inputs made
  `pub`, rules moved to actions)
- `src/http/handlers/{alert_acknowledgements,alert_resolutions}.rs` (call the shared actions)
- `src/actions/{stock,reorder}.rs` and new `src/actions/catalog.rs` (rules shared by web and API)
- `Cargo.toml`, `Cargo.lock` (`sha2`, `hex`)
- `tests/common/mod.rs` (shared test fixtures)
- `src/console/set_password.rs` (revoke tokens on password change)
- `docs/inventory-system.md` (API section) and `README.md` (one line)

Not touched: `resources/`, `package.json`, Vite config, web routes.

## Out of scope

- Removing the React UI, Vite or Node tooling.
- API versioning prefix (`/api/v1`), token scopes or expiry, OpenAPI docs.
- Changing the database schema beyond `api_tokens`.

## Verify

- [ ] `cargo test` passes, including the existing web tests.
- [ ] `cargo clippy --all-targets` and `cargo fmt --check` are clean.
- [ ] Every file under 200 lines.
- [ ] Login returns a token; the token authenticates; logout revokes it; a revoked token gets 401.
- [ ] Staff gets 403 and admin gets 2xx on each admin-only endpoint.
- [ ] Sale larger than stock returns 422 and writes no ledger row.
- [ ] Recording a movement that drops stock to the reorder point creates an alert, same as the UI.
- [ ] Deleting a supplier with products returns 422.
- [ ] 6th login attempt in a minute for one account is rate-limited.
- [ ] Web UI still logs in and records a movement (manual check).
- [ ] `context/progress-tracker.md` updated.

## Deviations found while implementing

- `ProductInput` used `unique(Product::sku, ignore = route("product"))`, which returned 500 on create
  because the create route has no `product` parameter. This broke `POST /products` in the web UI too. It now
  implements `ValidatesRequest` and ignores the route's product only when there is one.
- `GET /api/stock` became `GET /api/products`, the resource-oriented name for the same data.
- Alert acknowledge/resolve and supplier/category delete rules moved to `src/actions/` so the web and API
  handlers cannot drift apart.
