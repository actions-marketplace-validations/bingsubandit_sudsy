import { describe, expect, test } from "vitest";
import { withFilename } from "../src";

describe("withFilename", () => {
  test("replaces the last path segment with the encoded name", () => {
    expect(withFilename("/a/b.txt", "c d.txt")).toBe("/a/c%20d.txt");
    expect(withFilename("https://x.dev/a/b?q=1#h", "n/m")).toBe("https://x.dev/a/n%2Fm?q=1#h");
  });
});
