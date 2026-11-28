import { defineStore } from "pinia";
import { ref } from "vue";
import { api } from "../lib/tauri";
export interface FileTab {
  path: string;
  content: string;
  original: string;
}
export const useFiles = defineStore("files", () => {
  const tabs = ref<FileTab[]>([]);
  const active = ref("");
  let epoch = 0;
  const location = ref({ line: 1, request: 0 });
  async function open(root: string, path: string, line = 1) {
    const currentEpoch = epoch;
    if (!tabs.value.some((t) => t.path === path)) {
      const content = await api.readFile(root, path);
      if (currentEpoch !== epoch) return;
      if (!tabs.value.some((t) => t.path === path))
        tabs.value.push({ path, content, original: content });
    }
    active.value = path;
    location.value = { line, request: location.value.request + 1 };
  }
  async function save(root: string) {
    const tab = tabs.value.find((t) => t.path === active.value);
    if (tab) {
      const snapshot = tab.content;
      await api.writeFile(root, tab.path, snapshot);
      tab.original = snapshot;
    }
  }
  function dirty() {
    return tabs.value.some((t) => t.content !== t.original);
  }
  function reset() {
    epoch++;
    tabs.value = [];
    active.value = "";
  }
  return { tabs, active, location, open, save, dirty, reset };
});
