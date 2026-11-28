from __future__ import annotations

import datetime as dt

from freezegun import freeze_time

from humanize.time import naturaldaysleft


@freeze_time("2026-06-15 23:59:00")
def test_naturaldaysleft() -> None:
    assert naturaldaysleft(dt.date(2026, 6, 18)) == "3 days left"
    assert naturaldaysleft(dt.date(2026, 6, 16)) == "1 day left"
    assert naturaldaysleft(dt.date(2026, 6, 15)) == "last day"
    assert naturaldaysleft(dt.date(2026, 6, 14)) == "expired"
