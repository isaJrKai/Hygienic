# Hygienic Database

## Production baseline

- Supabase PostgreSQL 17.
- Application schema: `app`.
- Supabase Auth owns identity; `app.profiles` mirrors Auth users.
- Currency is integer UGX throughout.
- Runtime roles are `hygienic_app` and `hygienic_worker`; neither has superuser or BYPASSRLS.
- Storage buckets: `product-media` (public read), `vendor-docs` (private), `consult-attachments` (private).

## Migrations

Migrations 0001–0014 implement the Part 1 schema. Migration 0015 pins application function search paths, relocates citext/pg_trgm/btree_gist into the non-exposed `extensions` schema, and revokes CREATE on `app`. Migration 0016 makes the system-context check fail closed and allows the authenticated self-anonymisation path to pass the independent profile trigger. Migration 0017 corrects order-item ownership and consultation-review specialist matching. Migration 0018 gives riders narrowly scoped order access through a SECURITY DEFINER predicate, avoiding recursive RLS between orders and deliveries. Migration `20261221120000_service_provider_foundation.sql` adds shared provider, membership, location and offering tables, backfills existing specialists and mirrors their consultation services without changing booking ownership or payment semantics.

Intentional corrections to the source specification:

1. Context helpers that query profiles, vendor membership and specialists are defined after their referenced tables exist. The audit writer is also deferred until its context dependencies exist.
2. Age is evaluated at query time by `app.is_adult(date_of_birth)`; it is not stored as a generated column because age changes with the calendar and generated expressions must be immutable.
3. `app.agent_catalogue` is a `security_invoker` view so underlying table grants and RLS remain effective.

## Seed data

`supabase/seed.sql` contains deterministic Kampala hygiene domains, categories and delivery zones. It is for local development and staging only. It has not been executed against the production project.

## Service provider foundation

The service provider domain is separate from the commerce vendor domain. Vendors own product catalogues, inventory and orders; service providers own public service identities, locations, teams and service offerings.

- `app.service_providers` represents an individual practitioner or an organisation.
- `app.service_provider_members` assigns owner, administrator, manager or staff membership with an explicit active/suspended/removed status.
- `app.service_provider_locations` holds public service locations and their Africa/Kampala timezone default.
- `app.service_offerings` describes appointments, classes and activities, including delivery mode, duration, UGX price, booking requirement, optional capacity and publication status.
- Existing specialists are linked to a stable individual provider identity using the same UUID. Existing consultation services are mirrored through `source_consult_service_id`; the consultation tables remain authoritative for current appointment and payment workflows.
- Database triggers synchronise legacy specialist profile/status and consultation-service changes into the shared provider catalogue. The database prevents owners from approving themselves or publishing offerings before provider approval.
- RLS is enabled and forced on all four new tables. Public reads are limited to approved providers, active locations and published offerings. Provider membership is required for private management operations.

The offering-level `capacity` field is descriptive foundation only. It does not yet create scheduled group occurrences, seat inventory, waitlists or group reservations. Those require a later occurrence and reservation model.

## Consultation data

Consultation message content is ciphertext. Encryption/decryption belongs in the application service; plaintext must never be persisted in database rows or logs. Admin access to ciphertext must go through the audited read function.

## Public repository safety

Never commit real credentials, database passwords, service-role keys, encryption keys, OTP peppers, provider tokens, customer data, consultation content or production exports. Runtime credentials are provisioned out-of-band.

Verification gates: ordinary vendor/specialist owners cannot approve themselves, change platform commission or payout destination fields, publish products before vendor approval, or expose consultation services/bookings before specialist approval.
