from __future__ import annotations

from dataclasses import dataclass
from typing import Protocol


@dataclass(frozen=True, slots=True)
class PaymentInitiation:
    payment_id: str
    provider: str
    our_ref: str
    provider_request_id: str
    phone_e164: str
    amount_ugx: int


@dataclass(frozen=True, slots=True)
class ProviderPaymentResult:
    provider_ref: str
    status: str  # pending, succeeded, failed; never infer success from initiation.
    amount_ugx: int
    currency: str = "UGX"


class PaymentProvider(Protocol):
    async def initiate(
        self, request: PaymentInitiation, *, idempotency_key: str
    ) -> ProviderPaymentResult: ...

    async def status(
        self, *, provider: str, provider_request_id: str
    ) -> ProviderPaymentResult: ...


class NotificationProvider(Protocol):
    async def send(
        self, *, channel: str, destination: str, template: str,
        payload: dict, idempotency_key: str
    ) -> str: ...


class PayoutProvider(Protocol):
    async def send(
        self, *, provider_request_id: str, destination: str, network: str,
        amount_ugx: int, our_ref: str
    ) -> str: ...

    async def status(
        self, *, network: str, provider_request_id: str
    ) -> ProviderPaymentResult: ...


class ProviderNotConfigured(RuntimeError):
    pass


class UnconfiguredPaymentProvider:
    async def initiate(
        self, request: PaymentInitiation, *, idempotency_key: str
    ) -> ProviderPaymentResult:
        raise ProviderNotConfigured(f"{request.provider} payment adapter is not configured")

    async def status(
        self, *, provider: str, provider_request_id: str
    ) -> ProviderPaymentResult:
        raise ProviderNotConfigured("payment status adapter is not configured")


class UnconfiguredNotificationProvider:
    async def send(
        self, *, channel: str, destination: str, template: str,
        payload: dict, idempotency_key: str
    ) -> str:
        raise ProviderNotConfigured("SMS/WhatsApp provider adapter is not configured")


class UnconfiguredPayoutProvider:
    async def send(
        self, *, provider_request_id: str, destination: str, network: str,
        amount_ugx: int, our_ref: str
    ) -> str:
        raise ProviderNotConfigured("mobile-money disbursement adapter is not configured")

    async def status(
        self, *, network: str, provider_request_id: str
    ) -> ProviderPaymentResult:
        raise ProviderNotConfigured("payout status adapter is not configured")
