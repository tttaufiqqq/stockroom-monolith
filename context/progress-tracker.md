# Progress tracker

| Spec | Status | Notes |
|------|--------|-------|
| `specs/api-alongside-ui.md` | Done, pending manual UI check | All automated Verify items pass (`cargo test`, `cargo clippy --all-targets`, `cargo fmt`, files under 200 lines). Not yet done: click through the web UI by hand (log in, record a movement, add a product). |
| `specs/port-ui-polish.md` | Done | Icons, modal animation, modal forms for suppliers/categories/products ported from `stockroom-web`. `/products/create` and `/edit` pages removed. |
| `specs/remove-api.md` | Done | JSON API, token guard/model/migration, `sha2`/`hex` and API tests removed. This app is web-only. The shared dev DB's `api_tokens` table was left alone (owned by `stockroom-api`). |
| Documentation set | Done | `docs/` index, architecture (Inertia cycle), the-three-repos; README logos and Laravel for Rust links. |
| Ready for GitHub | Done | Learning-project note, production guard on the demo seeder, broken doc link removed, git initialised. |
