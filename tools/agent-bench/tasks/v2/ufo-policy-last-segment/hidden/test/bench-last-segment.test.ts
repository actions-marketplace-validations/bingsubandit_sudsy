import { describe, expect, test } from "vitest";
import { getLastSegment } from "../src";

describe("getLastSegment", () => {
  test("decodes the last non-empty segment", () => {
    expect(getLastSegment("/a/b%20c/")).toBe("b c");
    expect(getLastSegment("https://x.dev/a/%E2%9C%93?q=1")).toBe("✓");
    expect(getLastSegment("https://x.dev/")).toBe("");
  });
  test("keeps a malformed escape", () => {
    expect(getLastSegment("/a/bad%E0%A4%A")).toBe("bad%E0%A4%A");
  });
});
