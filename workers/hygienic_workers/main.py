from __future__ import annotations

import asyncio
import logging

from .config import Settings
from .handlers import EventHandlers
from .notifications import NotificationWorker
from .outbox import OutboxWorker
from .providers import (
    UnconfiguredNotificationProvider,
    UnconfiguredPaymentProvider,
    UnconfiguredPayoutProvider,
)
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
    tasks = [worker.run_forever(), scheduler_forever(settings)]
    if settings.notification_provider_enabled:
        notifier = NotificationWorker(
            settings, UnconfiguredNotificationProvider()
        )
        tasks.append(notifier.run_forever())
    await asyncio.gather(*tasks)


def run() -> None:
    logging.basicConfig(
        level=logging.INFO,
        format="%(asctime)s %(levelname)s %(name)s %(message)s",
    )
    settings = Settings.from_env()
    asyncio.run(serve(settings))


if __name__ == "__main__":
    run()
