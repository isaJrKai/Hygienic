# Part 5 — Storefront and application architecture

## Runtime architecture

Hygienic is a single Rust/Axum application with server-rendered Askama views. Page handlers and JSON APIs share the same application state and Postgres repositories; there is no internal HTTP hop or duplicated business logic.

- `hygienic-web` owns presentation types and templates and does not depend on the API crate.
- `hygienic-api::web` owns page handlers, form submissions, CSRF/session middleware, and HTMX fragments.
- `hygienic-api::app` mounts the page router, JSON API router, health checks, and shared state.
- `frontend/` builds Tailwind CSS and copies the pinned HTMX runtime into `static/`.
- Postgres is authoritative for stock, prices, quotes, checkout, payment state, booking access, vendor ownership, and specialist permissions.

## Implemented customer and operator journeys

The current application includes:

- Public home page, hygiene-domain/category discovery, catalogue search, product details, and public vendor storefronts.
- Cart item addition/removal, saved delivery addresses, checkout quote review/expiry refresh, order placement, order history/details, and payment-status polling.
- Email one-time-code sign-in, session refresh/expiry, sign-out, HttpOnly session cookies, signed CSRF protection, private-page no-store headers, and security response headers.
- Specialist discovery/profile, available slots, booking creation, consultation rooms/messages, booking state updates, and reviews.
- Vendor registration, shop overview, product submission, product variants, inventory adjustments, order fulfilment, and order status updates.
- Specialist workspace for services, weekly availability, and booking lifecycle actions.
- Admin queues for vendors, specialists, products, payout destination changes, and audited sensitive consultation access.
- Agent credential creation/revocation and scoped catalogue/cart/quote/checkout APIs.
- `/healthz`, database-backed `/readyz`, `robots.txt`, and `sitemap.xml`.

## Trust and privacy boundaries

- The Rust API connects using the dedicated `hygienic_app` Postgres role; the worker uses `hygienic_worker`. Both roles are login-enabled, non-superuser, and do not bypass RLS.
- Tenant ownership is resolved server-side for vendor, specialist, shopper, agent, and admin workflows. The runtime role receives explicit table grants and RLS policies for protected tables.
- Nine internal/reference tables still have RLS disabled: `audit_log`, `outbox`, `outbox_dead_letters`, `hygiene_domains`, `categories`, `delivery_zones`, `order_transitions`, `platform_settings`, and `booking_transitions`.
- As an immediate least-privilege mitigation, all table privileges for `anon` and `authenticated` were revoked from those nine tables. Their required access is retained only for the private API/worker roles. This removes direct Supabase Data API table reads, but it is **not a substitute for enabling RLS with reviewed table-specific policies**.
- Do not enable RLS on those nine tables by blindly applying the generic advisory SQL: policies must preserve public catalogue reads via the backend, system-only outbox/audit work, and transition guard reads. Add and test policies first.
- Vendor, specialist, shopper, agent, and admin ownership are resolved server-side before tenant-scoped operations. Browser input cannot set prices, totals, stock values, payment success, or review decisions outside validated server-side workflows.
- Consultation messages and account pages are private and are marked no-store/noindex.
- New Supabase projects can use asymmetric signing keys. When no legacy `SUPABASE_JWT_SECRET` is configured, the application validates access tokens through the project's Auth `/auth/v1/user` endpoint. The optional HS256 path remains available for local CI and legacy projects.
- The application never uses a Supabase service-role key for normal requests. Storage policies retain only the helper-function execution grants they require.

## Live project state and operational readiness

The Hygienic production Supabase project is on the same 35 repository migrations plus the three Part 5 production migrations:

- Function search-path hardening for the six helper/trigger functions reported by the Supabase linter.
- Production-safe reference taxonomy: 18 hygiene domains and 25 categories.
- Removal of `anon`/`authenticated` table privileges from the nine RLS-disabled internal/reference tables.

The production catalogue intentionally has zero demo vendors and products. There are also no active delivery zones yet. The full local `supabase/seed.sql` is staging-only and explicitly must not be run in production; its sample delivery fees and sample records are not real operating data. An operator must approve genuine service areas and delivery fees, and real vendors must onboard stock, before orders can be delivered. Vendor registration accepts the supported Kampala division values while delivery zones are being configured.

MTN MoMo, Airtel Money, SMS and WhatsApp adapters must remain disabled until real provider credentials are provisioned and verified. Cash on delivery remains pending shop confirmation; an order is never marked paid without verified payment evidence.

## Production configuration

The public service needs the dedicated `hygienic_app` Supabase **session-pooler** URL (IPv4, port 5432), its role password, Supabase URL and publishable/anon key, a random 32-byte content-encryption key, a random 32-byte CSRF key (base64url without padding), and an OTP pepper. The API requires `HYGIENIC_ALLOW_REMOTE_DB=true` only in its controlled production environment. Configure `APP_BASE_URL` and `APP_ALLOWED_ORIGINS` to the exact deployed host.

Never use the Supabase service-role key or the Postgres owner role as the application database credential.

## Verification

The Rust workflow starts a clean local Supabase instance, applies migrations, tests restricted-role/RLS boundaries, checks SQLx offline metadata, formats, builds, runs Clippy and unit/integration tests, then executes Playwright and accessibility checks. The database workflow validates migrations, seed, SQL lint, database tests, drift, and migration reproducibility. The frontend workflow builds CSS/JS and enforces asset budgets; the worker workflow runs lint, type checks, and unit tests.
