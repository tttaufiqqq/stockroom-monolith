# Architecture of the monolith

One Rust process serves HTML, assets and form handling. React renders the pages in the browser, but the
**server chooses the page** and supplies its data. That contract is called Inertia.

## Layers

```
 Browser ──────────────────────────────────────────────────────────────┐
   React pages (resources/js/pages)  ◀─ page name + props ─┐            │
                                                            │            │
 ┌─ middleware (web group) ──────────────────────────────┐ │            │
 │ session cookie · CSRF · HandleInertiaRequests         │ │            │
 └───────────────────────────┬───────────────────────────┘ │            │
                             ▼                              │            │
 ┌─ routes/web.rs ──────────────────────────────────────┐  │            │
 │ guest group: /login        auth group: everything else│  │            │
 └───────────────────────────┬───────────────────────────┘ │            │
                             ▼                              │            │
 ┌─ handlers (src/http/handlers) ────────────────────────┐  │            │
 │ GET  → inertia::render("Suppliers", props!{…}) ───────┼──┘            │
 │ POST → validate → action → flash toast → redirect     │               │
 └───────────────────────────┬───────────────────────────┘               │
                             ▼                                           │
 ┌─ actions (src/actions) ── business rules ─────────────┐               │
 └───────────────────────────┬───────────────────────────┘               │
                             ▼                                           │
 ┌─ models + policies ───────▶ PostgreSQL ───────────────┘               │
```

## The Inertia request cycle

First visit (a full page load):

```
 Browser                                              Server
   │  GET /suppliers                                     │
   │────────────────────────────────────────────────────▶│ handler: inertia::render("Suppliers", props)
   │  200 text/html  (resources/views/app.html)          │
   │    <div id="app" data-page='{"component":"Suppliers",│
   │                              "props":{…},"url":…}'> │
   │◀────────────────────────────────────────────────────│
   ▼ resources/js/app.tsx boots Inertia, which loads
     resources/js/pages/Suppliers.tsx and renders it with the props
```

Every later click (no page reload):

```
 <Link href="/alerts"> clicked
   │  GET /alerts    X-Inertia: true                     │
   │────────────────────────────────────────────────────▶│ same handler
   │  200 application/json                               │
   │  { "component":"Alerts", "props":{…}, "url":"/alerts" }
   │◀────────────────────────────────────────────────────│
   ▼ Inertia swaps the page component; the layout stays
```

A write:

```
 useForm().post('/suppliers', data)
   │  POST /suppliers   X-Inertia + X-XSRF-TOKEN         │
   │────────────────────────────────────────────────────▶│ validate input
   │                                                     │   bad  → redirect back, errors in the `errors` prop
   │                                                     │   good → action runs, flash("toast", "Supplier added.")
   │  303 → /suppliers                                   │
   │◀────────────────────────────────────────────────────│
   │  GET /suppliers  (follows the redirect)             │
   ▼ page re-renders with fresh props and the toast
```

## Props every page receives

`src/http/middleware/handle_inertia_requests.rs` shares these with **every** page, so layouts need no extra calls:

```
 name        app name
 auth.user   { name, role }  or null
 auth.can    { manageCatalog, adjustStock, resolveAlerts }   from the policies
 openAlerts  number shown on the Alerts nav badge
 flash.toast one-time message after a redirect (read with `usePage().flash`)
 errors      validation errors from the last submit (a prop)
```

Their TypeScript shape is `Shared` in `resources/js/types.ts`.

## How a page is found

```
 Rust:   inertia::render("Products/Show", props!{ … })
                              │
                              ▼  name maps to a file
 React:  resources/js/pages/Products/Show.tsx   (default export = the page)
```

If the name has no matching file the page fails to render, so rename both sides together.

## The files that connect server and browser

| Concern | Server side | Browser side |
|---|---|---|
| Which page to show | `inertia::render("Name", props!{…})` in a handler | `resources/js/pages/Name.tsx` |
| The data a page gets | the `props!{…}` list | the page's `Props` interface + `resources/js/types.ts` |
| Shared data | `handle_inertia_requests.rs` | `usePage<Shared>().props` |
| Writes | handler for `POST/PUT/DELETE` in `routes/web.rs` | `useForm`, `router.delete` |
| Validation messages | `#[validate(...)]` on the input struct | `errors` from `useForm` |
| Toast messages | `inertia::flash("toast", …)` | `Toast` in `components/layout.tsx` |
| Page shell | `resources/views/app.html` | `resources/js/app.tsx` |
| Dev assets | `vite.config.ts` (laravel + inertia plugins) | `npm run dev` |

## Folder map

```
src/
├── app.rs                   routes, middleware, session auth
├── routes/web.rs            every route (guest group, auth group, 404 fallback)
├── http/
│   ├── handlers/            one file per resource: dashboard, products, suppliers, …
│   └── middleware/          handle_inertia_requests.rs
├── actions/                 stock, reorder, catalog: the business rules
├── models/                  tables as Rust types, plus policies
└── console/                 user:password, …
resources/
├── js/
│   ├── app.tsx              boots Inertia
│   ├── pages/               one component per Inertia page
│   ├── components/          layout, ui (Button, Modal …), icons, forms
│   └── types.ts             shapes of the props
├── css/app.css              Tailwind and the modal animation
└── views/app.html           the HTML shell
database/                    migrations, seeders
tests/                       pages.rs (every page renders, permissions), inventory.rs, security.rs, products.rs
```

## Why there is no API here

The only client is this app's own UI, which Inertia serves through `routes/web.rs`. A JSON API would be
unused code and extra attack surface, so it was removed (`context/specs/remove-api.md`). If a second client
appears, use `stockroom-api`, or add an `api.rs` route file: see [the-three-repos.md](the-three-repos.md).

More on the product and the database: [inventory-system.md](inventory-system.md).
