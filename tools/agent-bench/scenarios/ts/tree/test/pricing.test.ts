import assert from "node:assert/strict";
import { test } from "node:test";
import { applyCoupon, bulkDiscount, splitEvenly, withTax } from "../src/pricing.ts";

test("tax and discounts", () => {
  assert.equal(withTax(1000), 1200);
  assert.equal(bulkDiscount(10, 1000), 900);
  assert.equal(bulkDiscount(2, 1000), 1000);
  assert.equal(applyCoupon(1000, "HALF"), 500);
  assert.equal(applyCoupon(1000, "NOPE"), 1000);
});

test("splitEvenly keeps the total", () => {
  assert.deepEqual(splitEvenly(10, 3), [4, 3, 3]);
});
