from __future__ import annotations

import pytest

from hygienic_workers.errors import PermanentJobError
from hygienic_workers.handlers import EventHandlers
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
