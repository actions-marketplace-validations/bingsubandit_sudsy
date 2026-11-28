import { describe, expect, test } from "vitest";
import { withSegment } from "../src";

describe("withSegment", () => {
  test("appends one encoded segment to a path", () => {
    expect(withSegment("/a", "b c")).toBe("/a/b%20c");
    expect(withSegment("/a/", "d/e")).toBe("/a/d%2Fe");
    expect(withSegment("/", "x")).toBe("/x");
  });
});
