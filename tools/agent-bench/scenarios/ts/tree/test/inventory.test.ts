import assert from "node:assert/strict";
import { test } from "node:test";
import { Inventory, OutOfStock } from "../src/inventory.ts";

test("reserve and restock", () => {
  const inv = new Inventory({ a: 2 });
  inv.reserve("a", 2);
  assert.throws(() => inv.reserve("a", 1), OutOfStock);
  inv.restock("a", 5);
  assert.equal(inv.available("a"), 5);
  assert.deepEqual(inv.low(), []);
});
