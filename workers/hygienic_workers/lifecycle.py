from __future__ import annotations

import asyncio


async def pause_or_stop(stop_event: asyncio.Event | None, seconds: float) -> bool:
    """Return True when shutdown was requested; finish the current leased job first."""
    if stop_event is None:
        await asyncio.sleep(seconds)
        return False
    if stop_event.is_set():
        return True
    try:
        await asyncio.wait_for(stop_event.wait(), timeout=seconds)
        return True
    except TimeoutError:
        return False
