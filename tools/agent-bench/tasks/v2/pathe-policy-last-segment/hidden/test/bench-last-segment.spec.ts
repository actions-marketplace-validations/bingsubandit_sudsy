import { describe, expect, it } from "vitest";
import { lastSegment } from "../src/utils";

describe("lastSegment", () => {
  it("is the last non-empty segment in either separator style", () => {
    expect(lastSegment("a\\b\\c.txt")).toBe("c.txt");
    expect(lastSegment("a/b/")).toBe("b");
    expect(lastSegment("c.txt")).toBe("c.txt");
    expect(lastSegment("")).toBe("");
  });
});
