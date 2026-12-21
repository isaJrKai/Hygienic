from __future__ import annotations

import os
from dataclasses import dataclass
from urllib.parse import urlparse


@dataclass(frozen=True, slots=True)
class Settings:
    database_url: str
    worker_name: str
    poll_seconds: float = 2.0
    batch_size: int = 10
    lease_seconds: int = 90
    max_attempts: int = 12
    allow_remote_db: bool = False
    payment_provider_enabled: bool = False
    payout_provider_enabled: bool = False
    notification_provider_enabled: bool = False

    def __post_init__(self) -> None:
        if not self.worker_name or len(self.worker_name) > 100:
            raise ValueError("WORKER_NAME must be between 1 and 100 characters")
        if not 0.1 <= self.poll_seconds <= 60:
            raise ValueError("WORKER_POLL_SECONDS must be between 0.1 and 60")
        if not 1 <= self.batch_size <= 100:
            raise ValueError("WORKER_BATCH_SIZE must be between 1 and 100")
        if not 15 <= self.lease_seconds <= 3600:
            raise ValueError("WORKER_LEASE_SECONDS must be between 15 and 3600")
        if not 1 <= self.max_attempts <= 100:
            raise ValueError("WORKER_MAX_ATTEMPTS must be between 1 and 100")
        if (
            self.payment_provider_enabled
            or self.payout_provider_enabled
            or self.notification_provider_enabled
        ):
            raise ValueError(
                "external payment, payout and notification adapters are not configured; "
                "keep provider enablement flags false"
            )

    @classmethod
    def from_env(cls) -> Settings:
        database_url = os.environ.get("DATABASE_URL", "").strip()
        if not database_url:
            raise ValueError("DATABASE_URL is required")
        parsed = urlparse(database_url)
        if parsed.scheme not in {"postgres", "postgresql"}:
            raise ValueError("DATABASE_URL must be a PostgreSQL URL")
        worker_user = parsed.username or ""
        direct_worker_role = worker_user == "hygienic_worker"
        pooled_worker_role = (
            worker_user.startswith("hygienic_worker.")
            and len(worker_user.removeprefix("hygienic_worker.")) == 20
            and (parsed.hostname or "").endswith(".pooler.supabase.com")
        )
        if not (direct_worker_role or pooled_worker_role):
            raise ValueError(
                "workers must connect as hygienic_worker (optionally with a Supabase "
                "session-pooler project suffix)"
            )
        allow_remote = os.environ.get("WORKER_ALLOW_REMOTE_DB", "false").lower() == "true"
        if parsed.hostname not in {"localhost", "127.0.0.1", "::1"} and not allow_remote:
            raise ValueError("remote database connections require WORKER_ALLOW_REMOTE_DB=true")
        if parsed.hostname not in {"localhost", "127.0.0.1", "::1"}:
            if "sslmode=verify-full" not in parsed.query:
                raise ValueError("remote database connections require sslmode=verify-full")
        return cls(
            database_url=database_url,
            worker_name=os.environ.get("WORKER_NAME", "hygienic-worker-1"),
            poll_seconds=float(os.environ.get("WORKER_POLL_SECONDS", "2")),
            batch_size=int(os.environ.get("WORKER_BATCH_SIZE", "10")),
            lease_seconds=int(os.environ.get("WORKER_LEASE_SECONDS", "90")),
            max_attempts=int(os.environ.get("WORKER_MAX_ATTEMPTS", "12")),
            allow_remote_db=allow_remote,
            payment_provider_enabled=(
                os.environ.get("PAYMENT_PROVIDER_ENABLED", "false").lower() == "true"
            ),
            payout_provider_enabled=(
                os.environ.get("PAYOUT_PROVIDER_ENABLED", "false").lower() == "true"
            ),
            notification_provider_enabled=(
                os.environ.get("NOTIFICATION_PROVIDER_ENABLED", "false").lower() == "true"
            ),
        )
