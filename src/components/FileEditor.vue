<script setup lang="ts">
import { ref, watch, onMounted, onBeforeUnmount } from "vue";
import { basicSetup } from "codemirror";
import { EditorState, Compartment } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { indentUnit } from "@codemirror/language";
import { language } from "../lib/languages";
import { useFiles } from "../stores/files";
import { useUi } from "../stores/ui";
const files = useFiles(),
  ui = useUi();
const host = ref<HTMLElement>();
const states = new Map<string, EditorState>();
let view: EditorView | undefined;
let previous = "";
const theme = new Compartment();
const editorTheme = () =>
  EditorView.theme(
    {
      "&": {
        height: "100%",
        backgroundColor: "var(--canvas)",
        color: "var(--text)",
      },
      ".cm-scroller": {
        fontFamily: "Cascadia Code, Consolas, monospace",
        fontSize: "13px",
      },
      ".cm-gutters": {
        backgroundColor: "var(--surface)",
        color: "var(--muted)",
        border: "none",
      },
      ".cm-activeLine": { backgroundColor: "var(--hover)" },
      ".cm-activeLineGutter": { backgroundColor: "var(--hover)" },
      ".cm-cursor": { borderLeftColor: "var(--text)" },
    },
    { dark: ui.theme === "dark" },
  );
function activate() {
  if (!view) return;
  if (previous) states.set(previous, view.state);
  const tab = files.tabs.find((t) => t.path === files.active);
  if (!tab) return;
  const lang = language(tab.path);
  view.setState(
    states.get(tab.path) ||
      EditorState.create({
        doc: tab.content,
        extensions: [
          basicSetup,
          EditorState.lineSeparator.of(
            tab.content.includes("\r\n") ? "\r\n" : "\n",
          ),
          theme.of(editorTheme()),
          indentUnit.of(
            /\.(json|ya?ml|vue|html|css|md)$/.test(tab.path) ? "  " : "    ",
          ),
          ...(lang ? [lang] : []),
          EditorView.updateListener.of((update) => {
            if (update.docChanged) {
              const current = files.tabs.find((t) => t.path === files.active);
              if (current) current.content = update.state.sliceDoc();
            }
          }),
        ],
      }),
  );
  previous = tab.path;
}
onMounted(() => {
  view = new EditorView({ parent: host.value });
  activate();
});
watch(() => files.active, activate);
watch(
  () => files.location,
  () => {
    if (!view) return;
    const line = view.state.doc.line(
      Math.max(1, Math.min(files.location.line, view.state.doc.lines)),
    );
    view.dispatch({
      selection: { anchor: line.from },
      effects: EditorView.scrollIntoView(line.from, { y: "center" }),
    });
  },
  { flush: "post" },
);
watch(
  () => ui.theme,
  () => {
    view?.dispatch({ effects: theme.reconfigure(editorTheme()) });
  },
);
watch(
  () => files.tabs.map((t) => t.path),
  (paths) => {
    for (const key of states.keys())
      if (!paths.includes(key)) states.delete(key);
  },
);
onBeforeUnmount(() => view?.destroy());
</script>
<template><div ref="host" class="editor-host" /></template>
