import { describe, expect, test } from "vitest";
import { isSameOrigin } from "../src";

describe("isSameOrigin", () => {
  test("compares protocol and host of two absolute URLs", () => {
    expect(isSameOrigin("https://a.dev/x", "https://a.dev/y?z=1#h")).toBe(true);
    expect(isSameOrigin("https://A.dev/x", "https://a.dev:443/y")).toBe(false);
    expect(isSameOrigin("http://a.dev", "https://a.dev")).toBe(false);
    expect(isSameOrigin("https://a.dev", "https://b.dev")).toBe(false);
  });
  test("ignores the case of the host", () => {
    expect(isSameOrigin("https://A.DEV/x", "https://a.dev/y")).toBe(true);
  });
});
