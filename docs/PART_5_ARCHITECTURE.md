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

- Every protected database operation uses the dedicated `hygienic_app` Postgres role with RLS enabled; the runtime role is not a superuser and does not bypass RLS.
- Vendor, specialist, shopper, agent, and admin ownership are resolved server-side before tenant-scoped operations.
- Browser input cannot set prices, totals, stock values, payment success, or review decisions outside validated server-side workflows.
- Consultation messages and account pages are private and are marked no-store/noindex.
- New Supabase projects can use asymmetric signing keys. When no legacy `SUPABASE_JWT_SECRET` is configured, the application validates access tokens through the project's Auth `/auth/v1/user` endpoint. The optional HS256 path remains available for local CI and legacy projects.
- The application never uses a Supabase service-role key for normal requests.

## Operational launch requirements

Production requires the dedicated database role connection string and password, Supabase URL and anon key, a random 32-byte content-encryption key, a random 32-byte CSRF key (base64url without padding), and an OTP pepper. Configure the production base URL and allowed origin to match the public host.

The current fresh project has its schema and storage buckets but no vendor, product, category, hygiene-domain, specialist-category, or delivery-zone seed data. This is an empty launch catalogue. Operators must populate approved taxonomy and genuine delivery zones/rates, and vendors must onboard real inventory, before shoppers can place a deliverable order. No delivery fee, stock, products, vendor, credentials, or payment confirmation should be invented to make a demo look populated.

MTN MoMo and Airtel Money payment adapters remain disabled until real provider credentials are provisioned and verified. Cash on delivery must remain clearly labelled as pending shop confirmation; an order is never marked paid without provider confirmation.

## Verification

The Rust workflow starts a clean local Supabase instance, applies migrations, tests restricted-role/RLS boundaries, checks SQLx offline metadata, formats, builds, runs Clippy and unit/integration tests, then executes Playwright and accessibility checks. The frontend workflow builds CSS/JS and enforces asset budgets.
