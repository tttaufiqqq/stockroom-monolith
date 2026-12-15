# Stockroom documentation (monolith)

This is the **monolith**: one Rust app that serves the pages and the data, with React pages delivered
through Inertia. There is no JSON API here. The split version is `stockroom-api` + `stockroom-web`.

| Document | Read it to learn |
|---|---|
| [inventory-system.md](inventory-system.md) | The product: roles, stock ledger, database, business rules, setup, testing |
| [architecture.md](architecture.md) | How this app is built: Inertia request cycle, layers, shared props, folder map |
| [the-three-repos.md](the-three-repos.md) | How `stockroom`, `stockroom-api` and `stockroom-web` relate and when to choose which |

Also in the repository root: [`../CLAUDE.md`](../CLAUDE.md) and [`../AGENTS.md`](../AGENTS.md) (rules for contributors and AI agents), and
[`../context/specs/`](../context/specs/) (design decisions).

Framework documentation: [Laravel for Rust](https://laravel.com/rust/docs) (API reference on
[docs.rs](https://docs.rs/laravel-rust)), and [Inertia](https://inertiajs.com). The Markdown docs for the exact
installed version are in the `laravel-rust` crate's `docs/` folder inside your Cargo registry.
