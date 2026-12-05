# Hygienic Database

## Production baseline

- Supabase PostgreSQL 17.
- Application schema: `app`.
- Supabase Auth owns identity; `app.profiles` mirrors Auth users.
- Currency is integer UGX throughout.
- Runtime roles are `hygienic_app` and `hygienic_worker`; neither has superuser or BYPASSRLS.
- Storage buckets: `product-media` (public read), `vendor-docs` (private), `consult-attachments` (private).

## Migrations

Migrations 0001–0014 implement the Part 1 schema. Migration 0015 pins application function search paths, relocates citext/pg_trgm/btree_gist into the non-exposed `extensions` schema, and revokes CREATE on `app`. Migration 0016 makes the system-context check fail closed and allows the authenticated self-anonymisation path to pass the independent profile trigger. Migration 0017 corrects order-item ownership and consultation-review specialist matching. Migration 0018 gives riders narrowly scoped order access through a SECURITY DEFINER predicate, avoiding recursive RLS between orders and deliveries.

Intentional corrections to the source specification:

1. Context helpers that query profiles, vendor membership and specialists are defined after their referenced tables exist. The audit writer is also deferred until its context dependencies exist.
2. Age is evaluated at query time by `app.is_adult(date_of_birth)`; it is not stored as a generated column because age changes with the calendar and generated expressions must be immutable.
3. `app.agent_catalogue` is a `security_invoker` view so underlying table grants and RLS remain effective.

## Seed data

`supabase/seed.sql` contains deterministic Kampala hygiene domains, categories and delivery zones. It is for local development and staging only. It has not been executed against the production project.

## Consultation data

Consultation message content is ciphertext. Encryption/decryption belongs in the application service; plaintext must never be persisted in database rows or logs. Admin access to ciphertext must go through the audited read function.

## Public repository safety

Never commit real credentials, database passwords, service-role keys, encryption keys, OTP peppers, provider tokens, customer data, consultation content or production exports. Runtime credentials are provisioned out-of-band.

Verification gates: ordinary vendor/specialist owners cannot approve themselves, change platform commission or payout destination fields, publish products before vendor approval, or expose consultation services/bookings before specialist approval.
