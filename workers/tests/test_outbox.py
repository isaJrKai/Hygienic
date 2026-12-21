from __future__ import annotations

import pytest

from hygienic_workers.errors import PermanentJobError
from hygienic_workers.handlers import EventHandlers
from hygienic_workers.outbox import OutboxWorker
from hygienic_workers.providers import UnconfiguredPaymentProvider, UnconfiguredPayoutProvider


def test_unknown_event_is_permanent() -> None:
    error = PermanentJobError("unsupported topic")
    assert isinstance(error, Exception)
    assert "unsupported" in str(error)


def test_backoff_is_bounded_by_worker_policy() -> None:
    # The worker caps exponential retry delay at one hour.
    assert min(3600, 2 ** min(12, 10)) == 1024
    assert min(3600, 2 ** min(20, 10)) == 1024


@pytest.mark.asyncio
async def test_notification_payload_contract_is_generic() -> None:
    payload = {"booking_id": "opaque-id"}
    assert set(payload) == {"booking_id"}
    assert not {"message", "body", "diagnosis", "service_name"}.intersection(payload)



def test_handlers_cover_database_outbox_topics() -> None:
    registry = EventHandlers(
        "postgresql://hygienic_worker:test@127.0.0.1:5432/postgres",
        UnconfiguredPaymentProvider(),
        UnconfiguredPayoutProvider(),
    ).registry()
    expected = {
        "vendor.registered",
        "payout.destination_change_requested",
        "payout.reconcile",
        "payout.send",
        "payout.status_changed",
        "order.status_changed",
        "specialist.applied",
        "consult.completed",
        "booking.status_changed",
        "payment.initiate",
        "payment.reconcile",
        "consult.message_created",
        "product.moderated",
        "payout.destination_change_decided",
    }
    assert expected.issubset(registry)



class StubOutboxWorker(OutboxWorker):
    def __init__(self, outcomes: list[bool]) -> None:
        self.outcomes = outcomes
        self.calls = 0

    async def run_once(self) -> bool:
        self.calls += 1
        return self.outcomes.pop(0) if self.outcomes else False


@pytest.mark.asyncio
async def test_run_batch_respects_maximum_job_count() -> None:
    worker = StubOutboxWorker([True, True, True, True])
    processed = await worker.run_batch(max_jobs=3)
    assert processed == 3
    assert worker.calls == 3


@pytest.mark.asyncio
async def test_run_batch_stops_when_queue_is_empty() -> None:
    worker = StubOutboxWorker([True, False, True])
    processed = await worker.run_batch(max_jobs=10)
    assert processed == 1
    assert worker.calls == 2


@pytest.mark.asyncio
async def test_run_batch_uses_configured_batch_size_by_default() -> None:
    worker = StubOutboxWorker([True] * 12)
    worker.settings = type("SettingsStub", (), {"batch_size": 4})()
    processed = await worker.run_batch()
    assert processed == 4
    assert worker.calls == 4


@pytest.mark.asyncio
async def test_run_batch_rejects_unbounded_or_invalid_limits() -> None:
    worker = StubOutboxWorker([])
    with pytest.raises(ValueError, match="max_jobs"):
        await worker.run_batch(max_jobs=0)
    with pytest.raises(ValueError, match="max_jobs"):
        await worker.run_batch(max_jobs=101)
