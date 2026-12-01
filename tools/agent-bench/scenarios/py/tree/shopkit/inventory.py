"""Stock levels."""


class OutOfStock(Exception):
    pass


class Inventory:
    def __init__(self, stock: dict[str, int] | None = None) -> None:
        self.stock = dict(stock or {})

    def available(self, sku: str) -> int:
        return self.stock.get(sku, 0)

    def reserve(self, sku: str, qty: int) -> None:
        if self.available(sku) < qty:
            raise OutOfStock(sku)
        self.stock[sku] -= qty

    def restock(self, sku: str, qty: int) -> None:
        self.stock[sku] = self.available(sku) + qty

    def low(self, threshold: int = 3) -> list[str]:
        return sorted(sku for sku, n in self.stock.items() if n <= threshold)
