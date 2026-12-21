from __future__ import annotations

import asyncio

import pytest

from hygienic_workers.config import Settings
from hygienic_workers.notifications import NotificationWorker
from hygienic_workers.outbox import OutboxWorker
from hygienic_workers.providers import UnconfiguredNotificationProvider
from hygienic_workers.scheduler import scheduler_forever


def settings() -> Settings:
    return Settings(
        database_url="postgresql://hygienic_worker:test@127.0.0.1:5432/postgres",
        worker_name="test-worker",
    )


@pytest.mark.asyncio
async def test_outbox_worker_exits_without_claiming_after_stop() -> None:
    worker = OutboxWorker(settings(), {})

    async def fail_if_called() -> bool:
        raise AssertionError("outbox poll must not run after shutdown")

    worker.run_once = fail_if_called  # type: ignore[method-assign]
    stop = asyncio.Event()
    stop.set()
    await worker.run_forever(stop)


@pytest.mark.asyncio
async def test_scheduler_exits_without_enqueuing_after_stop(monkeypatch) -> None:
    import hygienic_workers.scheduler as scheduler

    async def fail_if_called(_settings: Settings) -> None:
        raise AssertionError("scheduler must not enqueue after shutdown")

    monkeypatch.setattr(scheduler, "enqueue_scheduled_work", fail_if_called)
    stop = asyncio.Event()
    stop.set()
    await scheduler_forever(settings(), stop)


@pytest.mark.asyncio
async def test_notification_worker_exits_without_polling_after_stop() -> None:
    worker = NotificationWorker(settings(), UnconfiguredNotificationProvider())

    async def fail_if_called() -> bool:
        raise AssertionError("notification poll must not run after shutdown")

    worker.run_once = fail_if_called  # type: ignore[method-assign]
    stop = asyncio.Event()
    stop.set()
    await worker.run_forever(stop)
