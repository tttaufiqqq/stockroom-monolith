# Spec: Port the split web app's UI changes to the Inertia app

Status: IMPLEMENTED

## Goal
`stockroom-web` gained UI changes after the split. Bring the same behaviour to this
Inertia app so both front ends match. (`GET /` JSON index does not apply: `/` is the dashboard here.)

## Requirements
- R1: Icons (inline SVG, no dependency) on all buttons, link-buttons and nav links; text kept.
- R2: Modals fade/rise in over 160ms on open, nothing on close, off for reduced motion.
- R3: Suppliers add/edit and Categories add use the shared `Modal`; Categories is full width with a header "Add category" button.
- R4: Add product opens a wide modal on Stock; Edit opens it on the product page. The
  `/products/create` and `/products/{id}/edit` pages and handlers are removed.
- R5: Dashboard and product page props include `categories` and `suppliers` for the modal.

## Files Changed
- `resources/js/components/{icons,product-form}.tsx` (new), `ui.tsx`, `layout.tsx`, `css/app.css`
- `resources/js/pages/{Suppliers,Categories,Dashboard,Alerts,Login}.tsx`, `pages/Products/Show.tsx`, `pages/Products/Form.tsx` (deleted)
- `src/http/handlers/{dashboard,products}.rs`, `src/routes/web.rs`, `tests/pages.rs`
- `context/progress-tracker.md`

## Verify
- [x] `cargo test`, `clippy`, `fmt --check`; `npm` type-check, lint and build
