export class OutOfStock extends Error {}

export class Inventory {
  stock: Map<string, number>;

  constructor(stock: Record<string, number> = {}) {
    this.stock = new Map(Object.entries(stock));
  }

  available(sku: string): number {
    return this.stock.get(sku) ?? 0;
  }

  reserve(sku: string, qty: number): void {
    if (this.available(sku) < qty) {
      throw new OutOfStock(sku);
    }
    this.stock.set(sku, this.available(sku) - qty);
  }

  restock(sku: string, qty: number): void {
    this.stock.set(sku, this.available(sku) + qty);
  }

  low(threshold = 3): string[] {
    return [...this.stock.entries()]
      .filter(([, n]) => n <= threshold)
      .map(([sku]) => sku)
      .sort();
  }
}
