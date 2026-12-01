"""The one place that reads the system clock."""

import datetime


def today() -> datetime.date:
    return datetime.date.today()
