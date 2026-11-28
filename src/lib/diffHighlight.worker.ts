import { highlightRows } from "./diffHighlight";
self.onmessage = (event) =>
  self.postMessage(highlightRows(event.data.rows, event.data.path));
