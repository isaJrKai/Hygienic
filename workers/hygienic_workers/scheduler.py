from __future__ import annotations

import asyncio
from datetime import UTC, datetime

from .config import Settings
from .db import connect, set_system_context
from .lifecycle import pause_or_stop


async def enqueue_scheduled_work(settings: Settings) -> None:
    """Queue service reminders every cycle; gate payment and payout work by provider flags."""
    bucket = datetime.now(UTC).strftime("%Y%m%d%H%M")
    async with connect(settings.database_url) as conn:
        async with conn.transaction():
            await set_system_context(conn)
            await conn.execute("SELECT app.prune_api_rate_limit_windows(1000)")
            await conn.execute("SELECT app.enqueue_service_appointment_reminders()")
            if settings.payment_provider_enabled:
                await conn.execute(
                    """
                    INSERT INTO app.outbox (topic, aggregate_id, payload, dedupe_key)
                    SELECT 'payment.reconcile', p.id,
                           jsonb_build_object('payment_id', p.id),
                           'payment.reconcile:' || p.id::text || ':' || %s
                      FROM app.payments p
                     WHERE p.provider IN ('mtn_momo','airtel_money')
                   AND p.status IN ('initiated','pending')
                       AND (p.last_checked_at IS NULL OR
                            p.last_checked_at < now() - interval '1 minute')
                       AND NOT EXISTS (
                         SELECT 1 FROM app.payout_provider_observations o
                          WHERE o.payout_id = p.id
                            AND (NOT o.amount_matches OR o.observed_currency <> 'UGX')
                       )
                    ON CONFLICT (dedupe_key) WHERE dedupe_key IS NOT NULL DO NOTHING
                    """,
                    (bucket,),
                )
            if settings.payout_provider_enabled:
                await conn.execute(
                    """
                    INSERT INTO app.outbox (topic, aggregate_id, payload, dedupe_key)
                    SELECT 'payout.send', p.id,
                           jsonb_build_object('payout_id', p.id),
                           'payout.send:' || p.id::text
                      FROM app.payouts p
                     WHERE p.status = 'approved'
                       AND p.approved_by IS NOT NULL
                       AND (NOT p.requires_second_approval OR
                            (p.second_approved_by IS NOT NULL
                             AND p.second_approved_by <> p.approved_by))
                    ON CONFLICT (dedupe_key) WHERE dedupe_key IS NOT NULL DO NOTHING
                    """
                )


async def scheduler_forever(
    settings: Settings,
    stop_event: asyncio.Event | None = None,
) -> None:
    while stop_event is None or not stop_event.is_set():
        await enqueue_scheduled_work(settings)
        if await pause_or_stop(stop_event, 60):
            return
