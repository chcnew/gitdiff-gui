import { describe, it, expect } from "vitest";
import { highlightRows, escapeHtml } from "../src/lib/diffHighlight";
import { parsePatch } from "../src/lib/sideBySide";
describe("safe syntax highlighting", () => {
  it("escapes HTML and quote characters", () =>
    expect(escapeHtml("<script>\"&'")).toBe("&lt;script&gt;&quot;&amp;&#39;"));
  it("highlights Java and Python", () => {
    for (const [file, text] of [
      ["x.java", "public class Main {}"],
      ["x.py", "def main(): pass"],
    ]) {
      const result = highlightRows(
        parsePatch(`@@ -0,0 +1 @@\n+${text}\n`),
        file,
      );
      expect(result.right[1]).toContain("tok-keyword");
    }
  });
  it("does not share multiline comment state between sides", () => {
    const result = highlightRows(
      parsePatch("@@ -1 +1 @@\n-/* comment\n+const x = 3;\n"),
      "x.ts",
    );
    expect(result.left[1]).toContain("tok-comment");
    expect(result.right[1]).toContain("tok-keyword");
  });
  it("resets parsing across hunk gaps", () => {
    const result = highlightRows(
      parsePatch("@@ -1 +1 @@\n /* comment\n@@ -20 +20 @@\n const x = 1;\n"),
      "x.ts",
    );
    expect(result.right[3]).toContain("tok-keyword");
  });
  it("uses escaped text for unknown languages", () => {
    const result = highlightRows(
      parsePatch('@@ -0,0 +1 @@\n+<img onerror="bad">\n'),
      "x.unknown",
    );
    expect(result.right[1]).toBe("&lt;img onerror=&quot;bad&quot;&gt;");
  });
});
