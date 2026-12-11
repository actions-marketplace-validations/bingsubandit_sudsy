export interface Line {
  sku: string;
  priceCents: number;
  qty: number;
}

export class Cart {
  lines: Line[] = [];

  add(sku: string, priceCents: number, qty = 1): void {
    const line = this.lines.find((l) => l.sku === sku);
    if (line) {
      line.qty += qty;
      return;
    }
    this.lines.push({ sku, priceCents, qty });
  }

  remove(sku: string): void {
    this.lines = this.lines.filter((l) => l.sku !== sku);
  }

  total(): number {
    return this.lines.reduce((sum, l) => sum + l.priceCents * l.qty, 0);
  }

  skus(): string[] {
    return this.lines.map((l) => l.sku);
  }
}
