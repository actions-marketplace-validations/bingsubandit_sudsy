export const TAX_RATE = 0.2;
export const BULK_MIN_QTY = 10;

export function withTax(cents: number, rate: number = TAX_RATE): number {
  return Math.ceil(cents * (1 + rate));
}

export function bulkDiscount(qty: number, cents: number): number {
  if (qty >= BULK_MIN_QTY) {
    return Math.floor((cents * 9) / 10);
  }
  return cents;
}

const COUPONS: Record<string, number> = { HALF: 50, TENOFF: 10 };

export function applyCoupon(cents: number, code: string): number {
  const percent = COUPONS[code] ?? 0;
  return cents - Math.floor((cents * percent) / 100);
}

export function splitEvenly(cents: number, parts: number): number[] {
  const base = Math.floor(cents / parts);
  const extra = cents % parts;
  return Array.from({ length: parts }, (_, i) => base + (i < extra ? 1 : 0));
}
