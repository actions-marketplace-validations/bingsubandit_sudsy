import { describe, expect, test } from "vitest";
import { getPort } from "../src";

describe("getPort", () => {
  test("is the port as a number", () => {
    expect(getPort("https://example.com:8080/a")).toBe(8080);
    expect(getPort("http://localhost:3000")).toBe(3000);
  });
  test("is undefined without a port", () => {
    expect(getPort("https://example.com/a")).toBeUndefined();
    expect(getPort("/relative")).toBeUndefined();
  });
});
