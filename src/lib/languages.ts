import { javascript } from "@codemirror/lang-javascript";
import { json } from "@codemirror/lang-json";
import { python } from "@codemirror/lang-python";
import { java } from "@codemirror/lang-java";
import { rust } from "@codemirror/lang-rust";
import { css } from "@codemirror/lang-css";
import { html } from "@codemirror/lang-html";
import { markdown } from "@codemirror/lang-markdown";
import { vue } from "@codemirror/lang-vue";
import { yaml } from "@codemirror/lang-yaml";
export function language(path: string) {
  const ext = path.split(".").pop()?.toLowerCase();
  switch (ext) {
    case "vue":
      return vue();
    case "js":
    case "jsx":
    case "mjs":
    case "ts":
    case "tsx":
      return javascript({
        typescript: ext === "ts" || ext === "tsx",
        jsx: ext === "jsx" || ext === "tsx",
      });
    case "json":
      return json();
    case "py":
      return python();
    case "java":
      return java();
    case "rs":
      return rust();
    case "css":
    case "scss":
    case "less":
      return css();
    case "html":
    case "xml":
    case "svg":
      return html();
    case "md":
      return markdown();
    case "yaml":
    case "yml":
      return yaml();
    default:
      return undefined;
  }
}
