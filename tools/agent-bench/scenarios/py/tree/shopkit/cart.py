"""A shopping cart."""

from dataclasses import dataclass, field


@dataclass
class Line:
    sku: str
    price_cents: int
    qty: int = 1

    @property
    def total(self) -> int:
        return self.price_cents * self.qty


@dataclass
class Cart:
    lines: list[Line] = field(default_factory=list)

    def add(self, sku: str, price_cents: int, qty: int = 1) -> None:
        for line in self.lines:
            if line.sku == sku:
                line.qty += qty
                return
        self.lines.append(Line(sku, price_cents, qty))

    def remove(self, sku: str) -> None:
        self.lines = [line for line in self.lines if line.sku != sku]

    def total(self) -> int:
        return sum(line.total for line in self.lines)

    def skus(self) -> list[str]:
        return [line.sku for line in self.lines]
