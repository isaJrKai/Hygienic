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


## Free production worker schedule

Hygienic does not need a paid, always-on Render worker for its current queue
volume. The Python worker supports two execution modes:

- `hygienic-worker`: continuous polling for a dedicated always-on host.
- `hygienic-worker --batch --max-jobs 25`: enqueue scheduled maintenance,
  process up to 25 outbox records, and exit.

The repository is public, so GitHub-hosted standard Actions runners are free.
`.github/workflows/hygienic-worker-batch.yml` runs the bounded mode every five
minutes and also supports a manual `workflow_dispatch`. Each invocation uses a
single concurrency group and a four-minute timeout. GitHub may delay scheduled
runs during periods of high load, so this is suitable for low-volume,
eventual-consistency work, not time-critical external payment settlement.

### One-time GitHub secret

In GitHub, open **Settings → Secrets and variables → Actions → New repository
secret** and add:

- Name: `HYGIENIC_WORKER_DATABASE_URL`
- Value: the Supabase **session pooler** PostgreSQL connection string for the
  restricted `hygienic_worker` role.

The username must be `hygienic_worker.<20-character-project-ref>`, the host
must end in `.pooler.supabase.com`, and the URL must include
`sslmode=verify-full`. Do not use `service_role`, `postgres`, or the
`hygienic_app` credential. Keep the password only in the GitHub Actions
secret; never commit it or paste it into source control.

The scheduled workflow skips with a visible Actions notice while this secret
is absent. After adding the secret and merging the workflow to the default
branch, use **Actions → Hygienic worker batch → Run workflow** once to verify
the connection; the five-minute schedule then takes over.

### Provider safety

Payment collection, payouts, SMS, and WhatsApp remain disabled. The scheduled
worker only processes the existing database outbox handlers and performs
scheduled maintenance/reminder enqueueing. Provider integrations remain
fail-closed until official contracts and credentials exist.

### Render

The Render Blueprint keeps `hygienic-marketplace` on the `free` compute plan
and configures `/readyz`. It does not define a Render background worker.
Render Free web services can spin down after 15 minutes of inactivity; the API
will wake on the next request. The GitHub Actions worker operates independently
of Render's sleep cycle.
