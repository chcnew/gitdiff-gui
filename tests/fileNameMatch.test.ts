import { it, expect } from "vitest";
import { matchFiles } from "../src/lib/fileNameMatch";
it("ranks basename hits first and supports multiword and fuzzy matching", () => {
  const paths = [
    "src/app/main.ts",
    "src/main/app.vue",
    "src/components/TerminalPanel.vue",
  ];
  expect(matchFiles(paths, "app")[0]).toBe("src/main/app.vue");
  expect(matchFiles(paths, "src term")).toEqual([
    "src/components/TerminalPanel.vue",
  ]);
  expect(matchFiles(paths, "trmpnl")).toEqual([
    "src/components/TerminalPanel.vue",
  ]);
});
