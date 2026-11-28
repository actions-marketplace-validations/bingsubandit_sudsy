from __future__ import annotations

from humanize.number import naturalrange


def test_naturalrange() -> None:
    assert naturalrange(1000, 2500) == "1,000 to 2,500"
    assert naturalrange(0, 12) == "0 to 12"
    assert naturalrange(1234567, 7654321) == "1,234,567 to 7,654,321"
