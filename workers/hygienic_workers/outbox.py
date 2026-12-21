from __future__ import annotations

import asyncio
import json
import logging
import random
from collections.abc import Awaitable, Callable
from dataclasses import dataclass
from typing import Any

from .config import Settings
from .db import connect, set_system_context
from .errors import PermanentJobError
from .lifecycle import pause_or_stop

log = logging.getLogger("hygienic.workers.outbox")
Handler = Callable[[dict[str, Any]], Awaitable[None]]


@dataclass(frozen=True, slots=True)
class Job:
    id: int
    topic: str
    aggregate_id: str
    payload: dict[str, Any]
    attempts: int


class OutboxWorker:
    def __init__(self, settings: Settings, handlers: dict[str, Handler]) -> None:
        self.settings = settings
        self.handlers = handlers

    async def claim(self) -> Job | None:
        async with connect(self.settings.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                cur = await conn.execute(
                    """
                    WITH candidate AS (
                      SELECT id FROM app.outbox
                      WHERE processed_at IS NULL
                        AND next_attempt_at <= now()
                        AND (locked_until IS NULL OR locked_until < now())
                        AND NOT (
                          topic IN ('payment.initiate','payment.reconcile')
                          AND NOT %s
                        )
                        AND NOT (topic IN ('payout.send','payout.reconcile') AND NOT %s)
                      ORDER BY created_at, id
                      FOR UPDATE SKIP LOCKED
                      LIMIT 1
                    )
                    UPDATE app.outbox o
                       SET locked_until = now() + (%s * interval '1 second'),
                           claimed_by = %s, last_attempt_at = now(), attempts = attempts + 1
                      FROM candidate c
                     WHERE o.id = c.id
                    RETURNING o.id, o.topic, o.aggregate_id, o.payload, o.attempts
                    """,
                    (
                        self.settings.payment_provider_enabled,
                        self.settings.payout_provider_enabled,
                        self.settings.lease_seconds,
                        self.settings.worker_name,
                    ),
                )
                row = await cur.fetchone()
                if row is None:
                    return None
                payload = row["payload"]
                if isinstance(payload, str):
                    payload = json.loads(payload)
                return Job(
                    row["id"], row["topic"], str(row["aggregate_id"]), payload, row["attempts"]
                )

    async def acknowledge(self, job: Job) -> None:
        async with connect(self.settings.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                await conn.execute(
                    """
                    UPDATE app.outbox
                       SET processed_at = now(), locked_until = NULL,
                           claimed_by = NULL, last_error = NULL
                     WHERE id = %s AND processed_at IS NULL AND claimed_by = %s
                    """,
                    (job.id, self.settings.worker_name),
                )

    async def fail(self, job: Job, error: Exception, permanent: bool = False) -> None:
        code = type(error).__name__[:80]
        async with connect(self.settings.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                if permanent or job.attempts >= self.settings.max_attempts:
                    await conn.execute(
                        """
                        INSERT INTO app.outbox_dead_letters
                          (id, topic, aggregate_id, payload, attempts, last_error)
                        SELECT id, topic, aggregate_id, payload, attempts, %s
                          FROM app.outbox WHERE id = %s AND claimed_by = %s
                        ON CONFLICT (id) DO UPDATE
                          SET attempts = EXCLUDED.attempts, last_error = EXCLUDED.last_error
                        """,
                        (code, job.id, self.settings.worker_name),
                    )
                    await conn.execute(
                        "DELETE FROM app.outbox WHERE id = %s AND claimed_by = %s",
                        (job.id, self.settings.worker_name),
                    )
                    log.error("job moved to dead letter id=%s topic=%s", job.id, job.topic)
                else:
                    delay = min(3600, 2 ** min(job.attempts, 10)) + random.random()
                    await conn.execute(
                        """
                        UPDATE app.outbox
                           SET locked_until = NULL, claimed_by = NULL,
                               next_attempt_at = now() + (%s * interval '1 second'),
                               last_error = %s
                         WHERE id = %s AND processed_at IS NULL AND claimed_by = %s
                        """,
                        (delay, code, job.id, self.settings.worker_name),
                    )
                    log.warning(
                        "job retry scheduled id=%s topic=%s attempt=%s",
                        job.id, job.topic, job.attempts,
                    )

    async def run_once(self) -> bool:
        job = await self.claim()
        if job is None:
            return False
        try:
            handler = self.handlers.get(job.topic)
            if handler is None:
                raise PermanentJobError(f"unsupported topic: {job.topic}")
            await handler(job.payload)
            await self.acknowledge(job)
        except PermanentJobError as exc:
            await self.fail(job, exc, permanent=True)
        except Exception as exc:
            await self.fail(job, exc)
        return True

    async def run_batch(self, max_jobs: int | None = None) -> int:
        """Process a bounded number of claimed jobs, then exit cleanly."""
        limit = self.settings.batch_size if max_jobs is None else max_jobs
        if not 1 <= limit <= 100:
            raise ValueError("max_jobs must be between 1 and 100")

        processed = 0
        while processed < limit:
            if not await self.run_once():
                break
            processed += 1
        return processed

    async def run_forever(self, stop_event: asyncio.Event | None = None) -> None:
        while stop_event is None or not stop_event.is_set():
            did_work = await self.run_once()
            if not did_work and await pause_or_stop(
                stop_event, self.settings.poll_seconds
            ):
                return
