import { describe, expect, it } from "vitest";
import { join, resolve } from "../src";
import { fromCwd } from "../src/utils";

describe("fromCwd", () => {
  it("joins the segments to the working directory", () => {
    expect(fromCwd("a", "b/c")).toBe(join(resolve(), "a/b/c"));
    expect(fromCwd("..", "x")).toBe(join(resolve(), "../x"));
    expect(fromCwd()).toBe(resolve());
  });
});
