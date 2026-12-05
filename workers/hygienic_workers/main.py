from __future__ import annotations

import asyncio
import logging

from .config import Settings
from .handlers import EventHandlers
from .outbox import OutboxWorker
from .providers import UnconfiguredPaymentProvider


def build_worker(settings: Settings) -> OutboxWorker:
    # Provider adapters remain fail-closed until the official provider contracts and credentials
    # are supplied. This prevents synthetic payment success or accidental money movement.
    handlers = EventHandlers(settings.database_url, UnconfiguredPaymentProvider())
    return OutboxWorker(settings, handlers.registry())


def run() -> None:
    logging.basicConfig(
        level=logging.INFO,
        format="%(asctime)s %(levelname)s %(name)s %(message)s",
    )
    settings = Settings.from_env()
    asyncio.run(build_worker(settings).run_forever())


if __name__ == "__main__":
    run()
