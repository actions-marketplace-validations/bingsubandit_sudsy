"""Discounts and tax."""

import math

TAX_RATE = 0.2
BULK_MIN_QTY = 10


def with_tax(cents: int, rate: float = TAX_RATE) -> int:
    return math.ceil(cents * (1 + rate))


def bulk_discount(qty: int, cents: int) -> int:
    if qty >= BULK_MIN_QTY:
        return cents * 9 // 10
    return cents


def apply_coupon(cents: int, code: str) -> int:
    discounts = {"HALF": 50, "TENOFF": 10}
    percent = discounts.get(code, 0)
    return cents - cents * percent // 100


def split_evenly(cents: int, parts: int) -> list[int]:
    base, extra = divmod(cents, parts)
    return [base + (1 if i < extra else 0) for i in range(parts)]
