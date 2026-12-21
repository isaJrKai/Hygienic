# Hygienic security and production-readiness audit

**Review date:** 2026-12-21  
**Scope:** Next.js storefront, Rust API, Supabase project configuration/schema, Render API service, worker runtime, and CI workflows.

This is an evidence-based first-pass audit, not a certification or penetration test. Only read-only production checks were performed against Supabase and Render. No production database or payment settings were changed.

## Changes included in PR #25

- Add a one-year HSTS header to the Next.js storefront and Rust API responses.
- Add `X-Frame-Options: DENY` to the Rust API responses; the storefront already sets it.
- Bound API request bodies to 2 MiB at the Axum router layer.
- Keep public catalogue GETs in a 60-second Next.js data cache; member-specific API reads remain `no-store`.
- Add restrained translucent styling to the sign-in card and improve shared button pressed/disabled feedback, while respecting reduced-motion preferences.

## Controls verified in the current codebase

- Supabase magic-link sign-in uses a same-origin allowlist for the post-authentication `next` path.
- The Rust API verifies Supabase access tokens and limits CORS to configured origins; credentials are not enabled for cross-origin requests.
- Runtime database connections are constrained to dedicated `hygienic_app` and `hygienic_worker` roles; both were confirmed non-superuser and not RLS-bypass roles.
- The worker runtime is configured to fail closed when payment, payout, or outbound notification providers are not configured.
- Database, Rust API, Python worker, and Next.js CI workflows exist. The Rust workflow includes migration reset, restricted-role SQL tests, Clippy, Rust tests, and browser tests against the Rust-rendered app.

## Findings requiring follow-up

### High priority — application-schema RLS is incomplete

The Supabase security advisor flags nine `app` tables with RLS disabled:

- `audit_log`, `outbox`, `outbox_dead_letters`
- `hygiene_domains`, `categories`, `delivery_zones`
- `order_transitions`, `platform_settings`, `booking_transitions`

A production SQL privilege check confirmed that the `anon` and `authenticated` roles currently have no table-level SELECT, INSERT, UPDATE, or DELETE privileges on these tables. The repository also contains a migration revoking those grants. Therefore, the RLS advisor finding does **not** currently mean these tables are directly readable through the normal Supabase client roles.

RLS remains important defense in depth. Do not enable RLS without adding and testing table-specific policies or moving internal tables to a non-exposed schema. The worker and API use separate database roles, so any change must preserve their least-privilege access. This needs an explicit migration and restricted-role tests.

### High priority — rate limiting needs a real design

`crates/hygienic-api/src/http/middleware.rs` currently documents per-route rate limiting as future work. The new 2 MiB body cap is useful but does not replace request-rate controls.

Prioritise rate limits for sign-in/email-link requests, search, booking creation/rescheduling, consultation messaging, checkout, agent actions, and administrative writes. Use a trusted edge or shared store for counters; do not trust arbitrary client-supplied `X-Forwarded-For` values or rely on per-process memory for a multi-instance deployment.

### High priority — Render Free API availability

The current Rust API service is on Render's Free plan and has automatic deployment disabled. Render documents that a Free web service spins down after 15 minutes without inbound traffic and may take about one minute to wake. The storefront's API timeout is 2.5 seconds, so a cold API can still produce a temporary empty/error state on an initial request. The 60-second public-data cache in this PR reduces repeated failures after a successful response but cannot guarantee a cold-start miss will succeed.

A continuously available API requires an always-on hosting plan or a different always-on platform. No paid resources were created or upgraded during this review.

### High priority — worker deployment is unfinished

The Python worker code exists, but no deployed worker service was found in the Render workspace. Reminder/outbox processing and provider reconciliation therefore should not be represented as fully operational. The current adapters intentionally fail closed; do not enable them until real provider implementations, credentials, opt-in rules, and operational monitoring have been reviewed.

### Medium priority — Supabase Auth password protection

The security advisor reports leaked-password protection disabled. The current storefront uses passwordless magic links, which reduces the immediate relevance of this setting. Supabase documents leaked-password protection as a Pro-plan-and-above feature. Revisit it before introducing password-based sign-in or when the project plan supports it.

### Medium priority — overlapping policies and indexes

The Supabase performance advisor reports multiple permissive policies across 14 tables and 32 unindexed foreign-key relationships. PostgreSQL permissive policies combine with OR semantics, so consolidation must preserve intended user, vendor, specialist, and system access. Index recommendations should be checked against existing composite/partial indexes and real query plans. The advisor also reports unused indexes; do not drop those based on one snapshot.

### Medium priority — migration-history reconciliation

The production migration history records the service-provider and appointment migrations as versions `20261221080806` and `20261221080813`, while the repository currently contains files named `20261221120000_service_provider_foundation.sql` and `20261221130000_service_appointment_engine.sql`. Reconcile the migration history with the exact source SQL before the next production schema push. Do not blindly reapply or rename migrations.

### Medium priority — Content Security Policy

A strict CSP is not added in this PR. The Next.js app needs a nonce-aware policy and an inventory of the actual script, image, font, style, and connection origins (including Pexels and Supabase). A static restrictive policy can break hydration or sign-in. Implement it as a separately tested change after the allowlist is verified.

## Operational state observed

- Supabase project reported healthy.
- The latest Render API deployment was marked live; the service's latest configured deployment is on the `main` branch.
- The Render service is configured with automatic deploys off, so API changes merged to GitHub do not deploy until a deployment is explicitly triggered.
- No separate production worker was present in the services returned by Render.
- The production Vercel site was already serving a READY deployment before this PR. Live browser-based route verification from this session was unavailable, so the PR's CI and deployment checks must be used as the release gate.

## Release gate

1. Require the Next.js typecheck and production build to pass.
2. Require the Rust formatting, build, Clippy, unit/integration, restricted-role database, and browser tests to pass.
3. After merge, verify Vercel's production deployment reaches READY.
4. Trigger the Render API deployment manually only after the Rust CI passes; verify Render reports the deployment live and `/readyz` is healthy.
5. Keep worker provider flags disabled until provider adapters and credentials are approved.

## Explicitly not changed

- No production RLS state or table grants.
- No authentication callback, magic-link, or account flow.
- No payment, payout, or notification provider enablement.
- No production secret values or credentials.
- No paid hosting, database, or worker resources.
