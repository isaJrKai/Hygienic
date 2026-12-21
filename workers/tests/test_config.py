from __future__ import annotations

import pytest

from hygienic_workers.config import Settings


def test_worker_requires_restricted_database_role(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("DATABASE_URL", "postgresql://postgres:secret@localhost:5432/postgres")
    with pytest.raises(ValueError, match="hygienic_worker"):
        Settings.from_env()


def test_local_worker_database_is_allowed(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv(
        "DATABASE_URL", "postgresql://hygienic_worker:secret@127.0.0.1:5432/postgres"
    )
    assert Settings.from_env().worker_name == "hygienic-worker-1"


def test_remote_database_requires_explicit_opt_in_and_tls(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv(
        "DATABASE_URL", "postgresql://hygienic_worker:secret@db.example.com:5432/postgres"
    )
    with pytest.raises(ValueError, match="WORKER_ALLOW_REMOTE_DB"):
        Settings.from_env()
    monkeypatch.setenv("WORKER_ALLOW_REMOTE_DB", "true")
    with pytest.raises(ValueError, match="sslmode=verify-full"):
        Settings.from_env()
    monkeypatch.setenv(
        "DATABASE_URL",
        "postgresql://hygienic_worker:secret@db.example.com:5432/postgres?sslmode=verify-full",
    )
    assert Settings.from_env().allow_remote_db


def test_unimplemented_provider_flags_fail_fast(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv(
        "DATABASE_URL", "postgresql://hygienic_worker:secret@127.0.0.1:5432/postgres"
    )
    monkeypatch.setenv("PAYMENT_PROVIDER_ENABLED", "true")
    with pytest.raises(ValueError, match="adapters are not configured"):
        Settings.from_env()

    monkeypatch.setenv("PAYMENT_PROVIDER_ENABLED", "false")
    monkeypatch.setenv("PAYOUT_PROVIDER_ENABLED", "false")
    monkeypatch.setenv("NOTIFICATION_PROVIDER_ENABLED", "true")
    with pytest.raises(ValueError, match="adapters are not configured"):
        Settings.from_env()


@pytest.mark.parametrize(
    ("name", "value", "message"),
    [
        ("WORKER_POLL_SECONDS", "0", "WORKER_POLL_SECONDS"),
        ("WORKER_BATCH_SIZE", "101", "WORKER_BATCH_SIZE"),
        ("WORKER_LEASE_SECONDS", "5", "WORKER_LEASE_SECONDS"),
        ("WORKER_MAX_ATTEMPTS", "0", "WORKER_MAX_ATTEMPTS"),
    ],
)
def test_worker_limits_are_validated(
    monkeypatch: pytest.MonkeyPatch,
    name: str,
    value: str,
    message: str,
) -> None:
    monkeypatch.setenv(
        "DATABASE_URL", "postgresql://hygienic_worker:secret@127.0.0.1:5432/postgres"
    )
    monkeypatch.setenv(name, value)
    with pytest.raises(ValueError, match=message):
        Settings.from_env()


def test_remote_supabase_session_pooler_accepts_scoped_worker_role(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setenv(
        "DATABASE_URL",
        "postgresql://hygienic_worker.rdivhgghjmrgvbyqxlff:secret@"
        "aws-0-eu-west-2.pooler.supabase.com:5432/postgres?sslmode=verify-full",
    )
    monkeypatch.setenv("WORKER_ALLOW_REMOTE_DB", "true")
    settings = Settings.from_env()
    assert settings.allow_remote_db
