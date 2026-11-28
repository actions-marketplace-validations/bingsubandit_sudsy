import { describe, expect, it } from "vitest";
import { join, resolve } from "../src";
import { toDisplayPath } from "../src/utils";

describe("toDisplayPath", () => {
  it("is relative inside the working directory and absolute outside", () => {
    expect(toDisplayPath(join(resolve(), "a/b.ts"))).toBe("a/b.ts");
    expect(toDisplayPath("a/b.ts")).toBe("a/b.ts");
    expect(toDisplayPath("/etc/hosts")).toBe("/etc/hosts");
  });
});
