# Hygienic Build Part 4 — Python Workers

## Scope

Part 4 is the final backend source stage before Part 5 frontend. It adds a separate Python worker runtime for transactional outbox processing, generic in-app notifications, payment-provider boundaries and payout safety. It does not deploy the application.

## Architecture

Rust remains the synchronous API and writes domain events to `app.outbox` inside the originating transaction. Python workers claim jobs with `FOR UPDATE SKIP LOCKED`, lease them, dispatch by exact topic, and acknowledge only after successful handling. Failures use bounded exponential backoff; exhausted jobs are copied to `app.outbox_dead_letters` and removed from the active queue in one transaction.

The worker connects only as `hygienic_worker`. Each database transaction sets the transaction-local system context. No superuser or Supabase service-role credential is accepted.

## Event handlers

- `payment.initiate`: loads the payment from PostgreSQL, calls the provider adapter with `our_ref` as idempotency key, and persists only a canonical provider response. An initiation response of `succeeded` is deliberately not treated as captured money; it remains pending until independent reconciliation.
- `order.status_changed`: creates a generic in-app notice for the shopper.
- `consult.message_created`: creates generic in-app notices for both participants. It never reads or copies encrypted message content.
- Vendor/specialist moderation and payout-destination events are acknowledged for human workflows; workers do not approve identities or payout destinations.

## Payment and payout invariants

- Provider adapters are protocols, not fabricated MTN/Airtel endpoints. They fail closed until official provider contracts and secrets are provisioned.
- Payment success must come from a verified provider status/callback path, never from initiation.
- Payouts are not automatically approved. Existing dual-approval and pending-destination guards remain authoritative.
- No money is moved by this stage without a configured disbursement adapter and authorised approval state.

## Tests and acceptance

The Python CI workflow installs the package, runs Ruff, mypy and pytest. Database CI applies the Part 4 migration and existing isolation tests. Additional database-backed tests cover outbox concurrent claiming, lease expiry, retry/dead-letter atomicity, notification privacy and worker-role privilege boundaries.

## Deliberate integration gates

Provider-specific MTN MoMo/Airtel Money callbacks, SMS/WhatsApp transports, payout disbursement, scheduler/containers and production secrets require the approved provider API contracts and are completed/configured in release work (Part 6). No test provider is presented as production.
