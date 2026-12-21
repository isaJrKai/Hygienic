from __future__ import annotations

import uuid
from typing import Any

from psycopg.types.json import Jsonb

from .db import connect, set_system_context
from .errors import PermanentJobError, RetryableJobError
from .providers import (
    PaymentInitiation,
    PaymentProvider,
    PayoutProvider,
    ProviderNotConfigured,
)


class EventHandlers:
    def __init__(
        self, database_url: str, payments: PaymentProvider, payouts: PayoutProvider
    ) -> None:
        self.database_url = database_url
        self.payments = payments
        self.payouts = payouts

    def registry(self) -> dict[str, Any]:
        return {
            "payment.initiate": self.payment_initiate,
            "payment.reconcile": self.payment_reconcile,
            "payout.send": self.payout_send,
            "payout.reconcile": self.payout_reconcile,
            "payout.status_changed": self.payout_status_changed,
            "order.status_changed": self.order_status_changed,
            "consult.message_created": self.consult_message_created,
            "consult.completed": self.consult_completed,
            "booking.status_changed": self.booking_status_changed,
            "service_appointment.status_changed": self.service_appointment_status_changed,
            "vendor.registered": self.vendor_registered,
            "specialist.applied": self.specialist_applied,
            "payout.destination_change_requested": self.payout_destination_requested,
            "payout.destination_change_decided": self.payout_destination_decided,
            "product.moderated": self.product_moderated,
        }

    async def _in_app_notice(
        self, user_id: str, template: str, entity_id: str, payload: dict[str, Any]
    ) -> None:
        # Store only generic templates and opaque IDs; never health details or product names.
        key = f"{template}:{user_id}:{entity_id}"
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                await conn.execute(
                    """
                    INSERT INTO app.notifications
                      (user_id, channel, template, payload, status, sent_at, idempotency_key)
                    VALUES (%s, 'in_app', %s, %s, 'sent', now(), %s)
                    ON CONFLICT (idempotency_key) WHERE idempotency_key IS NOT NULL DO NOTHING
                    """,
                    (user_id, template, Jsonb(payload), key),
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
                    SELECT id, provider, our_ref, provider_request_id, payer_phone_e164,
                           amount_ugx, status
                      FROM app.payments WHERE id = %s FOR UPDATE
                    """,
                    (payment_id,),
                )
                row = await cur.fetchone()
                if row is None:
                    raise PermanentJobError("payment record does not exist")
                if row["status"] not in {"initiated", "pending"}:
                    return
                provider_request_id = row["provider_request_id"]
                if provider_request_id is None:
                    provider_request_id = uuid.uuid4()
                    await conn.execute(
                        "UPDATE app.payments SET provider_request_id = %s WHERE id = %s",
                        (provider_request_id, payment_id),
                    )
                request = PaymentInitiation(
                    payment_id=str(row["id"]),
                    provider=row["provider"],
                    our_ref=row["our_ref"],
                    provider_request_id=str(provider_request_id),
                    phone_e164=row["payer_phone_e164"],
                    amount_ugx=row["amount_ugx"],
                )
        try:
            result = await self.payments.initiate(
                request, idempotency_key=request.provider_request_id
            )
        except ProviderNotConfigured as exc:
            raise RetryableJobError(str(exc)) from exc
        if result.status not in {"pending", "succeeded", "failed"} or not result.provider_ref:
            raise RetryableJobError("provider returned an invalid canonical payment result")
        if result.amount_ugx != request.amount_ugx or result.currency != "UGX":
            raise PermanentJobError(
                "provider initiation amount or currency did not match the order"
            )
        # An initiation response is never proof of captured money.
        # All initiation responses remain pending until independent status reconciliation.
        status = "pending"
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                await conn.execute(
                    """
                    UPDATE app.payments
                       SET provider_ref = %s, status = %s, last_checked_at = now()
                     WHERE id = %s AND status IN ('initiated','pending')
                    """,
                    (result.provider_ref, status, payment_id),
                )

    async def payment_reconcile(self, payload: dict[str, Any]) -> None:
        payment_id = str(payload.get("payment_id") or "")
        if not payment_id:
            raise PermanentJobError("payment.reconcile requires payment_id")
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                cur = await conn.execute(
                    """
                    SELECT id, provider, provider_request_id, status, amount_ugx
                      FROM app.payments WHERE id = %s FOR UPDATE
                    """,
                    (payment_id,),
                )
                row = await cur.fetchone()
                if row is None:
                    raise PermanentJobError("payment record does not exist")
                if row["status"] not in {"initiated", "pending"}:
                    return
                provider = row["provider"]
                if provider not in {"mtn_momo", "airtel_money"}:
                    raise PermanentJobError("cash payments cannot use mobile-money reconciliation")
                provider_request_id = row["provider_request_id"]
                if provider_request_id is None:
                    provider_request_id = uuid.uuid4()
                    await conn.execute(
                        "UPDATE app.payments SET provider_request_id = %s WHERE id = %s",
                        (provider_request_id, payment_id),
                    )
                expected_amount = row["amount_ugx"]
        try:
            result = await self.payments.status(
                provider=provider, provider_request_id=str(provider_request_id)
            )
        except ProviderNotConfigured as exc:
            raise RetryableJobError(str(exc)) from exc
        if (
            result.status not in {"pending", "succeeded", "failed"}
            or not result.provider_ref
            or result.amount_ugx <= 0
            or len(result.currency) != 3
        ):
            raise RetryableJobError("provider returned an invalid canonical payment result")
        # Persist immutable provider evidence before invoking the atomic settlement function.
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                observation = await conn.execute(
                    """
                    INSERT INTO app.payment_provider_observations
                      (payment_id, provider, provider_ref, observed_status, amount_ugx,
                       expected_amount_ugx, amount_matches, observed_currency)
                    VALUES (%s, %s, %s, %s, %s, %s, %s, %s)
                    ON CONFLICT (payment_id, provider_ref, observed_status) DO NOTHING
                    RETURNING id
                    """,
                    (payment_id, provider, result.provider_ref, result.status, result.amount_ugx,
                     expected_amount, result.amount_ugx == expected_amount, result.currency),
                )
                observation_row = await observation.fetchone()
                if observation_row is None:
                    observation = await conn.execute(
                        """
                        SELECT id FROM app.payment_provider_observations
                         WHERE payment_id = %s AND provider_ref = %s AND observed_status = %s
                        """,
                        (payment_id, result.provider_ref, result.status),
                    )
                    observation_row = await observation.fetchone()
                await conn.execute(
                    "UPDATE app.payments SET last_checked_at = now() WHERE id = %s",
                    (payment_id,),
                )
                if observation_row is None:
                    raise RetryableJobError("provider observation could not be persisted")
                observation_id = observation_row["id"]
        if result.status in {"succeeded", "failed"}:
            if result.amount_ugx != expected_amount or result.currency != "UGX":
                raise PermanentJobError(
                    "provider final status amount or currency did not match the payment"
                )
            async with connect(self.database_url) as conn:
                async with conn.transaction():
                    await set_system_context(conn)
                    await conn.execute(
                        "SELECT app.record_verified_payment_result(%s, %s, %s, %s)",
                        (payment_id, result.provider_ref, result.status, observation_id),
                    )

    async def payout_send(self, payload: dict[str, Any]) -> None:
        payout_id = str(payload.get("payout_id") or "")
        if not payout_id:
            raise PermanentJobError("payout.send requires payout_id")
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                cur = await conn.execute(
                    """
                    SELECT p.id, p.vendor_id, p.specialist_id, p.amount_ugx,
                           p.destination_phone_e164, p.network, p.status, p.our_ref,
                           p.approved_by, p.second_approved_by,
                           p.requires_second_approval, p.provider_request_id,
                           CASE WHEN p.vendor_id IS NOT NULL THEN v.payout_phone_e164
                                ELSE s.payout_phone_e164 END AS current_phone,
                           CASE WHEN p.vendor_id IS NOT NULL THEN v.payout_network
                                ELSE s.payout_network END AS current_network,
                           EXISTS (
                             SELECT 1 FROM app.payout_destination_changes c
                              WHERE c.status = 'pending'
                                AND (
                                  (p.vendor_id IS NOT NULL AND c.vendor_id = p.vendor_id)
                                  OR (
                                    p.specialist_id IS NOT NULL
                                    AND c.specialist_id = p.specialist_id
                                  )
                                )
                           ) AS pending_destination_change
                      FROM app.payouts p
                      LEFT JOIN app.vendors v ON v.id = p.vendor_id
                      LEFT JOIN app.specialists s ON s.id = p.specialist_id
                     WHERE p.id = %s FOR UPDATE OF p
                    """,
                    (payout_id,),
                )
                row = await cur.fetchone()
                if row is None:
                    raise PermanentJobError("payout record does not exist")
                if row["status"] != "approved":
                    return
                if row["pending_destination_change"]:
                    raise RetryableJobError("payout destination change is awaiting review")
                if (
                    row["current_phone"] != row["destination_phone_e164"]
                    or row["current_network"] != row["network"]
                ):
                    raise PermanentJobError(
                        "payout destination snapshot no longer matches the approved destination"
                    )
                if row["approved_by"] is None:
                    raise PermanentJobError("payout lacks first approval")
                if row["requires_second_approval"] and (
                    row["second_approved_by"] is None
                    or row["second_approved_by"] == row["approved_by"]
                ):
                    raise PermanentJobError("payout lacks independent second approval")
                provider_request_id = row["provider_request_id"]
                if provider_request_id is None:
                    provider_request_id = uuid.uuid4()
                    await conn.execute(
                        "UPDATE app.payouts SET provider_request_id = %s WHERE id = %s",
                        (provider_request_id, payout_id),
                    )
                details = row
        try:
            provider_ref = await self.payouts.send(
                provider_request_id=str(provider_request_id),
                destination=details["destination_phone_e164"],
                network=details["network"],
                amount_ugx=details["amount_ugx"],
                our_ref=details["our_ref"],
            )
        except ProviderNotConfigured as exc:
            raise RetryableJobError(str(exc)) from exc
        if not provider_ref:
            raise RetryableJobError("payout provider returned no reference")
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                await conn.execute(
                    """
                    UPDATE app.payouts
                       SET status = 'sent', provider_ref = %s, sent_at = now()
                     WHERE id = %s AND status = 'approved'
                       AND approved_by IS NOT NULL
                       AND (NOT requires_second_approval OR
                            (second_approved_by IS NOT NULL AND second_approved_by <> approved_by))
                    """,
                    (provider_ref, payout_id),
                )

    async def payout_reconcile(self, payload: dict[str, Any]) -> None:
        payout_id = str(payload.get("payout_id") or "")
        if not payout_id:
            raise PermanentJobError("payout.reconcile requires payout_id")
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                cur = await conn.execute(
                    """
                    SELECT id, provider_request_id, network, status, amount_ugx
                      FROM app.payouts WHERE id = %s FOR UPDATE
                    """,
                    (payout_id,),
                )
                row = await cur.fetchone()
                if row is None:
                    raise PermanentJobError("payout record does not exist")
                if row["status"] != "sent":
                    return
                provider_request_id = row["provider_request_id"]
                if provider_request_id is None:
                    raise PermanentJobError("sent payout has no provider request ID")
                expected_amount = row["amount_ugx"]
                network = row["network"]
        try:
            result = await self.payouts.status(
                network=network, provider_request_id=str(provider_request_id)
            )
        except ProviderNotConfigured as exc:
            raise RetryableJobError(str(exc)) from exc
        if (
            result.status not in {"pending", "succeeded", "failed"}
            or not result.provider_ref
            or result.amount_ugx <= 0
            or len(result.currency) != 3
        ):
            raise RetryableJobError("payout provider returned an invalid canonical status")
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                observation = await conn.execute(
                    """
                    INSERT INTO app.payout_provider_observations
                      (payout_id, network, provider_ref, observed_status, amount_ugx,
                       expected_amount_ugx, amount_matches, observed_currency)
                    VALUES (%s, %s, %s, %s, %s, %s, %s, %s)
                    ON CONFLICT (payout_id, provider_ref, observed_status) DO NOTHING
                    RETURNING id
                    """,
                    (payout_id, network, result.provider_ref, result.status, result.amount_ugx,
                     expected_amount, result.amount_ugx == expected_amount, result.currency),
                )
                observation_row = await observation.fetchone()
                if observation_row is None:
                    observation = await conn.execute(
                        """
                        SELECT id FROM app.payout_provider_observations
                         WHERE payout_id = %s AND provider_ref = %s AND observed_status = %s
                        """,
                        (payout_id, result.provider_ref, result.status),
                    )
                    observation_row = await observation.fetchone()
                if observation_row is None:
                    raise RetryableJobError("payout provider observation could not be persisted")
                await conn.execute(
                    "UPDATE app.payouts SET last_checked_at = now() WHERE id = %s",
                    (payout_id,),
                )
                observation_id = observation_row["id"]
        if result.status in {"succeeded", "failed"}:
            if result.amount_ugx != expected_amount or result.currency != "UGX":
                raise PermanentJobError(
                    "payout provider amount or currency did not match the approved payout"
                )
            async with connect(self.database_url) as conn:
                async with conn.transaction():
                    await set_system_context(conn)
                    await conn.execute(
                        "SELECT app.record_verified_payout_result(%s, %s, %s, %s)",
                        (payout_id, result.provider_ref, result.status, observation_id),
                    )

    async def payout_status_changed(self, payload: dict[str, Any]) -> None:
        payout_id = str(payload.get("payout_id") or "")
        if not payout_id:
            raise PermanentJobError("payout.status_changed requires payout_id")
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                cur = await conn.execute(
                    """
                    SELECT COALESCE(v.owner_user_id, s.user_id) AS owner_user_id
                      FROM app.payouts p
                      LEFT JOIN app.vendors v ON v.id = p.vendor_id
                      LEFT JOIN app.specialists s ON s.id = p.specialist_id
                     WHERE p.id = %s AND p.status IN ('confirmed','failed')
                    """,
                    (payout_id,),
                )
                row = await cur.fetchone()
        if row and row["owner_user_id"]:
            await self._in_app_notice(
                str(row["owner_user_id"]), "payout_status_update", payout_id,
                {"payout_id": payout_id},
            )

    async def order_status_changed(self, payload: dict[str, Any]) -> None:
        order_id = str(payload.get("order_id") or "")
        if not order_id:
            raise PermanentJobError("order.status_changed requires order_id")
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                cur = await conn.execute(
                    "SELECT user_id FROM app.orders WHERE id = %s", (order_id,)
                )
                row = await cur.fetchone()
        if row:
            await self._in_app_notice(
                str(row["user_id"]), "order_status_update",
                f"{order_id}:{payload.get('status', 'changed')}", {"order_id": order_id}
            )

    async def consult_message_created(self, payload: dict[str, Any]) -> None:
        booking_id = str(payload.get("booking_id") or "")
        if not booking_id:
            raise PermanentJobError("consult.message_created requires booking_id")
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                cur = await conn.execute(
                    """
                    SELECT b.client_user_id, s.user_id AS specialist_user_id,
                           m.sender_user_id
                      FROM app.bookings b
                      JOIN app.specialists s ON s.id = b.specialist_id
                      JOIN app.consult_messages m ON m.booking_id = b.id
                     WHERE b.id = %s AND m.id = %s
                    """,
                    (booking_id, str(payload.get("message_id") or "")),
                )
                row = await cur.fetchone()
        if row:
            recipient = (
                row["specialist_user_id"]
                if row["sender_user_id"] == row["client_user_id"]
                else row["client_user_id"]
            )
            await self._in_app_notice(
                str(recipient), "consultation_new_message", str(payload.get("message_id") or ""),
                {"booking_id": booking_id},
            )

    async def booking_status_changed(self, payload: dict[str, Any]) -> None:
        booking_id = str(payload.get("booking_id") or "")
        if not booking_id:
            raise PermanentJobError("booking.status_changed requires booking_id")
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                cur = await conn.execute(
                    """
                    SELECT b.client_user_id, s.user_id AS specialist_user_id
                      FROM app.bookings b
                      JOIN app.specialists s ON s.id = b.specialist_id
                     WHERE b.id = %s
                    """,
                    (booking_id,),
                )
                row = await cur.fetchone()
        if row:
            await self._in_app_notice(
                str(row["client_user_id"]), "booking_status_update", booking_id,
                {"booking_id": booking_id},
            )
            await self._in_app_notice(
                str(row["specialist_user_id"]), "booking_status_update", booking_id,
                {"booking_id": booking_id},
            )

    async def consult_completed(self, payload: dict[str, Any]) -> None:
        booking_id = str(payload.get("booking_id") or "")
        if not booking_id:
            raise PermanentJobError("consult.completed requires booking_id")
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                cur = await conn.execute(
                    """
                    SELECT b.client_user_id, s.user_id AS specialist_user_id
                      FROM app.bookings b
                      JOIN app.specialists s ON s.id = b.specialist_id
                     WHERE b.id = %s AND b.status = 'completed'
                    """,
                    (booking_id,),
                )
                row = await cur.fetchone()
        if row:
            await self._in_app_notice(
                str(row["client_user_id"]), "consultation_completed", booking_id,
                {"booking_id": booking_id},
            )
            await self._in_app_notice(
                str(row["specialist_user_id"]), "consultation_completed", booking_id,
                {"booking_id": booking_id},
            )

    async def service_appointment_status_changed(self, payload: dict[str, Any]) -> None:
        reservation_id = str(payload.get("reservation_id") or "")
        status = str(payload.get("status") or "")
        if not reservation_id or not status:
            raise PermanentJobError(
                "service_appointment.status_changed requires reservation_id and status"
            )
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                cur = await conn.execute(
                    """
                    SELECT r.customer_user_id, r.assigned_member_user_id, p.owner_user_id
                      FROM app.service_appointment_reservations r
                      JOIN app.service_providers p ON p.id = r.provider_id
                     WHERE r.id = %s
                    """,
                    (reservation_id,),
                )
                row = await cur.fetchone()
        if not row:
            raise PermanentJobError("service appointment reservation does not exist")
        recipients = {
            str(row["customer_user_id"]),
            str(row["assigned_member_user_id"]),
            str(row["owner_user_id"]),
        }
        for user_id in sorted(recipients):
            await self._in_app_notice(
                user_id,
                "service_appointment_update",
                f"{reservation_id}:{status}",
                {"reservation_id": reservation_id},
            )

    async def vendor_registered(self, payload: dict[str, Any]) -> None:
        if not payload.get("vendor_id"):
            raise PermanentJobError("vendor.registered requires vendor_id")

    async def specialist_applied(self, payload: dict[str, Any]) -> None:
        if not payload.get("specialist_id"):
            raise PermanentJobError("specialist.applied requires specialist_id")

    async def payout_destination_requested(self, payload: dict[str, Any]) -> None:
        if not payload.get("change_id"):
            raise PermanentJobError("payout destination event requires change_id")

    async def payout_destination_decided(self, payload: dict[str, Any]) -> None:
        change_id = str(payload.get("change_id") or "")
        if not change_id:
            raise PermanentJobError("payout destination decision requires change_id")
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                cur = await conn.execute(
                    """
                    SELECT COALESCE(v.owner_user_id, s.user_id) AS owner_user_id
                      FROM app.payout_destination_changes c
                      LEFT JOIN app.vendors v ON v.id = c.vendor_id
                      LEFT JOIN app.specialists s ON s.id = c.specialist_id
                     WHERE c.id = %s AND c.status IN ('approved','rejected')
                    """,
                    (change_id,),
                )
                row = await cur.fetchone()
        if row and row["owner_user_id"]:
            await self._in_app_notice(
                str(row["owner_user_id"]), "payout_destination_decision", change_id,
                {"change_id": change_id},
            )

    async def product_moderated(self, payload: dict[str, Any]) -> None:
        product_id = str(payload.get("product_id") or "")
        if not product_id:
            raise PermanentJobError("product.moderated requires product_id")
        async with connect(self.database_url) as conn:
            async with conn.transaction():
                await set_system_context(conn)
                cur = await conn.execute(
                    """
                    SELECT v.owner_user_id
                      FROM app.products p JOIN app.vendors v ON v.id = p.vendor_id
                     WHERE p.id = %s
                    """,
                    (product_id,),
                )
                row = await cur.fetchone()
        if row:
            await self._in_app_notice(
                str(row["owner_user_id"]), "product_moderation_update",
                f"{product_id}:{payload.get('status', 'changed')}",
                {"product_id": product_id},
            )
