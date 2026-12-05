# Part 2 implementation and verification notes

## Source completeness

The supplied Part 2 source text contains implementation sections through the API endpoint documentation, then ends at the heading `15.1 crates/hygienic-api/tests/money.rs`. The test source files, expected test assertions and remaining verification section were not present in the attachment. The Part 2 tests in this repository are therefore authored from the described requirements, not copied from missing source material.

## Applied database migration history

Part 1 is already applied to the dedicated Supabase project and its migration history is recorded. Its first migration must not be rewritten after application. Part 1's later hardening migration makes `app.is_system()` fail closed, and CI has verified all 20 ordered migrations plus fixture tests and a second clean reset. Replacing an applied historical migration would create drift and could undo those protections. Part 2 builds on the verified Part 1 history instead.

## Additive Part 2 database migration

Migration `20261205151206_checkout_privileged_writes.sql` adds three tightly scoped SECURITY DEFINER routines for stock reservation, order audit/outbox recording and payment initiation. The routines pin `search_path`, validate the current shopper/order relationship and are executable only by `hygienic_app`. The runtime role still has no direct INSERT privilege on `audit_log`, `payments` or `outbox`. Security Advisor returned zero findings after the migration.

The Part 2 SQL regression tests `008_checkout_write_boundary.sql` and `009_quote_snapshot_immutability.sql` check those grants, function privileges, pinned search paths, rejection of calls without authenticated user context, immutability of the quote snapshot, the permitted confirmation/consumption transitions, and rejection of quote total/line changes. Checkout stock reservation compares the stored variant price against the quoted unit price in the same conditional update that reserves stock.

## Security and trust boundaries

- Runtime database access uses `hygienic_app`, not `postgres` or a Supabase service-role key.
- Supabase JWTs are verified locally. Request identity and vendor/specialist scope are placed in transaction-local PostgreSQL settings before RLS-protected reads.
- Checkout is one database transaction per request. Stock is rechecked under row locks, prices are checked against the frozen quote, and orders, order items, stock reservations, audit records, payment initiation rows and outbox events are grouped atomically.
- The API records payment initiation only. No endpoint marks an MTN or Airtel payment successful. Provider initiation and webhook reconciliation remain later build work.
- No credentials, customer data, live payment keys or production seed fixtures belong in Git.

## Verification status

The Rust build and its integration tests must pass in GitHub Actions against a disposable local Supabase/PostgreSQL stack before this Part 2 branch is considered verified. The local environment used to author the files does not have the Rust toolchain installed, so no local `cargo check`, `cargo clippy` or `cargo test` result is claimed.
