# Hygienic Build Part 4 — Python Workers

Part 4 is the final backend source stage before Part 5 frontend. It adds a separate Python worker runtime for transactional outbox processing, generic in-app notifications, payment-provider reconciliation observations and payout dispatch behind explicit finance approval. It does not deploy the application.

## Runtime architecture

Rust remains the synchronous API and writes domain events to `app.outbox` in the originating transaction. Python workers claim events with `FOR UPDATE SKIP LOCKED`, lease them to a named worker, dispatch by exact topic and acknowledge only after successful handling. Failures use bounded exponential backoff with jitter. Exhausted and unsupported events move to `app.outbox_dead_letters` transactionally.

The worker connects only as `hygienic_worker`. Each database transaction sets transaction-local system context. No superuser or Supabase service-role credential is accepted. Remote DB connections require explicit opt-in and TLS certificate verification.

## Event handlers

- `payment.initiate`: loads the payment from PostgreSQL, calls the configured provider adapter with `our_ref` as idempotency key and persists the canonical provider reference. An initiation response of `succeeded` is deliberately treated as pending until reconciliation.
- `payment.reconcile`: polls a provider through its adapter and stores an immutable provider observation. An observation is evidence, not settlement; order transition and double-entry/ledger posting must be performed by the separately guarded finance path.
- `payout.send`: only considers a payout in `approved` state, requires a first approver and enforces two distinct approvers when the DB marks second approval required. The provider call is idempotent on `our_ref`.
- `order.status_changed`: creates a generic, idempotent in-app notice for the shopper.
- `consult.message_created`: creates generic, idempotent in-app notices for both participants. It never reads encrypted message content.
- Vendor/specialist moderation and payout-destination events are acknowledged for human workflows; workers do not approve identities or payout destinations.

## Payment and payout invariants

- Provider adapters are interfaces, not fabricated MTN/Airtel endpoints. They fail closed until approved contracts and secrets are provisioned.
- A payment initiation is never a captured payment. Reconciliation observations do not automatically mark orders paid or create ledger entries.
- Payouts are never approved by a worker. A transfer request requires the persisted approval state and the distinct-approver guard.
- No money moves until a configured provider adapter is deliberately enabled.

## Database and tests

The Part 4 migrations add outbox deduplication, notification idempotency/lease fields and an immutable payment-provider-observation ledger. Existing RLS and least-privilege grants are retained. Python CI runs Ruff, mypy and pytest; database CI applies all migrations and executes SQL security tests.

Provider-specific MTN MoMo/Airtel Money callbacks, SMS/WhatsApp transports, production credentials, containers and scheduler deployment require official provider contracts and release configuration. Those are not fabricated as part of this source stage.
