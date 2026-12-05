from __future__ import annotations

from contextlib import asynccontextmanager
from collections.abc import AsyncIterator

import psycopg
from psycopg import AsyncConnection
from psycopg.rows import dict_row


@asynccontextmanager
async def connect(database_url: str) -> AsyncIterator[AsyncConnection]:
    conn = await psycopg.AsyncConnection.connect(
        database_url, row_factory=dict_row, connect_timeout=10, autocommit=False
    )
    try:
        yield conn
    finally:
        await conn.close()


async def set_system_context(conn: AsyncConnection) -> None:
    # Transaction-local only. The worker role is separately constrained by SQL grants/RLS.
    await conn.execute("SELECT set_config('app.role', 'system', true)")
