# Hygienic

A hygiene, personal-care and health marketplace for Kampala, Uganda, with verified specialist consultations and an agent-ready commerce API.

This repository is public. Never commit secrets, private customer data, real provider credentials, service-role keys, database passwords, or production exports. Use `.env.example` placeholders only.

Part 1 establishes the Supabase PostgreSQL foundation, row-level security, storage policies, deterministic public taxonomy seeds, and database verification. Active implementation branch: `build/hygienic-marketplace`.


Production schema: PostgreSQL 17. CI pins Supabase CLI v3.5.0.

Database CI resets a disposable local PostgreSQL 17 stack, applies all migrations and seeds, then runs isolation tests using the restricted `hygienic_app` role. Local fixtures are never applied to production.
