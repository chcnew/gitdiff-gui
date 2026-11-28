import { highlightTree, classHighlighter } from "@lezer/highlight";
import { language } from "./languages";
import type { DiffRow } from "./sideBySide";
export function escapeHtml(text: string) {
  return text.replace(
    /[&<>"']/g,
    (c) =>
      ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[
        c
      ]!,
  );
}
export function highlightRows(rows: DiffRow[], path: string) {
  const lang = language(path);
  const result: { left: string[]; right: string[] } = { left: [], right: [] };
  for (const side of ["left", "right"] as const) {
    let budget = 500_000;
    let segment: { index: number; text: string }[] = [];
    let previous = -1;
    function flush() {
      if (!segment.length) return;
      const text = segment.map((s) => s.text).join("\n");
      let html = "";
      let pos = 0;
      if (lang && text.length <= budget) {
        highlightTree(
          lang.language.parser.parse(text),
          classHighlighter,
          (from, to, classes) => {
            html +=
              escapeHtml(text.slice(pos, from)) +
              text
                .slice(from, to)
                .split("\n")
                .map(
                  (line) =>
                    `<span class="${classes}">${escapeHtml(line)}</span>`,
                )
                .join("\n");
            pos = to;
          },
        );
        budget -= text.length;
      }
      html += escapeHtml(text.slice(pos));
      const lines = html.split("\n");
      segment.forEach((s, i) => (result[side][s.index] = lines[i]));
      segment = [];
    }
    rows.forEach((row, index) => {
      const line = row[side];
      result[side][index] = "";
      if (!line) return;
      if (line.number !== previous + 1) flush();
      segment.push({ index, text: line.text });
      previous = line.number;
    });
    flush();
  }
  return result;
}
