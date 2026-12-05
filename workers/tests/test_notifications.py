from __future__ import annotations

import pytest

from hygienic_workers.errors import PermanentJobError
from hygienic_workers.notifications import validate_notification


def test_notification_accepts_only_opaque_order_reference() -> None:
    validate_notification("order_status_update", {"order_id": "order-123"})


def test_notification_rejects_health_or_message_content() -> None:
    with pytest.raises(PermanentJobError):
        validate_notification(
            "consultation_new_message",
            {"booking_id": "booking-123", "message": "private clinical text"},
        )


def test_notification_rejects_unknown_templates() -> None:
    with pytest.raises(PermanentJobError):
        validate_notification("freeform", {"body": "arbitrary content"})
