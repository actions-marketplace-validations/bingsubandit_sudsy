import assert from "node:assert/strict";
import { test } from "node:test";
import { roundTo5 } from "../src/pricing.ts";

test("roundTo5", () => {
  assert.deepEqual([1000, 1002, 1003, 1007, 1008].map(roundTo5), [1000, 1000, 1005, 1005, 1010]);
});
