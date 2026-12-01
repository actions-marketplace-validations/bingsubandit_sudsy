"""Plain-text reports."""

from shopkit.cart import Cart


def money(cents: int) -> str:
    return f"{cents // 100}.{cents % 100:02d}"


def receipt(cart: Cart) -> str:
    rows = [
        f"{line.sku:<10}{line.qty:>3}{money(line.total):>10}" for line in cart.lines
    ]
    rows.append(f"{'TOTAL':<13}{money(cart.total()):>10}")
    return "\n".join(rows)


def summary(cart: Cart) -> dict[str, int]:
    return {"lines": len(cart.lines), "total": cart.total()}
