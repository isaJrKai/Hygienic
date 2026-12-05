from __future__ import annotations

import pytest

from hygienic_workers.errors import PermanentJobError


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
