import { describe, expect, test } from "vitest";
import { withHashText } from "../src";

describe("withHashText", () => {
  test("sets the fragment to the encoded text", () => {
    expect(withHashText("/a", "sec one")).toBe("/a#sec%20one");
    expect(withHashText("/a?x=1#old", "new")).toBe("/a?x=1#new");
    expect(withHashText("https://x.dev/p", "✓")).toBe("https://x.dev/p#%E2%9C%93");
  });
});
