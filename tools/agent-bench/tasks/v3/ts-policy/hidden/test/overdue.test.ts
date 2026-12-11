import assert from "node:assert/strict";
import { test } from "node:test";
import { clock } from "../src/clock.ts";
import { daysOverdue } from "../src/report.ts";

test("daysOverdue counts whole days", () => {
  clock.now = () => new Date("2026-03-10T12:00:00Z");
  assert.equal(daysOverdue(new Date("2026-03-01T00:00:00Z")), 9);
  assert.equal(daysOverdue(new Date("2026-03-20T00:00:00Z")), 0);
});
