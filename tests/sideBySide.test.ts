import { describe, it, expect } from "vitest";
import { parsePatch, fromTexts } from "../src/lib/sideBySide";
describe("Git patch alignment", () => {
  it("preserves lines starting with diff metadata prefixes", () => {
    const rows = parsePatch(
      "--- a/x\n+++ b/x\n@@ -7,3 +9,3 @@\n context\n---removed\n+++added\n next\n",
    );
    expect(rows[2].left?.text).toBe("--removed");
    expect(rows[2].right?.text).toBe("++added");
    expect(rows[2].left?.number).toBe(8);
    expect(rows[2].right?.number).toBe(10);
  });
  it("pads unequal deletion and insertion blocks", () => {
    const rows = parsePatch("@@ -1,2 +1 @@\n-a\n-b\n+c\n");
    expect(rows[2].left?.text).toBe("b");
    expect(rows[2].right).toBeUndefined();
  });
  it("keeps hunk boundaries and handles missing final newline", () => {
    const rows = parsePatch(
      "@@ -1 +1 @@\n-old\n+new\n\\ No newline at end of file\n@@ -10 +10 @@\n end",
    );
    expect(rows[3].left?.number).toBe(10);
    expect(rows[3].right?.text).toBe("end");
  });
  it("falls back to full-text diff", () => {
    const rows = fromTexts("a\nb\n", "a\nc\n");
    expect(rows[2].left?.text).toBe("b");
    expect(rows[2].right?.text).toBe("c");
  });
});
