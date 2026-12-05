from __future__ import annotations

import logging
from typing import Any

from psycopg.types.json import Jsonb

from .db import connect, set_system_context
from .errors import PermanentJobError, RetryableJobError
from .providers import (
    PaymentInitiation,
    PaymentProvider,
    ProviderNotConfigured,
)

log = logging.getLogger("hygienic.workers.handlers")


class EventHandlers:
    def __init__(self, database_url: str, payments: PaymentProvider) -> None:
        self.database_url = database_url
        self.payments = payments

    def registry(self) -> dict[str, Any]:
        return {
            "payment.initiate": self.payment_initiate,
            "order.status_changed": self.order_status_changed,
            "consult.message_created": self.consult_message_created,
            "vendor.registered": self.vendor_registered,
            "specialist.applied": self.specialist_applied,
            "payout.destination_change_requested": self.payout_destination_requested,
            "payout.destination_change_decided": self.payout_destination_decided,
            "product.moderated": self.product_moderated,
        }

    async def _in_app_notice(self, user_id: str, template: str, payload: dict[str, Any]) -> None:
        # Only generic templates and opaque entity IDs are stored; never health details or product names.
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                await conn.execute(
                    """
                    INSERT INTO app.notifications
                      (user_id, channel, template, payload, status, sent_at)
                    VALUES (%s, 'in_app', %s, %s, 'sent', now())
                    """,
                    (user_id, template, Jsonb(payload)),
                )

    async def payment_initiate(self, payload: dict[str, Any]) -> None:
        payment_id = str(payload.get("payment_id") or "")
        if not payment_id:
            raise PermanentJobError("payment.initiate requires payment_id")
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                cur = await conn.execute(
                    """
                    SELECT id, provider, our_ref, payer_phone_e164, amount_ugx, status
                      FROM app.payments WHERE id = %s FOR UPDATE
                    """,
                    (payment_id,),
                )
                row = await cur.fetchone()
                if row is None:
                    raise PermanentJobError("payment record does not exist")
                if row["status"] not in {"initiated", "pending"}:
                    return
                request = PaymentInitiation(
                    payment_id=str(row["id"]), provider=row["provider"], our_ref=row["our_ref"],
                    phone_e164=row["payer_phone_e164"], amount_ugx=row["amount_ugx"],
                )
        try:
            result = await self.payments.initiate(request, idempotency_key=request.our_ref)
        except ProviderNotConfigured as exc:
            raise RetryableJobError(str(exc)) from exc
        if result.status not in {"pending", "succeeded", "failed"} or not result.provider_ref:
            raise RetryableJobError("provider returned an invalid canonical payment result")
        # Provider response is authoritative only when returned by a configured adapter.
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                await conn.execute(
                    """
                    UPDATE app.payments
                       SET provider_ref = %s,
                           status = CASE WHEN %s = 'succeeded' THEN 'pending' ELSE %s END,
                           last_checked_at = now()
                     WHERE id = %s AND status IN ('initiated','pending')
                    """,
                    (result.provider_ref, result.status, result.status, payment_id),
                )

    async def order_status_changed(self, payload: dict[str, Any]) -> None:
        order_id = str(payload.get("order_id") or "")
        if not order_id:
            raise PermanentJobError("order.status_changed requires order_id")
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                cur = await conn.execute("SELECT user_id FROM app.orders WHERE id = %s", (order_id,))
                row = await cur.fetchone()
        if row:
            await self._in_app_notice(str(row["user_id"]), "order_status_update", {"order_id": order_id})

    async def consult_message_created(self, payload: dict[str, Any]) -> None:
        booking_id = str(payload.get("booking_id") or "")
        if not booking_id:
            raise PermanentJobError("consult.message_created requires booking_id")
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                cur = await conn.execute(
                    """
                    SELECT b.client_user_id, s.user_id AS specialist_user_id
                      FROM app.bookings b JOIN app.specialists s ON s.id = b.specialist_id
                     WHERE b.id = %s
                    """,
                    (booking_id,),
                )
                row = await cur.fetchone()
        if row:
            # Generic alert only. No message body, service name, sensitivity or clinical metadata.
            await self._in_app_notice(str(row["client_user_id"]), "consultation_new_message", {"booking_id": booking_id})
            await self._in_app_notice(str(row["specialist_user_id"]), "consultation_new_message", {"booking_id": booking_id})

    async def vendor_registered(self, payload: dict[str, Any]) -> None:
        # This event is intentionally acknowledged; moderation is a human workflow.
        if not payload.get("vendor_id"):
            raise PermanentJobError("vendor.registered requires vendor_id")

    async def specialist_applied(self, payload: dict[str, Any]) -> None:
        if not payload.get("specialist_id"):
            raise PermanentJobError("specialist.applied requires specialist_id")

    async def payout_destination_requested(self, payload: dict[str, Any]) -> None:
        # Never approve or change a payout destination in a background worker.
        if not payload.get("change_id"):
            raise PermanentJobError("payout destination event requires change_id")

    async def payout_destination_decided(self, payload: dict[str, Any]) -> None:
        if not payload.get("change_id"):
            raise PermanentJobError("payout destination decision requires change_id")

    async def product_moderated(self, payload: dict[str, Any]) -> None:
        if not payload.get("product_id"):
            raise PermanentJobError("product.moderated requires product_id")
