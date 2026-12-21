from __future__ import annotations

import asyncio
import logging
import signal
from contextlib import suppress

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

log = logging.getLogger("hygienic.workers")


def build_worker(settings: Settings) -> OutboxWorker:
    # Provider adapters remain fail-closed until official contracts and credentials are supplied.
    handlers = EventHandlers(
        settings.database_url,
        UnconfiguredPaymentProvider(),
        UnconfiguredPayoutProvider(),
    )
    return OutboxWorker(settings, handlers.registry())


async def serve(settings: Settings) -> None:
    stop_event = asyncio.Event()
    worker = build_worker(settings)
    tasks = [
        asyncio.create_task(worker.run_forever(stop_event), name="outbox-worker"),
        asyncio.create_task(
            scheduler_forever(settings, stop_event), name="schedule-worker"
        ),
    ]
    if settings.notification_provider_enabled:
        # Settings currently reject this flag until a configured notification
        # provider is shipped, so this is only an explicit future adapter seam.
        notifier = NotificationWorker(settings, UnconfiguredNotificationProvider())
        tasks.append(
            asyncio.create_task(
                notifier.run_forever(stop_event), name="notification-worker"
            )
        )

    loop = asyncio.get_running_loop()
    installed_signals: list[signal.Signals] = []
    for signum in (signal.SIGINT, signal.SIGTERM):
        try:
            loop.add_signal_handler(signum, stop_event.set)
            installed_signals.append(signum)
        except (NotImplementedError, RuntimeError):
            # Signal handlers are optional for tests and non-POSIX runtimes.
            pass

    stop_waiter = asyncio.create_task(stop_event.wait(), name="shutdown-waiter")
    log.info(
        "worker started name=%s poll_seconds=%s batch_size=%s lease_seconds=%s",
        settings.worker_name,
        settings.poll_seconds,
        settings.batch_size,
        settings.lease_seconds,
    )

    try:
        done, _ = await asyncio.wait(
            [*tasks, stop_waiter],
            return_when=asyncio.FIRST_COMPLETED,
        )
        if stop_waiter not in done:
            completed = next(task for task in tasks if task in done)
            error = completed.exception()
            if error is not None:
                raise error
            raise RuntimeError(f"{completed.get_name()} exited unexpectedly")
    finally:
        log.info("worker shutdown requested name=%s", settings.worker_name)
        stop_event.set()
        await asyncio.gather(*tasks, return_exceptions=True)
        stop_waiter.cancel()
        with suppress(asyncio.CancelledError):
            await stop_waiter
        for signum in installed_signals:
            with suppress(NotImplementedError, RuntimeError):
                loop.remove_signal_handler(signum)
        log.info("worker stopped name=%s", settings.worker_name)


def run() -> None:
    logging.basicConfig(
        level=logging.INFO,
        format="%(asctime)s %(levelname)s %(name)s %(message)s",
    )
    settings = Settings.from_env()
    asyncio.run(serve(settings))


if __name__ == "__main__":
    run()
