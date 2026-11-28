from __future__ import annotations

from humanize.number import naturalratio


def test_naturalratio() -> None:
    assert naturalratio(1234, 5000) == "1,234 of 5,000 (25%)"
    assert naturalratio(1, 3) == "1 of 3 (33%)"
    assert naturalratio(0, 0) == "0 of 0 (0%)"
    assert naturalratio(5000, 5000) == "5,000 of 5,000 (100%)"
