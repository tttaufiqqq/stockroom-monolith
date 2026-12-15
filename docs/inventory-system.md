# Inventory & Stock Alert System

A stock alert system for a small retailer, built with Laravel for Rust, Inertia, React and PostgreSQL.
**Stock is derived from an append-only transaction ledger**, never edited as a counter.

- [Using the app](#using-the-app)
- [Setup](#setup)
- [Database](#database)
- [Business rules](#business-rules)
- [Code map](#code-map)
- [Testing](#testing)
- [Limitations](#limitations)

---

## Using the app

### Roles

| Action | Staff | Admin |
|---|:-:|:-:|
| View stock, products, alerts, suppliers, categories | yes | yes |
| Record a sale, restock or return | yes | yes |
| Acknowledge an alert | yes | yes |
| Adjust stock (correct a count) | | yes |
| Resolve an alert | | yes |
| Add or edit products and suppliers | | yes |
| Add or delete categories, delete suppliers | | yes |

The demo data has one of each, both with the password `password`:
`admin@example.com` and `staff@example.com`. Change these before anyone else uses the app:

```sh
cargo run -- user:password admin@example.com   # asks for a new password, at least 12 characters
```

Changing a password signs that user out everywhere.

### Screens

| Screen | What it does |
|---|---|
| **Stock** (`/`) | Every product with its quantity, reorder point and status. Search by name, SKU, category or supplier, or click a summary card to show low or out-of-stock products. Refreshes every 30 seconds. |
| **Product** (`/products/{id}`) | Current stock, reorder figures, sales velocity, movement history (10 per page) and a form to record a movement. |
| **Alerts** (`/alerts`) | Open, acknowledged and resolved alerts, newest first (up to 100). The badge in the menu counts open ones. |
| **Suppliers**, **Categories** | Maintain the catalog. One that still has products can't be deleted. |

### Recording stock

Click **Record** on the stock list, or use the form on a product page.

| Type | Enter | Effect |
|---|---|---|
| Sale | a positive number | removes stock |
| Restock | a positive number | adds stock |
| Return | a positive number | adds stock (a customer return) |
| Adjust | positive or negative | corrects the count (admin only) |

A movement that would take stock below zero is refused. Past movements can't be edited or deleted:
to fix a mistake, record another movement that cancels it.

---

## Setup

### Requirements

- Rust 1.99 or later
- Node 22.18+, 24.11+ or 26+
- PostgreSQL (developed against 18)

### Database roles

Use two roles, so the running app can't change the schema:

| Role | Used by | Needs |
|---|---|---|
| owner (`dev`) | migrations and tests | create tables; create databases (for test copies) |
| app (`app`) | the running application | read and write rows only |

On a new database, give the app role access to whatever the owner creates, **before** migrating
(run as an administrator; adjust the role names):

```sql
GRANT USAGE ON SCHEMA public TO app;
ALTER DEFAULT PRIVILEGES FOR ROLE dev GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO app;
ALTER DEFAULT PRIVILEGES FOR ROLE dev GRANT USAGE, SELECT, UPDATE ON SEQUENCES TO app;
```

### Environment

Copy `.env.example` to `.env` and set:

```env
DATABASE_URL=postgres://app:<password>@<host>:5432/<database>
MIGRATION_DATABASE_URL=postgres://dev:<password>@<host>:5432/<database>
```

For tests, create `.env.testing` with the owner role:

```env
DB_CONNECTION=postgres
DATABASE_URL=postgres://dev:<password>@<host>:5432/<database>
```

Both files hold passwords and are ignored by git.

### First run

```sh
npm install
cargo run -- key:generate                      # only if APP_KEY is empty
cargo run -- migrate --database=migrations
cargo run -- db:seed                           # optional demo data
npm run dev
```

Then open <http://localhost:8000>. `npm run dev` starts the web server, queue worker, scheduler and Vite.

`db:seed` adds the two demo users, three categories, two suppliers and seven products with a month of
sales. Run it once, on an empty database.

### Running without the dev tools

```sh
npm run build                  # frontend assets
cargo run -- schedule:work     # nightly job, in its own process
cargo run                      # web server
```

---

## Database

### Entities

```
 +------------------+          +------------------+
 |    categories    |          |    suppliers     |
 +------------------+          +------------------+
 | id            PK |          | id            PK |
 | name      unique |          | name             |
 +--------+---------+          | contact_email    |
          | 1                  | contact_phone    |
          |                    | lead_time_days   |
          |                    +--------+---------+
          |                             | 1
          |        +--------------------+
          | *      | *
 +--------v--------v------+
 |        products        |
 +------------------------+
 | id                  PK |
 | sku             unique |
 | name                   |
 | category_id         FK |
 | supplier_id         FK |
 | unit_cost              |
 | unit_price             |
 | reorder_point_override |
 | reorder_quantity       |
 | created_at             |
 +-----------+------------+
             | 1
             |
     +-------+----------+---------------------+---------------------+
     | *                | 1                   | *                   | *
     v                  v                     v                     v
+----------------+ +------------------+ +-----------------+ +--------------------+
| stock_         | |   stock_levels   | | sales_velocity  | |   reorder_alerts   |
| transactions   | +------------------+ +-----------------+ +--------------------+
+----------------+ | product_id PK FK | | id           PK | | id              PK |
| id          PK | | current_quantity | | product_id   FK | | product_id      FK |
| product_id  FK | | last_updated     | | period_start    | | triggered_at       |
| type           | +------------------+ | period_end      | | suggested_quantity |
| quantity       |                      | avg_daily_sales | | status             |
| reference_note |                      +-----------------+ | resolved_by     FK |
| created_by  FK |                                          | resolved_at        |
| created_at     |                                          +---------+----------+
+-------+--------+                                                    | *
        | *                                                           |
        +-----------------------+            +------------------------+
                                | 1          | 0..1
                            +---v------------v----+
                            |        users        |
                            +---------------------+
                            | id               PK |
                            | name                |
                            | email        unique |
                            | password            |
                            | role                |
                            | created_at          |
                            +---------------------+
```

| Table | Holds | Written by |
|---|---|---|
| `users` | people and their role (`admin`, `staff`) | seeder |
| `categories`, `suppliers` | catalog reference data; suppliers carry `lead_time_days` | admins |
| `products` | SKU, name, cost, price, reorder quantity, optional reorder point | admins |
| `stock_transactions` | the ledger: type, signed quantity, note, who and when | the app, insert only |
| `stock_levels` | one running total per product | database triggers |
| `sales_velocity` | average daily sales for a 30-day period | nightly job |
| `reorder_alerts` | alert lifecycle: open, acknowledged, resolved | the app |

The `product_stock` view joins a product to its category, supplier, stock level and latest velocity,
and works out the reorder point. The dashboard, product page and alerts all read it.

`sessions`, `cache` and `jobs` tables also exist for the framework.

### Rules the database enforces

| Rule | How |
|---|---|
| The ledger is append-only | trigger rejects `UPDATE` and `DELETE` |
| `stock_levels` matches the ledger | triggers create the row with the product and update it on each transaction |
| Stock is never negative | check on `stock_levels.current_quantity` |
| Sales are negative; restocks and returns positive; adjustments non-zero | check on `stock_transactions` |
| One unresolved alert per product | partial unique index |
| Categories and suppliers with products, and users with history, can't be removed | restricting foreign keys |

### Differences from the design

- `users` also has `password`, `email_verified_at`, `remember_token` and `updated_at`, which login needs.
- `stock_levels` is maintained by a trigger. The design allowed a trigger or a queue job.
- The `product_stock` view is an addition.

---

## Business rules

These fill in details the design leaves open. Change them here and in code if the shop works differently.

### Sales velocity

Units sold in the last 30 full days, divided by 30. Today is excluded, and only `sale` transactions count.
A product younger than 30 days is still divided by 30, so its velocity starts low.

### Reorder point

```
suggested reorder point = ceil(average daily sales × supplier lead time × 1.5)
reorder point           = manual override, if set; otherwise the suggestion
```

The extra half is safety stock. A product is **low** when its quantity is at or below the reorder point.

Example: 2 sales a day with a 14-day lead time gives `ceil(2 × 14 × 1.5) = 42`.

### Alerts

- Low products get an alert after a stock movement, after a product is added or edited, after a supplier is
  edited, and in the nightly job.
- The suggested quantity is the product's reorder quantity.
- A new product with no stock is low straight away.
- Restocking does **not** close an alert; an admin resolves it. If the product is still low, a new alert opens
  at the next check.

### Nightly job

Scheduled daily: recalculate velocity, then raise alerts. It runs only while the scheduler is running.

---

## Code map

| Concern | Location |
|---|---|
| Routes | `src/routes/web.rs` (list them with `cargo run -- route:list`) |
| Request handlers | `src/http/handlers/` |
| Recording stock | `src/actions/stock.rs` |
| Deleting suppliers and categories | `src/actions/catalog.rs` |
| Velocity and alerts | `src/actions/reorder.rs` |
| Schedule | `src/console/mod.rs` |
| Models and permission policies | `src/models/` |
| Data shared with every page | `src/http/middleware/handle_inertia_requests.rs` |
| Schema, triggers and view | `database/migrations/` |
| Demo data | `database/seeders/mod.rs` |
| Pages | `resources/js/pages/` |
| Shared UI (buttons, modals, layout) | `resources/js/components/` |

Recording a movement runs in one database transaction: lock the product's stock level, refuse if it would
go negative, insert the ledger row (the trigger updates the level), then raise any alert.

Failed logins are limited to 5 a minute for each email and IP address, and 20 a minute for each IP address.

Pages receive only the id and name of other users. Page history is encrypted so the Back button shows nothing
after logout; browsers support this over HTTPS and on `localhost` only.

---

## Testing

```sh
cargo test             # backend
npm run types:check    # TypeScript
npm run check          # frontend lint and format
cargo clippy --all-targets
```

Tests need a reachable PostgreSQL server and a role that can create databases. Each test runs on a copy
named `<database>_test_N` and rolls back afterwards. The copies stay on the server between runs.

`tests/inventory.rs` covers the stock and alert rules; `tests/pages.rs` covers login, permissions and
page rendering.

---

## Limitations

- No user management screens, registration or password reset by email.
- Products can't be deleted or archived.
- Categories can't be renamed.
- The stock list and alerts aren't paginated, which suits a small catalog.
