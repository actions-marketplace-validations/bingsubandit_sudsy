import type { Cart } from "./cart.ts";

export function money(cents: number): string {
  const rest = String(cents % 100).padStart(2, "0");
  return `${Math.floor(cents / 100)}.${rest}`;
}

export function receipt(cart: Cart): string {
  const rows = cart.lines.map(
    (l) =>
      `${l.sku.padEnd(10)}${String(l.qty).padStart(3)}${money(l.priceCents * l.qty).padStart(10)}`,
  );
  rows.push(`${"TOTAL".padEnd(13)}${money(cart.total()).padStart(10)}`);
  return rows.join("\n");
}

export function summary(cart: Cart): { lines: number; total: number } {
  return { lines: cart.lines.length, total: cart.total() };
}
