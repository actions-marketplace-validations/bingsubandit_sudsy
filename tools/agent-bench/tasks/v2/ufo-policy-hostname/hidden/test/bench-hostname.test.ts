import { describe, expect, test } from "vitest";
import { getHostname } from "../src";

describe("getHostname", () => {
  test("is the host without the port", () => {
    expect(getHostname("https://example.com:8080/a?x=1")).toBe("example.com");
    expect(getHostname("http://localhost")).toBe("localhost");
    expect(getHostname("//cdn.example.com/x.js")).toBe("cdn.example.com");
  });
  test("is empty for a relative input", () => {
    expect(getHostname("/relative")).toBe("");
  });
});
