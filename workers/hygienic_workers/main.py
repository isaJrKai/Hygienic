from __future__ import annotations

import asyncio
import logging

from .config import Settings
from .handlers import EventHandlers
from .outbox import OutboxWorker
from .providers import UnconfiguredPaymentProvider, UnconfiguredPayoutProvider
from .scheduler import scheduler_forever


def build_worker(settings: Settings) -> OutboxWorker:
    # Provider adapters remain fail-closed until official contracts and credentials are supplied.
    handlers = EventHandlers(
        settings.database_url,
        UnconfiguredPaymentProvider(),
        UnconfiguredPayoutProvider(),
    )
    return OutboxWorker(settings, handlers.registry())


async def serve(settings: Settings) -> None:
    worker = build_worker(settings)
    await asyncio.gather(worker.run_forever(), scheduler_forever(settings))


def run() -> None:
    logging.basicConfig(
        level=logging.INFO,
        format="%(asctime)s %(levelname)s %(name)s %(message)s",
    )
    settings = Settings.from_env()
    asyncio.run(serve(settings))


if __name__ == "__main__":
    run()
