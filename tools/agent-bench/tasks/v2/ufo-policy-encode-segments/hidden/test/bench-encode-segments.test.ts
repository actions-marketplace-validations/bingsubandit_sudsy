import { describe, expect, test } from "vitest";
import { encodeSegments } from "../src";

describe("encodeSegments", () => {
  test("encodes each segment and joins them with a slash", () => {
    expect(encodeSegments(["a b", "c/d"])).toBe("a%20b/c%2Fd");
    expect(encodeSegments(["x"])).toBe("x");
    expect(encodeSegments([])).toBe("");
  });
});
