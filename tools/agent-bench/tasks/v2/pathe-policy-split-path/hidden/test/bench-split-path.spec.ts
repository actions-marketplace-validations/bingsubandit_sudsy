import { describe, expect, it } from "vitest";
import { splitPath } from "../src/utils";

describe("splitPath", () => {
  it("splits on either separator and drops empty segments", () => {
    expect(splitPath("a\\b/c")).toEqual(["a", "b", "c"]);
    expect(splitPath("c:\\x\\y")).toEqual(["C:", "x", "y"]);
    expect(splitPath("/a//b/")).toEqual(["a", "b"]);
    expect(splitPath("")).toEqual([]);
  });
});
