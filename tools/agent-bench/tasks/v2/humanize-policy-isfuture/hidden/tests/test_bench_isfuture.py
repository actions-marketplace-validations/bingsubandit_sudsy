from __future__ import annotations

import datetime as dt

from freezegun import freeze_time

from humanize.time import isfuture


@freeze_time("2026-06-15 12:00:00")
def test_isfuture() -> None:
    assert isfuture(dt.datetime(2026, 6, 15, 12, 0, 1))
    assert isfuture(dt.datetime(2027, 1, 1))
    assert not isfuture(dt.datetime(2026, 6, 15, 12, 0, 0))
    assert not isfuture(dt.datetime(2020, 1, 1))
