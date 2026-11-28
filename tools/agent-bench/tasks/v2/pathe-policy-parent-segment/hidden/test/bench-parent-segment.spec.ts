import { describe, expect, it } from "vitest";
import { hasParentSegment } from "../src/utils";

describe("hasParentSegment", () => {
  it("finds a .. segment in either separator style", () => {
    expect(hasParentSegment("a\\..\\b")).toBe(true);
    expect(hasParentSegment("../a")).toBe(true);
    expect(hasParentSegment("a/b..c/d")).toBe(false);
    expect(hasParentSegment("a\\b")).toBe(false);
  });
});
