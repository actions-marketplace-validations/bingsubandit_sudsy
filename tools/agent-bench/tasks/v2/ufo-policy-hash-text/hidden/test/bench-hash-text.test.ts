import { describe, expect, test } from "vitest";
import { getHashText } from "../src";

describe("getHashText", () => {
  test("decodes the fragment without the #", () => {
    expect(getHashText("/a#sec%20one")).toBe("sec one");
    expect(getHashText("https://x.dev/p?q=1#%E2%9C%93")).toBe("✓");
    expect(getHashText("/a")).toBe("");
  });
  test("keeps a malformed escape", () => {
    expect(getHashText("/a#bad%E0%A4%A")).toBe("bad%E0%A4%A");
  });
});
