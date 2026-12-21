# Hygienic Architecture

## Trust boundaries

1. Cloudflare receives public traffic and provides DNS, TLS, CDN, WAF and coarse rate limits.
2. The Rust API validates Supabase Auth JWTs and opens one database transaction per request.
3. The API sets user, vendor, specialist, role, agent and request identifiers with transaction-local `set_config`.
4. PostgreSQL RLS independently enforces ownership.
5. Python workers process the transactional outbox with a distinct database role.
6. Supabase Storage has public product media and private verification/consultation buckets.
7. Payment providers, SMS and WhatsApp are external untrusted systems.
8. Agent clients are untrusted delegated actors with scoped, expiring and revocable credentials.

## Database connections

- `postgres`: migrations only.
- `hygienic_app`: Rust API and database isolation tests.
- `hygienic_worker`: outbox and reconciliation workers.
- `authenticated` and `anon`: Supabase PostgREST access where explicitly granted.
- No runtime role has `SUPERUSER` or `BYPASSRLS`.

## Request context

Every authenticated API request starts a transaction and calls:

SELECT
  set_config('app.user_id', $1, true),
  set_config('app.vendor_id', $2, true),
  set_config('app.specialist_id', $3, true),
  set_config('app.role', $4, true),
  set_config('app.agent_id', $5, true),
  set_config('app.request_id', $6, true);

Empty context values are empty strings. The final parameter `true` means transaction-local. The API never runs tenant queries outside that transaction.

## Service providers and service offerings

Service providers are a distinct domain from commerce vendors. A vendor manages products and stock; an individual practitioner or organisation manages service identity, locations, membership and appointments/classes/activities. The two domains are not collapsed into one generic merchant table.

Existing specialist profiles are the first provider type. Their provider ID is stable and matches the specialist ID, while the existing consultation service remains the authoritative booking/payment model. A database mirror places those services in the shared offering catalogue so later service types can use the same discovery model without duplicating specialist bookings today.

Provider approval is an administrative decision. Owners and managers can edit their provider profile and draft offerings, but cannot self-approve or publish before approval. Membership checks are performed in the database, independent of UI controls. Public reads expose only approved, non-deleted provider profiles, active locations and published offerings.

The foundation supports appointment, class and activity offering kinds. It does not yet implement scheduled group occurrences, seat reservations, waitlists, team invitation delivery, provider workbench screens, or a new booking flow for non-specialist offerings. These should be added as separate tested increments.

## Agentic commerce

Agent clients authenticate with random 256-bit bearer tokens. Only SHA-256 token hashes are stored. The API resolves an agent under a system-scoped transaction, checks status, expiry and requested scope, then opens the delegated transaction with both `app.user_id` and `app.agent_id`.

An agent can discover opted-in active catalogue items, maintain its own cart, request a quote and propose an order. Money moves only after:

- the human confirms the quote; or
- the agent has explicit autonomous authority, and both per-order and daily limits permit it.

Mobile-money approval on the user's phone remains an external confirmation. Agent actions are immutable and auditable.

## 8.2 docs/DATABASE.md