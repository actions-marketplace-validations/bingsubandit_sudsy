from __future__ import annotations

from humanize.number import naturalmoney


def test_naturalmoney() -> None:
    assert naturalmoney(1234.5) == "$1,234.50"
    assert naturalmoney(1000000, "€") == "€1,000,000.00"
    assert naturalmoney(0) == "$0.00"
