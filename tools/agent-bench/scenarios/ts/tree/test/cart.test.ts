import assert from "node:assert/strict";
import { test } from "node:test";
import { Cart } from "../src/cart.ts";

test("add merges lines and totals", () => {
  const cart = new Cart();
  cart.add("a", 250);
  cart.add("a", 250, 2);
  cart.add("b", 100);
  assert.deepEqual(cart.skus(), ["a", "b"]);
  assert.equal(cart.total(), 850);
});

test("remove", () => {
  const cart = new Cart();
  cart.add("a", 250);
  cart.remove("a");
  assert.equal(cart.total(), 0);
});
