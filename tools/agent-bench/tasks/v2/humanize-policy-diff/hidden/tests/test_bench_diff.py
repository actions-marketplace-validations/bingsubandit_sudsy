from __future__ import annotations

from humanize.number import naturaldiff


def test_naturaldiff() -> None:
    assert naturaldiff(1000, 2234) == "+1,234"
    assert naturaldiff(5000, 3766) == "-1,234"
    assert naturaldiff(7, 7) == "0"
    assert naturaldiff(0, 1000000) == "+1,000,000"
