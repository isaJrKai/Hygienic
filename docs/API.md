# Hygienic Rust API

The Rust API is the authenticated application boundary over the Part 1 Supabase/PostgreSQL schema. It connects with the restricted `hygienic_app` role. It must never use the Postgres migration account or a Supabase service-role key.

## Runtime configuration

Copy `.env.example` to a local-only `.env` and populate secrets outside version control. Required values are `DATABASE_URL`, `SUPABASE_URL` and `SUPABASE_JWT_SECRET`. The database URL must authenticate as `hygienic_app`. The API refuses the migration `postgres` role, other runtime roles, and service-role credentials. Remote database hosts are blocked unless `HYGIENIC_ALLOW_REMOTE_DB=true` is explicitly set in a controlled deployment; local hosts are allowed by default.

## Authentication and request context

Shopper endpoints accept a Supabase Auth access token:

```http
Authorization: Bearer <access-token>
```

The API validates the HS256 signature, expiry, configured audience and configured issuer. Authenticated data operations open a database transaction, set transaction-local context (`app.user_id`, `app.role`, `app.vendor_id`, `app.specialist_id`, `app.agent_id`, `app.request_id`), then execute queries. RLS remains authoritative; request context is not persisted on pooled connections.

The public catalogue endpoints do not require a token. Private endpoints require a valid authenticated shopper token.

## Common response envelopes

Success responses use `{ "data": ... }`. Errors use `{ "error": { "code": ..., "message": ... } }`. Internal database and application errors are logged server-side and return a generic message.

## Endpoints

### Health

- `GET /healthz` — process liveness.
- `GET /readyz` — database readiness.

### Public catalogue

- `GET /v1/catalogue/domains` — hygiene domains.
- `GET /v1/catalogue/categories?domain_slug=skin-body` — active categories, optionally filtered by domain.
- `GET /v1/catalogue/search?q=soap&category=soap-body-wash&limit=24&offset=0` — active product/variant listings, bounded pagination (1–50).
- `GET /v1/products/{product_id}` — approved-vendor product detail, active variants and product images.

### Service providers and offerings

All management routes below require a signed-in Supabase user. Provider ownership and membership are enforced by PostgreSQL RLS; provider approval status is administrator-controlled.

- `POST /v1/service-providers` — create an individual or organisation provider in `pending_review` status and establish its owner membership.
  Example body:
  ```json
  {
    "slug": "kampala-wellness-studio",
    "provider_kind": "organisation",
    "display_name": "Kampala Wellness Studio",
    "summary": "Appointments and group wellbeing sessions",
    "description": "A public provider description.",
    "public_phone_e164": "+256700000001",
    "public_email": "hello@example.ug"
  }
  ```
- `GET /v1/me/service-providers` — list providers where the caller has an active membership.
- `GET /v1/service-providers/by-slug/{slug}` — public profile for an approved provider, including active locations and published offerings.
- `PATCH /v1/service-providers/{provider_id}` — update provider display name, summary, description and public contact details.
- `POST /v1/service-providers/{provider_id}/locations` — add a location. The first location is primary automatically; setting a later location as primary replaces the existing primary in the same transaction.
- `POST /v1/service-providers/{provider_id}/offerings` — create a draft appointment, class or activity offering.
- `PATCH /v1/service-offerings/{offering_id}` — update a provider-owned non-legacy offering and its publication state. Publishing is rejected unless the provider is approved.

Offering prices are integer UGX. Free offerings must have a zero price; paid offerings must be at least UGX 1,000. Delivery modes include in-person, phone, chat, voice and optional video. The presence of a capacity field does not yet imply group booking or seat inventory.

Current specialist consultations are mirrored into the shared catalogue but remain backed by the existing specialist booking, payment and messaging endpoints. Do not write directly to mirrored legacy offerings.

### Shopper cart

- `GET /v1/cart` — get or create the authenticated shopper's cart.
- `POST /v1/cart` — add/update an item. Body:
  ```json
  { "variant_id": "uuid", "qty": 2 }
  ```
- `DELETE /v1/cart/items/{variant_id}` — remove an item.
- `DELETE /v1/cart` — clear the cart.

### Quote and checkout

- `POST /v1/quotes` — freeze prices, delivery fees and a short expiry window. Body:
  ```json
  { "address_id": "uuid", "payment_method": "mtn_momo" }
  ```
- `POST /v1/quotes/{quote_id}/confirm` — explicit human confirmation before order placement.
- `POST /v1/checkout` — create one order per vendor and payment-initiation records. Body:
  ```json
  {
    "quote_id": "uuid",
    "customer_note": "Leave at reception",
    "discreet_packaging": true,
    "payer_phone_e164": "+256700000001"
  }
  ```

Every state-changing request should include an `Idempotency-Key` header (8–128 characters). Checkout rechecks frozen prices and atomically reserves stock only when the current variant price still equals the quoted unit price. The reservation function takes the row lock through its conditional update. Orders, audit and outbox records are written in the same database transaction. Quote snapshots are immutable after creation; shoppers can only confirm an open quote and checkout can only consume a confirmed quote with that shopper's own orders. Since the runtime role has no direct write grants on inventory ledger, payments, audit or outbox tables, narrowly scoped SECURITY DEFINER routines validate ownership and checkout parameters before performing those writes. Mobile-money initiation remains pending until a later provider callback/reconciliation component confirms it. The API never declares mobile-money successful.

### Orders

- `GET /v1/orders?limit=24&offset=0` — list orders visible to the authenticated shopper through RLS.
- `GET /v1/orders/{order_id}` — retrieve one visible order, its items and payment records.

## Operational boundaries

- Do not expose `DATABASE_URL` to a browser.
- Do not use Supabase service-role credentials in this API.
- Never bypass RLS for shopper/vendor reads.
- Provider network calls, webhook validation and payment reconciliation are intentionally out of scope for Part 2.
- Never use production credentials in local tests; use a local Supabase stack and synthetic fixture data only.
