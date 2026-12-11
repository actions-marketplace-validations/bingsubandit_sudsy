import assert from "node:assert/strict";
import { test } from "node:test";
import { Cart } from "../src/cart.ts";
import { money, receipt, summary } from "../src/report.ts";

test("money and receipt", () => {
  const cart = new Cart();
  cart.add("tea", 450, 2);
  assert.equal(money(905), "9.05");
  assert.ok(receipt(cart).split("\n").at(-1)?.endsWith("9.00"));
  assert.deepEqual(summary(cart), { lines: 1, total: 900 });
});
