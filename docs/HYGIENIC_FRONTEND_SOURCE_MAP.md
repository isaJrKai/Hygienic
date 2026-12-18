# Hygienic frontend source map

Last checked: 18 December 2026

This repository contains two active presentation layers. They have different deployment targets and should not be treated as interchangeable.

## Active application surfaces

| Path | Role | Runtime evidence | Disposition |
|---|---|---|---|
| `web/` | Next.js storefront and customer/seller/specialist workspaces | Deployed as the `hygienic-web` Vercel project; this is the current preview target | Active; keep |
| `frontend/` | Tailwind/HTMX source for the server-rendered Axum/Askama UI assets | `.github/workflows/frontend.yml` builds from `frontend/src/app.css` and copies assets | Active asset source; keep |
| `static/` | Generated CSS and static assets | Axum mounts it with `ServeDir::new("static")` at `/static` | Runtime output; keep |
| `crates/hygienic-web/` | Askama view models and templates | `crates/hygienic-api` has a direct path dependency on this crate and mounts its web router | Active; keep |
| `crates/hygienic-api/` | Axum API and server-rendered Admin/operations routes | Root Cargo workspace; router merges `web::router`; routes include `/admin`, `/practice`, and the older marketplace pages | Active backend; keep |

The Next.js storefront and Axum/Askama application are separate presentation surfaces. The Next.js storefront does not currently contain the Admin route. The secured Admin and operations views are served by the Axum/Askama surface.

The legacy asset pipeline is not an unused standalone frontend: its GitHub Actions workflow builds assets into `static/`, and the API service serves those assets alongside Askama templates. The source and generated output must be kept in sync.

## Quarantined staging material

| Path | Evidence | Disposition |
|---|---|---|
| `part3-source/` | Its README explicitly labels it as source staging that is not wired into the build and says its contents have not been compiled, migrated or tested | Keep quarantined; do not add it to the build or delete it until every staged file is reconciled against the compiled Part 3 modules, migrations and tests |

The staging directory is not an active runtime dependency based on the current workspace and route wiring. That does not by itself prove every staged file is redundant, so it must not be removed as part of a frontend cleanup without a file-by-file reconciliation.

## Colour ownership

The Next.js storefront and the active Askama/HTMX asset source now share the same semantic brand tokens:

- Midnight navy: `#101F3C`
- Deep matte blue: `#174675`
- Royal blue: `#2456A6`
- Neutral and white surfaces: `#F3F5F8`, `#FFFFFF`

The generated `static/css/app.css` is updated with the corresponding source tokens. The frontend asset workflow remains the canonical way to regenerate it after future changes to `frontend/src/app.css`.

## Deployment boundary

- Vercel previews validate the Next.js storefront in `web/`.
- The Admin/Askama surface is served by the separate Axum API service. It is not included in a Vercel storefront preview.
- No Render deployment manifest or Dockerfile was found at the checked repository root or the likely deployment subpaths. The API service's Render build/start configuration therefore remains a dashboard-managed deployment detail and was not inferred or changed here.
- No production deployment was performed as part of this source-map work.
