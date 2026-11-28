import { describe, expect, it } from "vitest";
import { isSamePath } from "../src/utils";

describe("isSamePath", () => {
  it("ignores the separator style and the drive letter case", () => {
    expect(isSamePath("a\\b\\c", "a/b/c")).toBe(true);
    expect(isSamePath("C:\\a", "c:/a")).toBe(true);
    expect(isSamePath("a/./b", "a\\b")).toBe(true);
    expect(isSamePath("a/b", "a/c")).toBe(false);
  });
});
