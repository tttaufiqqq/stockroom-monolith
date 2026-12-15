<p align="center">
  <a href="https://laravel.com/rust"><img src="https://cdn.simpleicons.org/laravel/FF2D20" height="72" alt="Laravel"></a>
  &nbsp;&nbsp;&nbsp;&nbsp;
  <a href="https://react.dev"><img src="https://cdn.simpleicons.org/react/61DAFB" height="72" alt="React"></a>
</p>

# Stockroom

> **This is a learning project.** It is the monolith version, built to compare with the split `stockroom-api` + `stockroom-web`.
> It has not been reviewed or hardened for production use, so don't rely on it for real stock data.

Inventory and stock alerts for a small retailer. Staff record sales, restocks and returns; the app keeps
stock levels current and raises an alert when a product reaches its reorder point.

Stock is **derived from an append-only transaction ledger** rather than stored as an editable number, so
every change has a person, a time and a reason.

This is the **monolith** version: one Rust app serves the pages and data, and React renders them through
[Inertia](https://inertiajs.com), with no separate API. Built with [Laravel for Rust](https://laravel.com/rust/docs),
Inertia, React, TypeScript, Tailwind CSS and PostgreSQL.

## Features

- Searchable stock list with low and out-of-stock filters
- Record a movement from a popup, with a preview of the new level
- Reorder points suggested from sales velocity and supplier lead time, with a manual override
- Reorder alerts you can acknowledge and resolve
- Admin and staff roles

## Quick start

You need Rust 1.99+, Node 22.18+ (or 24.11+ / 26+) and a PostgreSQL server.

1. Copy `.env.example` to `.env` and set `DATABASE_URL` and `MIGRATION_DATABASE_URL`.
2. Run:

    ```sh
    npm install
    cargo run -- key:generate                      # only if APP_KEY is empty
    cargo run -- migrate --database=migrations
    cargo run -- db:seed                           # optional demo data, refused in production
    npm run dev
    ```

3. Open <http://localhost:8000>.

The demo data creates `admin@example.com` and `staff@example.com`, both with the password `password`.
Change them with `cargo run -- user:password <email>`.

Setting up a new database needs two roles and a few grants: see [Setup](docs/inventory-system.md#setup).

## Documentation

| To learn about | Read |
|---|---|
| Roles, screens and recording stock | [Using the app](docs/inventory-system.md#using-the-app) |
| Database roles, environment files and first run | [Setup](docs/inventory-system.md#setup) |
| Tables, the ERD and rules the database enforces | [Database](docs/inventory-system.md#database) |
| Sales velocity, reorder points and alerts | [Business rules](docs/inventory-system.md#business-rules) |
| Where things are in the code | [Code map](docs/inventory-system.md#code-map) |
| What isn't built yet | [Limitations](docs/inventory-system.md#limitations) |
| How Inertia connects the Rust server to the React pages | [Architecture](docs/architecture.md) |
| How this differs from the split API + web version | [The three projects](docs/the-three-repos.md) |
| All documentation | [docs/README.md](docs/README.md) |

## Tests

```sh
cargo test
npm run types:check && npm run check
```

`cargo test` needs a `.env.testing` file with a database role that can create databases. See
[Testing](docs/inventory-system.md#testing).

## Framework documentation

- **Laravel for Rust**, the backend framework: [guide](https://laravel.com/rust/docs) · [API reference on docs.rs](https://docs.rs/laravel-rust) · [source](https://github.com/laravel/rust-framework). The Markdown docs for the installed version also ship inside the `laravel-rust` crate (`docs/` in your Cargo registry).
- **Inertia**, which connects the Rust handlers to the React pages: [inertiajs.com](https://inertiajs.com)


## Related projects

| Project | What it is |
|---|---|
| [`stockroom`](https://github.com/tttaufiqqq/stockroom-monolith) (this repo) | Monolith: Rust and React in one repo, joined by Inertia |
| [`stockroom-api`](https://github.com/tttaufiqqq/stockroom-api) | Backend only: a Rust JSON API |
| [`stockroom-web`](https://github.com/tttaufiqqq/stockroom-frontend) | Frontend only: a React single-page app |

How they fit together: [docs/the-three-repos.md](docs/the-three-repos.md).

## License

MIT. See [LICENSE.md](LICENSE.md).
