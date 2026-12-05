# Hygienic API — Part 3

Part 3 extends the Part 2 API with vendor operations, specialist services, client consultations, delegated agent commerce and restricted administration. The runtime database role remains `hygienic_app`; PostgreSQL RLS and transition guards remain authoritative.

## Authentication

- Supabase user routes: `Authorization: Bearer <Supabase access token>`.
- Delegated agent routes: `Authorization: Bearer hyg_agent_<secret>`. The secret is shown once at creation; only a token hash is stored. Tokens expire and can be revoked.
- Vendor routes require an active vendor membership. `X-Hygienic-Vendor-Id` optionally selects one of the caller's verified memberships; it never grants membership.
- Specialist routes require the authenticated specialist profile.
- Administration routes require an active administrator role. Sensitive consultation access additionally requires a reason and creates an immutable access log.

State-changing endpoints accept `Idempotency-Key` where implemented. Keys must be 8–128 characters.

## Route groups

| Group | Prefix | Authentication |
|---|---|---|
| Vendor registration | `/v1/vendors/register` | Supabase user |
| Vendor portal | `/v1/vendor/*` | Supabase user + verified vendor membership |
| Specialist discovery | `/v1/specialists*` | Public |
| Specialist portal | `/v1/specialist/*` | Supabase user + specialist ownership |
| Client bookings | `/v1/bookings/*` | Supabase user |
| Agent management | `/v1/agents/*` | Supabase user |
| Delegated agent API | `/agent/v1/*` | Hygienic agent bearer token |
| Administration | `/v1/admin/*` | Supabase user + administrator role |

## Vendor portal

- `POST /v1/vendors/register` — submit vendor registration.
- `GET/PATCH /v1/vendor` — read or update the selected vendor profile.
- `POST /v1/vendor/products` — create a product.
- `PUT /v1/vendor/products/{product_id}` — update a product.
- `PATCH /v1/vendor/products/{product_id}/status` — request product status change.
- `POST /v1/vendor/products/{product_id}/variants` and `PUT /v1/vendor/products/{product_id}/variants/{variant_id}` — manage variants.
- `POST /v1/vendor/variants/{variant_id}/stock` — record inventory adjustment.
- `POST /v1/vendor/products/{product_id}/images` — register an uploaded image object.
- `GET /v1/vendor/orders` — list vendor orders.
- `PATCH /v1/vendor/orders/{order_id}/status` — request an allowed fulfilment transition.
- `POST /v1/vendor/payout-destination` — request a payout destination change; pending changes block payout processing.

Vendor verification, product restrictions, commission settings and ownership are enforced by database policy and server-side checks. A vendor cannot approve itself, set its own commission, or publish a restricted product by bypassing the API.

## Specialist and consultation journeys

- `POST /v1/specialists/apply` — submit a specialist application.
- `GET /v1/specialists` — public specialist discovery.
- `GET /v1/specialists/{specialist_id}/slots` — view available slots.
- `GET/PATCH /v1/specialist` — read or update the caller's specialist profile.
- `POST /v1/specialist/services`, `PUT /v1/specialist/services/{service_id}` — manage services.
- `PUT /v1/specialist/availability`, `POST /v1/specialist/availability/exceptions` — manage availability.
- `GET/POST /v1/bookings` — list or create bookings.
- `PATCH /v1/bookings/{booking_id}/status` — change booking status through permitted transitions.
- `GET/POST /v1/bookings/{booking_id}/messages` — read or send consultation messages.
- `POST /v1/bookings/{booking_id}/review` — submit a review after an eligible consultation.
- `POST /v1/specialist/bookings/{booking_id}/complete` — record a consultation outcome.

Consultation reasons, messages and outcomes are encrypted by the API with AES-256-GCM before database insertion. Ciphertext and key version are stored; plaintext is never logged. Key version 1 is mandatory. Keep old key versions available until their ciphertext has been re-encrypted.

## Agentic commerce

- `GET/POST /v1/agents` — list or create an owner's delegated agents.
- `DELETE /v1/agents/{agent_id}` — revoke an agent.
- `GET/POST /agent/v1/cart` — read or update the delegated cart.
- `POST /agent/v1/quotes` — create a bounded quote.
- `POST /agent/v1/checkout` — place an order within the agent's scopes, payment allow-list, per-order limit and daily spend limit.

Human confirmation is required by default. Autonomous checkout is allowed only when the owner explicitly configures the agent without that requirement and the database-enforced limits permit the spend. Agent actions are attributable to the owner and agent. A token cannot exceed its owner's permissions and can be revoked.

## Administration

- `POST /v1/admin/vendors/{vendor_id}/moderate` — moderate vendor verification.
- `POST /v1/admin/specialists/{specialist_id}/moderate` — moderate specialist verification.
- `POST /v1/admin/products/{product_id}/moderate` — review restricted-product status.
- `POST /v1/admin/bookings/{booking_id}/messages` — audited access to sensitive consultation content; requires a reason.
- `POST /v1/admin/payout-destination-changes/{change_id}` — approve or reject a payout destination change.

Ordinary administrator queries cannot read consultation plaintext or ciphertext directly. The audited access path records the administrator, reason and booking before the API decrypts content.

## Money and payment boundaries

All amounts are integer UGX. `pending_payment` is not paid. API handlers create payment-initiation records only; they never mark MTN MoMo or Airtel Money successful. Provider callbacks, reconciliation, notifications and payout execution are Part 4 worker responsibilities.

## Security and operational notes

- Never expose database URLs, agent tokens, encryption keys, verification document keys or payout destination values in public responses.
- Never put real credentials or generated development keys in source control.
- Keep the Supabase service-role key out of the Rust API.
- Run all integration checks as `hygienic_app`, not the migration superuser.
