import { describe, expect, test } from "vitest";
import { getQueryParam } from "../src";

describe("getQueryParam", () => {
  test("is the first decoded value of the key", () => {
    expect(getQueryParam("/a?x=1%202&y=3", "x")).toBe("1 2");
    expect(getQueryParam("/a?x=a+b", "x")).toBe("a b");
    expect(getQueryParam("/a?x=1&x=2", "x")).toBe("1");
  });
  test("is undefined when the key is missing", () => {
    expect(getQueryParam("/a?y=1", "x")).toBeUndefined();
    expect(getQueryParam("/a", "x")).toBeUndefined();
  });
});
