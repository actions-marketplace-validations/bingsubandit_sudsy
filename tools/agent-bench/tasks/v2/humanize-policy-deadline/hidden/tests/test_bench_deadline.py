from __future__ import annotations

import datetime as dt

from freezegun import freeze_time

from humanize.time import naturaldeadline


@freeze_time("2026-06-15 10:30:00")
def test_naturaldeadline() -> None:
    assert naturaldeadline(dt.date(2026, 6, 15)) == "due today"
    assert naturaldeadline(dt.date(2026, 6, 16)) == "due in 1 day"
    assert naturaldeadline(dt.date(2026, 6, 20)) == "due in 5 days"
    assert naturaldeadline(dt.date(2026, 6, 14)) == "overdue by 1 day"
    assert naturaldeadline(dt.date(2026, 6, 1)) == "overdue by 14 days"
