import { describe, expect, it } from "vitest";
import { cwdName } from "../src/utils";

describe("cwdName", () => {
  it("is the last segment of the working directory", () => {
    const cwd = process.cwd().replace(/\\/g, "/");
    expect(cwdName()).toBe(cwd.slice(cwd.lastIndexOf("/") + 1));
  });
});
