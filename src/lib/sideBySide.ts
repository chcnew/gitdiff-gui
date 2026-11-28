import { diffLines } from "diff";
export interface SideLine {
  number: number;
  text: string;
  kind: "context" | "add" | "delete";
}
export interface DiffRow {
  left?: SideLine;
  right?: SideLine;
  header?: string;
}
export function parsePatch(patch: string): DiffRow[] {
  const rows: DiffRow[] = [];
  let left = 0,
    right = 0,
    active = false;
  let removed: SideLine[] = [],
    added: SideLine[] = [];
  function flush() {
    for (let i = 0; i < Math.max(removed.length, added.length); i++)
      rows.push({ left: removed[i], right: added[i] });
    removed = [];
    added = [];
  }
  for (const line of patch.split("\n")) {
    const hunk = /^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/.exec(line);
    if (hunk) {
      flush();
      left = +hunk[1];
      right = +hunk[2];
      active = true;
      rows.push({ header: line });
      continue;
    }
    if (!active) continue;
    if (line.startsWith("-")) {
      removed.push({ number: left++, text: line.slice(1), kind: "delete" });
    } else if (line.startsWith("+")) {
      added.push({ number: right++, text: line.slice(1), kind: "add" });
    } else if (line.startsWith(" ")) {
      flush();
      rows.push({
        left: { number: left++, text: line.slice(1), kind: "context" },
        right: { number: right++, text: line.slice(1), kind: "context" },
      });
    } else if (line.startsWith("diff --git")) {
      flush();
      active = false;
    }
  }
  flush();
  return rows.slice(0, 20_000);
}
export function fromTexts(left: string, right: string): DiffRow[] {
  let patch = "@@ -1 +1 @@\n";
  for (const part of diffLines(left, right)) {
    const prefix = part.added ? "+" : part.removed ? "-" : " ";
    const lines = part.value.split("\n");
    if (lines.at(-1) === "") lines.pop();
    patch += lines.map((s) => prefix + s + "\n").join("");
  }
  return parsePatch(patch);
}
