from __future__ import annotations

import datetime as dt

from freezegun import freeze_time

from humanize.time import naturalweekday


@freeze_time("2026-06-15")
def test_naturalweekday() -> None:
    assert naturalweekday(dt.date(2026, 6, 15)) == "today"
    assert naturalweekday(dt.date(2026, 6, 16)) == "tomorrow"
    assert naturalweekday(dt.date(2026, 6, 14)) == "yesterday"
    assert naturalweekday(dt.date(2026, 6, 19)) == "Friday"
