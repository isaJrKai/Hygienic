from __future__ import annotations

import asyncio
import json
import logging
import random
from dataclasses import dataclass
from typing import Any

from .config import Settings
from .db import connect, set_system_context
from .errors import PermanentJobError, RetryableJobError
from .lifecycle import pause_or_stop
from .providers import NotificationProvider, ProviderNotConfigured

log = logging.getLogger("hygienic.workers.notifications")

ALLOWED_TEMPLATES = {
    "order_status_update": "order_id",
    "consultation_new_message": "booking_id",
    "service_appointment_reminder_24h": "reservation_id",
    "service_appointment_reminder_1h": "reservation_id",
}


def validate_notification(template: str, payload: dict[str, Any]) -> None:
    """Allow only generic transactional templates with one opaque entity identifier."""
    expected_key = ALLOWED_TEMPLATES.get(template)
    if expected_key is None or set(payload) != {expected_key}:
        raise PermanentJobError("notification template or payload is not allowlisted")
    value = payload[expected_key]
    if not isinstance(value, str) or not value or len(value) > 64:
        raise PermanentJobError("notification entity reference is invalid")


@dataclass(frozen=True, slots=True)
class NotificationJob:
    id: str
    channel: str
    template: str
    payload: dict[str, Any]
    destination: str
    attempts: int


class NotificationWorker:
    def __init__(self, settings: Settings, provider: NotificationProvider) -> None:
        self.settings = settings
        self.provider = provider

    async def suppress_without_consent(self) -> None:
        async with connect(self.settings.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                await conn.execute(
                    """
                    UPDATE app.notifications n
                       SET status = 'failed', last_error_code = 'appointment_no_longer_current',
                           locked_until = NULL, claimed_by = NULL
                     WHERE n.status = 'queued'
                       AND n.template IN (
                         'service_appointment_reminder_24h',
                         'service_appointment_reminder_1h'
                       )
                       AND NOT EXISTS (
                         SELECT 1
                           FROM app.service_appointment_reservations r
                          WHERE r.id::text = n.payload->>'reservation_id'
                            AND r.status = 'confirmed'
                            AND r.scheduled_start = n.reminder_for_start
                       )
                    """
                )
                await conn.execute(
                    """
                    UPDATE app.notifications n
                       SET status = 'failed', last_error_code = 'recipient_opt_in_missing',
                           locked_until = NULL, claimed_by = NULL
                     WHERE n.status = 'queued'
                       AND n.channel IN ('sms','whatsapp')
                       AND NOT EXISTS (
                         SELECT 1 FROM app.notification_preferences p
                          WHERE p.user_id = n.user_id
                            AND ((n.channel = 'sms' AND p.sms_enabled)
                              OR (n.channel = 'whatsapp' AND p.whatsapp_enabled))
                       )
                    """
                )
                await conn.execute(
                    """
                    UPDATE app.notifications n
                       SET status = 'failed', last_error_code = 'recipient_unreachable',
                           locked_until = NULL, claimed_by = NULL
                      FROM app.profiles p
                     WHERE p.id = n.user_id AND n.status = 'queued'
                       AND n.channel IN ('sms','whatsapp')
                       AND (p.phone_e164 IS NULL OR p.status <> 'active')
                    """
                )

    async def claim(self) -> NotificationJob | None:
        async with connect(self.settings.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                cur = await conn.execute(
                    """
                    WITH candidate AS (
                      SELECT n.id, p.phone_e164
                        FROM app.notifications n
                        JOIN app.notification_preferences pref ON pref.user_id = n.user_id
                        JOIN app.profiles p ON p.id = n.user_id
                       WHERE n.status = 'queued'
                         AND n.channel IN ('sms','whatsapp')
                         AND n.next_attempt_at <= now()
                         AND (n.locked_until IS NULL OR n.locked_until < now())
                         AND (
                           n.template NOT IN (
                             'service_appointment_reminder_24h',
                             'service_appointment_reminder_1h'
                           )
                           OR EXISTS (
                             SELECT 1
                               FROM app.service_appointment_reservations r
                              WHERE r.id::text = n.payload->>'reservation_id'
                                AND r.status = 'confirmed'
                                AND r.scheduled_start = n.reminder_for_start
                           )
                         )
                         AND p.phone_e164 IS NOT NULL AND p.status = 'active'
                         AND ((n.channel = 'sms' AND pref.sms_enabled)
                           OR (n.channel = 'whatsapp' AND pref.whatsapp_enabled))
                       ORDER BY n.created_at, n.id
                       FOR UPDATE OF n SKIP LOCKED
                       LIMIT 1
                    )
                    UPDATE app.notifications n
                       SET locked_until = now() + (%s * interval '1 second'),
                           claimed_by = %s, attempts = attempts + 1
                      FROM candidate c
                     WHERE n.id = c.id
                    RETURNING n.id, n.channel, n.template, n.payload, c.phone_e164, n.attempts
                    """,
                    (self.settings.lease_seconds, self.settings.worker_name),
                )
                row = await cur.fetchone()
                if row is None:
                    return None
                payload = row["payload"]
                if isinstance(payload, str):
                    payload = json.loads(payload)
                return NotificationJob(
                    id=str(row["id"]), channel=row["channel"], template=row["template"],
                    payload=payload, destination=row["phone_e164"], attempts=row["attempts"],
                )

    async def acknowledge(self, job: NotificationJob, provider_ref: str) -> None:
        async with connect(self.settings.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                await conn.execute(
                    """
                    UPDATE app.notifications
                       SET status = 'sent', provider_ref = %s, sent_at = now(),
                           locked_until = NULL, claimed_by = NULL, last_error_code = NULL
                     WHERE id = %s AND status = 'queued' AND claimed_by = %s
                    """,
                    (provider_ref, job.id, self.settings.worker_name),
                )

    async def fail(self, job: NotificationJob, error: Exception, permanent: bool = False) -> None:
        code = type(error).__name__[:80]
        async with connect(self.settings.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                if permanent or job.attempts >= self.settings.max_attempts:
                    await conn.execute(
                        """
                        UPDATE app.notifications
                           SET status = 'failed', locked_until = NULL, claimed_by = NULL,
                               last_error_code = %s
                         WHERE id = %s AND claimed_by = %s
                        """,
                        (code, job.id, self.settings.worker_name),
                    )
                else:
                    delay = min(3600, 2 ** min(job.attempts, 10)) + random.random()
                    await conn.execute(
                        """
                        UPDATE app.notifications
                           SET locked_until = NULL, claimed_by = NULL,
                               next_attempt_at = now() + (%s * interval '1 second'),
                               last_error_code = %s
                         WHERE id = %s AND claimed_by = %s
                        """,
                        (delay, code, job.id, self.settings.worker_name),
                    )

    async def reminder_is_current(self, job: NotificationJob) -> bool:
        async with connect(self.settings.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                cur = await conn.execute(
                    """
                    SELECT EXISTS (
                      SELECT 1
                        FROM app.notifications n
                        JOIN app.service_appointment_reservations r
                          ON r.id::text = n.payload->>'reservation_id'
                       WHERE n.id = %s
                         AND n.status = 'queued'
                         AND n.claimed_by = %s
                         AND r.status = 'confirmed'
                         AND r.scheduled_start = n.reminder_for_start
                    ) AS current
                    """,
                    (job.id, self.settings.worker_name),
                )
                row = await cur.fetchone()
                return bool(row and row["current"])

    async def run_once(self) -> bool:
        await self.suppress_without_consent()
        job = await self.claim()
        if job is None:
            return False
        try:
            validate_notification(job.template, job.payload)
            if job.template in {
                "service_appointment_reminder_24h",
                "service_appointment_reminder_1h",
            }:
                if not await self.reminder_is_current(job):
                    await self.fail(
                        job,
                        PermanentJobError("appointment reminder is stale"),
                        permanent=True,
                    )
                    return True
            provider_ref = await self.provider.send(
                channel=job.channel,
                destination=job.destination,
                template=job.template,
                payload=job.payload,
                idempotency_key=job.id,
            )
            if not provider_ref:
                raise RetryableJobError("notification provider returned no reference")
            await self.acknowledge(job, provider_ref)
        except PermanentJobError as exc:
            await self.fail(job, exc, permanent=True)
        except ProviderNotConfigured as exc:
            await self.fail(job, RetryableJobError(str(exc)))
        except Exception as exc:
            await self.fail(job, exc)
        return True

    async def run_forever(self, stop_event: asyncio.Event | None = None) -> None:
        while stop_event is None or not stop_event.is_set():
            did_work = await self.run_once()
            if not did_work and await pause_or_stop(
                stop_event, self.settings.poll_seconds
            ):
                return
