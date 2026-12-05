# Hygienic Build Part 4 — Python Workers

Part 4 is the final backend source stage before Part 5 frontend. It adds a separate Python worker runtime for transactional outbox processing, generic in-app notifications, payment-provider reconciliation observations and payout dispatch behind explicit finance approval. It does not deploy the application.

## Runtime architecture

Rust remains the synchronous API and writes domain events to `app.outbox` in the originating transaction. Python workers claim events with `FOR UPDATE SKIP LOCKED`, lease them to a named worker and acknowledge only after successful handling. Failures use bounded exponential backoff with jitter. Exhausted and unsupported events move to `app.outbox_dead_letters` transactionally.

The worker connects only as `hygienic_worker`. Each database transaction sets transaction-local system context. No superuser or Supabase service-role credential is accepted. Remote DB connections require explicit opt-in and TLS certificate verification.

## Event handlers

- `payment.initiate`: loads the payment from PostgreSQL, uses a persisted UUIDv4 `provider_request_id` as the provider idempotency/reference ID, keeps Hygienic `our_ref` separate, and persists the canonical provider transaction reference. An initiation response of `succeeded` is deliberately treated as pending until reconciliation.
- `payment.reconcile`: polls a provider through its adapter and stores an immutable provider observation, including the provider-reported amount/currency and an expected-amount match flag. An observation is evidence, not settlement; order transition and ledger posting remain a separately guarded finance action.
- `payout.send`: only considers a payout in `approved` state, requires a first approver and enforces two distinct approvers when the DB marks second approval required. It blocks pending or changed payout destinations. The provider call is idempotent on a persisted UUIDv4 `provider_request_id`, separate from the business `our_ref`. A separate status poll records immutable evidence and settles the payout only when provider-reported amount/currency match and the payout exactly allocates outstanding delivered/completed earnings.
- `order.status_changed`: creates a generic, idempotent in-app notice for the shopper.
- `consult.message_created`: creates generic, idempotent in-app notices for both participants. It never reads encrypted message content.
- The notification dispatcher leases queued SMS/WhatsApp rows only when the recipient has opted in to that exact channel; unconsented or unreachable messages are suppressed. Provider transport is disabled by default.
- Vendor/specialist moderation and payout-destination events are acknowledged for human workflows; workers do not approve identities or payout destinations.

## Payment and payout invariants

- Provider adapters are interfaces, not fabricated MTN/Airtel endpoints. They fail closed until approved contracts and secrets are provisioned.
- A payment initiation is never a captured payment. Reconciliation observations do not automatically mark orders paid or create ledger entries.
- Payouts are never approved by a worker. A transfer request requires persisted approval state and the distinct-approver guard. A pending destination change blocks dispatch, and the stored payout destination must still match the currently approved destination.
- Reconciliation/payout scheduling is disabled until a real provider adapter is implemented and explicitly enabled.

## Database and tests

The Part 4 migrations add outbox deduplication, notification idempotency/lease fields and an immutable payment-provider-observation ledger. Existing RLS and least-privilege grants are retained. Python CI runs Ruff, mypy and pytest; database CI applies all migrations and executes SQL security tests.

Provider-specific MTN MoMo/Airtel Money callbacks, SMS/WhatsApp provider transports, production credentials, containers and scheduler deployment require official provider contracts and release configuration. Those are not fabricated as part of this source stage.
