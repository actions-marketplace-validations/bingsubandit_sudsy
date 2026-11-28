import { describe, expect, it } from "vitest";
import { join, resolve } from "../src";
import { isInsideCwd } from "../src/utils";

describe("isInsideCwd", () => {
  it("tells paths under the working directory from others", () => {
    expect(isInsideCwd("src/a.ts")).toBe(true);
    expect(isInsideCwd(join(resolve(), "a/b"))).toBe(true);
    expect(isInsideCwd(resolve())).toBe(true);
    expect(isInsideCwd("../outside")).toBe(false);
    expect(isInsideCwd("/")).toBe(false);
  });
});
