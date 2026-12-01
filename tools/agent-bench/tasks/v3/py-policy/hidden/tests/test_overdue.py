import datetime

from shopkit import clock, report


def test_days_overdue(monkeypatch):
    monkeypatch.setattr(clock, "today", lambda: datetime.date(2026, 3, 10))
    assert report.days_overdue(datetime.date(2026, 3, 1)) == 9
    assert report.days_overdue(datetime.date(2026, 3, 20)) == 0
