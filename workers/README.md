# Hygienic Python workers (Part 4)

The worker process is a separate backend runtime. It consumes the PostgreSQL transactional outbox using the dedicated `hygienic_worker` role. It is not the frontend, does not run migrations, and does not use Supabase service-role credentials.

## Responsibilities

- Lease outbox records with `FOR UPDATE SKIP LOCKED`, making concurrent workers safe.
- Acknowledge only after the handler completes; retry transient failures with bounded exponential backoff and jitter.
- Move exhausted or unsupported events to `app.outbox_dead_letters`.
- Materialise idempotent generic in-app notifications for order status and consultation-message events.
- Dispatch queued SMS/WhatsApp notifications only with explicit per-channel recipient opt-in and an enabled provider adapter.
- Periodically enqueue reconciliation for initiated/pending payments and processing for already-approved payouts, only when the corresponding provider adapter is deliberately enabled.
- Record provider status observations as immutable evidence, including provider-reported amount/currency and an expected-amount match flag. A worker-only database function atomically settles verified payments and posts balanced ledger entries; payout settlement allocates the exact outstanding earnings before confirming a transfer.
- Enforce payout approval fields, including two distinct approvers above the database threshold.
- Keep provider integrations behind strict contracts; no provider is enabled by default.

## Run locally

```bash
cd workers
python -m venv .venv
. .venv/bin/activate
pip install -e '.[dev]'
export DATABASE_URL='postgresql://hygienic_worker:LOCAL_PASSWORD@127.0.0.1:54322/postgres'
hygienic-worker
```

The worker refuses a superuser/service-role DSN. Remote database access additionally requires `WORKER_ALLOW_REMOTE_DB=true` and `sslmode=verify-full`.

## Provider status

The repository does not contain approved MTN MoMo/Airtel Money collection and disbursement API contracts or credentials. Their adapters therefore fail closed. Provider reconciliation and payout scheduling are disabled by default and require explicit `PAYMENT_PROVIDER_ENABLED=true` or `PAYOUT_PROVIDER_ENABLED=true` after a real adapter is implemented and configured.

SMS/WhatsApp dispatch is disabled by default. The worker requires a per-channel opt-in record and an enabled provider adapter; the provider adapter remains fail-closed until the official contract and credentials are supplied. In-app notifications contain opaque entity IDs only; consultation text, health context and product names are excluded.

## Operational guarantees

- At-least-once delivery; payment and payout provider request UUIDs are generated once, persisted before the network call, and reused on retries.
- Lease-based recovery after worker crashes.
- No exception text or provider response bodies are persisted; only exception class codes are recorded.
- Database operations run in short transactions. External provider calls occur outside database transactions.
- All worker DB operations set transaction-local `app.role=system`; table privileges remain restricted to `hygienic_worker`.

Part 4 supplies the backend worker runtime. Production scheduling, secret provisioning, provider credentials and deployment belong to Part 6.
