import { describe, expect, test } from "vitest";
import { getParamNames } from "../src";

describe("getParamNames", () => {
  test("lists each query parameter name once, in order", () => {
    expect(getParamNames("/a?b=1&a=2&b=3")).toEqual(["b", "a"]);
    expect(getParamNames("https://x.dev/p?x&y=1#h")).toEqual(["x", "y"]);
  });
  test("is empty without a query", () => {
    expect(getParamNames("/a")).toEqual([]);
  });
});
