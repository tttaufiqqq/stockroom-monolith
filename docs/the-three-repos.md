# The three Stockroom projects

Stockroom exists as three sibling projects. They implement the same product (an inventory and
stock-alert app) in two different architectures, so you can compare them.

| Project | Architecture | Language and stack | Talks to |
|---|---|---|---|
| `stockroom` | **Monolith.** One app serves pages and data (Inertia) | Rust ([Laravel for Rust](https://laravel.com/rust/docs)) + React, one repo | PostgreSQL |
| `stockroom-api` | **Backend only.** JSON over HTTP | Rust (Laravel for Rust) | PostgreSQL |
| `stockroom-web` | **Frontend only.** Static single-page app | React, TypeScript, Vite | `stockroom-api` |

`stockroom-api` + `stockroom-web` together are the *split* version of `stockroom`.

## Monolith (`stockroom`)

```
 Browser                              stockroom (one Rust process)
┌──────────────────┐   GET /suppliers   ┌──────────────────────────────────────┐
│ React + Inertia  │───────────────────▶│ routes/web.rs                        │
│ (resources/js)   │                    │   └─▶ handler (suppliers.rs)         │
│                  │◀───────────────────│         ├─▶ actions/ (business rules)│
│ renders the page │  { component:      │         └─▶ models ──▶ PostgreSQL    │
│ named in reply   │    "Suppliers",    └──────────────────────────────────────┘
└──────────────────┘    props: {...} }
  session cookie + CSRF token (web middleware group)
```

The server picks *which page* to show and sends its data as props. The browser never calls a JSON API.

## Split (`stockroom-web` + `stockroom-api`)

```
 Browser (localhost:5173)                         stockroom-api (localhost:8000)
┌─────────────────────────────┐  fetch /api/...  ┌──────────────────────────────────┐
│ stockroom-web (static files)│  cookie + header │ routes/api.rs                    │
│                             │─────────────────▶│  ├─▶ guards.rs  (who are you?)   │
│ React Router picks the page │                  │  ├─▶ handler    (what to do?)    │
│ src/api.ts  ── only fetch   │◀─────────────────│  │     ├─▶ actions/ (the rules)  │
│ src/types.ts── JSON shapes  │   JSON           │  │     └─▶ models ──▶ PostgreSQL │
└─────────────────────────────┘                  │  └─▶ middleware (security hdrs)  │
   served by any static host                     └──────────────────────────────────┘
```

The browser decides which page to show. The server only answers questions and enforces rules.

## What is shared and what is not

```
                 stockroom           stockroom-api       stockroom-web
 business rules  src/actions/        src/actions/         (none: UI only)
 database        migrations          migrations           (none)
 who may do what policies            policies             hides buttons only
 pages           Inertia pages       (none)               React Router pages
 auth            session + CSRF      cookie / bearer      sends the cookie
```

The three projects share one **database design**, so they can point at the same PostgreSQL database
during development. The `api_tokens` table belongs to `stockroom-api`.

## Which one should I read first?

- New to the product: `stockroom/docs/inventory-system.md` (or the same file in `stockroom-api`).
- Learning how a split frontend and backend communicate: `frontend-integration.md` in `stockroom-api`
  and `backend-integration.md` in `stockroom-web`.
- Learning how Inertia works: `architecture.md` in `stockroom`.
