# Spec: split into stockroom-api and stockroom-web

Status: DRAFT, awaiting approval. No code moves until this is approved.

## Goal

Turn the combined Inertia app into two independent projects, each with its own git repo, so the user can
practise running a separate backend and frontend:

- `Dev/stockroom-api`: Rust (Laravel for Rust) JSON API + PostgreSQL. No HTML, no Node.
- `Dev/stockroom-web`: Vite + React + TypeScript single-page app. Talks to the API over HTTP only.

The current `Dev/stockroom` folder is left untouched until the user has checked the two new projects.
Fresh `git init` in each; no GitHub remote is created or pushed to unless the user asks.

## Security standard

Follows OWASP ASVS (V2 authentication, V3 session management, V4 access control, V13 API) and the OWASP
Cheat Sheets for Session Management, CSRF Prevention, REST Security and HTTP Headers.

Browser tokens never touch JavaScript. The SPA authenticates with an **HttpOnly cookie**, not
`localStorage`, so an XSS bug cannot read the credential. Scripts and mobile apps keep using bearer tokens.

| ID | Requirement |
|----|-------------|
| SEC-1 | `POST /api/session` (browser login) sets the token in a cookie with `HttpOnly`, `Secure`, `SameSite=Strict`, `Path=/api`, and a lifetime equal to the token's. The token is never in a response body, URL or log. `DELETE /api/session` revokes it and clears the cookie. |
| SEC-2 | The guard accepts `Authorization: Bearer` first, then the cookie. |
| SEC-3 | **CSRF.** For a cookie-authenticated request with an unsafe method (POST, PUT, PATCH, DELETE), reject with 403 unless `Origin` (or `Referer`) is in the allowlist and the custom header `X-Requested-With: stockroom-web` is present. Bearer requests are exempt because browsers don't attach them automatically. |
| SEC-4 | **CORS** uses an exact origin allowlist from `FRONTEND_ORIGINS` (comma-separated), `credentials: true`, only the needed methods and headers. No `*`. The app refuses to start in production if the list is empty or contains `*`. |
| SEC-5 | **Expiry.** `api_tokens` gains `expires_at`. Browser tokens last 12 hours, bearer tokens 30 days. Expired tokens are rejected and deleted. Logging in again always issues a new token. |
| SEC-6 | Login keeps the existing limits (5/min per account+IP, 20/min per IP), the generic error message and the equal-time password check. `/api/session` shares them. |
| SEC-7 | `SecurityHeaders` on every API response (nosniff, frame deny, referrer policy, HSTS when HTTPS). Authenticated responses add `Cache-Control: no-store`. |
| SEC-8 | In production `Secure` cookies and HTTPS are required. `APP_DEBUG` must be false, so errors never include stack traces or file paths. |
| SEC-9 | The SPA is served with a CSP: `default-src 'self'; script-src 'self'; connect-src 'self' <API origin>; frame-ancestors 'none'`. No `dangerouslySetInnerHTML`, no inline scripts. |
| SEC-10 | Authorization stays server-side on every endpoint (existing policies). The SPA hides admin buttons for convenience only. |
| SEC-11 | Secrets only in git-ignored `.env`; each repo ships `.env.example`. Lockfiles committed. `cargo audit` and `npm audit` run in CI and must pass. |
| SEC-12 | No tokens, passwords or cookies in logs or error reports. |

## Backend requirements (stockroom-api)

| ID | Requirement |
|----|-------------|
| API-S1 | Remove: Inertia, web routes and middleware, session login pages, `resources/`, Vite, Node tooling, `package.json`, `tsconfig.json`, `vite.config.ts`, the SSR and `app.html` view. |
| API-S2 | Keep: `/api/*` handlers, `src/actions`, models, migrations, console commands, seeders, existing tests (web-page tests are replaced by API tests). |
| API-S3 | Add `GET /api/me` returning the user's `id`, `name`, `role` and the open-alert count (what Inertia shared props gave the pages). |
| API-S4 | Add `POST/DELETE /api/session`, the cookie guard, the CSRF check, CORS allowlist, `expires_at` (SEC-1 to SEC-8). |
| API-S5 | Every page in the old UI has an API equivalent. Missing pieces found while porting are added here, not worked around in the SPA. |

## Frontend requirements (stockroom-web)

| ID | Requirement |
|----|-------------|
| WEB-1 | Vite + React 19 + TypeScript + Tailwind 4 + React Router. One small `api.ts` wrapper around `fetch` (`credentials: "include"`, the CSRF header, JSON in/out, 401 sends the user to `/login`). No other HTTP or state library. |
| WEB-2 | Pages ported from `resources/js/pages`: Login, Dashboard (stock list), Product show/form, Alerts, Suppliers, Categories, with the same behaviour and validation messages (shown from the API's 422 `errors`). |
| WEB-3 | Stock list refreshes every 30 seconds as before. |
| WEB-4 | `VITE_API_URL` sets the API base (default `http://localhost:8000`). |
| WEB-5 | Type-check, lint and a small set of tests (api wrapper, login flow, role-based buttons) run in CI. |

## Layout

```
stockroom-api/   src/ database/ tests/ docs/ context/ Cargo.toml .env.example .github/workflows/ci.yml
stockroom-web/   src/ (pages, components, api.ts, types.ts) public/ index.html package.json .env.example
                 .github/workflows/ci.yml context/
```

Each repo gets its own `CLAUDE.md`, `README.md` and `context/` (the specs relevant to it). Files over 200
lines are split as before.

## Order of work

1. Create `stockroom-api` by copying the backend files; strip the UI; get `cargo test` green.
2. Add the security work (SEC-1 to SEC-8, `/api/me`) with tests.
3. Create `stockroom-web`; port pages one at a time; run against the API.
4. Docs, CI for both repos, `git init` and a first commit in each (message format per CLAUDE.md).

## Out of scope

- Creating GitHub repos or pushing; deployment; Docker.
- Refresh tokens, OAuth/OIDC, MFA, password reset by email.
- Deleting the old `Dev/stockroom` folder.

## Verify

- [ ] `stockroom-api`: `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check` pass; no file over 200 lines.
- [ ] `stockroom-web`: type-check, lint, tests and build pass; no file over 200 lines.
- [ ] No `localStorage`/`sessionStorage` use for credentials anywhere in the SPA (grep).
- [ ] Cookie from `/api/session` has HttpOnly, Secure, SameSite=Strict (test asserts the header).
- [ ] Cookie-authenticated POST without the custom header, or with a foreign Origin, gets 403; bearer POST works.
- [ ] A request from a non-allowlisted origin gets no CORS headers; startup fails in production with `*`.
- [ ] Expired token gets 401 and is deleted.
- [ ] Manual: log in through the SPA, record a movement, add a product, resolve an alert, log out.
- [ ] `cargo audit` and `npm audit` report no known high/critical issues.
- [ ] Progress tracker updated in each repo.
