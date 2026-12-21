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


## Part 6 production deployment

The production deployment uses a separate Render **background worker** service.
The API remains a web service and exposes `/readyz` for the Render HTTP health
check. The worker polls the transactional outbox and the appointment scheduler
from its own process; it does not listen on an HTTP port.

The root `render.yaml` defines both services in Frankfurt. The API is configured
for the `0.5c-512mb` compute plan and `/readyz`; the worker uses the same
compute plan, a 300-second graceful shutdown window, and the `workers/` root.
Blueprint auto-deploy is off so a reviewed release can be deployed deliberately.

### Worker database connection

Set the worker's `DATABASE_URL` in Render as a secret. Use the Supabase
**session pooler** connection string, not the Supabase service-role key and not
the `hygienic_app` runtime role. The username must be
`hygienic_worker.<SUPABASE_PROJECT_REF>`, the hostname must be the project's
`.pooler.supabase.com` host, and the connection must include
`sslmode=verify-full`. The service's `WORKER_ALLOW_REMOTE_DB=true` setting
allows that explicitly constrained remote connection.

The worker must connect as the restricted `hygienic_worker` database role.
Never put the password in this file, source control, or a chat message. Supply
the secret directly in Render's Environment page or the Blueprint's manual
environment-variable prompt.

### Provider safety

Production flags are set to false for payment collection, payouts, and
SMS/WhatsApp dispatch. The current code rejects attempts to turn these flags
on until the corresponding official provider adapter is implemented and
configured. Do not enable them merely to clear queue items.

### Deployment sequence

1. Apply and verify the Part 6 Supabase migration.
2. Review the Render Blueprint plan. It upgrades the API from Free to
   `0.5c-512mb`, sets its `/readyz` health check, and creates a separate
   `hygienic-worker` service on `0.5c-512mb`.
3. Supply the restricted worker DSN as a Render secret, then approve the
   Blueprint plan.
4. Deploy the API and worker from the reviewed `main` commit. Verify the API
   becomes healthy at `/readyz` and check worker startup/runtime logs.

Each `0.5c-512mb` service is currently listed at US$7/month. The API and worker
therefore total approximately US$14/month in compute before any usage-based
charges or taxes. Do not approve the Blueprint until that recurring spend is
accepted.
