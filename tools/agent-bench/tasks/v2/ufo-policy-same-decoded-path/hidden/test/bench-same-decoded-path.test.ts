import { describe, expect, test } from "vitest";
import { isSameDecodedPath } from "../src";

describe("isSameDecodedPath", () => {
  test("compares the paths after decoding", () => {
    expect(isSameDecodedPath("/a%20b", "/a b")).toBe(true);
    expect(isSameDecodedPath("https://x.dev/%E2%9C%93?q=1", "/✓#h")).toBe(true);
    expect(isSameDecodedPath("/a", "/b")).toBe(false);
  });
  test("keeps a malformed escape", () => {
    expect(isSameDecodedPath("/a%E0%A4%A", "/a%E0%A4%A")).toBe(true);
  });
});
