import { defineStore } from "pinia";
import { ref } from "vue";
import { api } from "../lib/tauri";
import type { FileChange, DiffSides } from "../lib/types";
export const useChanges = defineStore("changes", () => {
  const rows = ref<FileChange[]>([]);
  const selected = ref<FileChange>();
  const diff = ref<DiffSides>();
  const loading = ref(false);
  let request = 0;
  let refreshEpoch = 0;
  const cache = new Map<string, DiffSides>();
  async function refresh(root: string) {
    const epoch = refreshEpoch;
    const result = await api.gitStatus(root);
    if (epoch !== refreshEpoch) return;
    rows.value = result;
    cache.clear();
  }
  async function select(
    root: string,
    file: FileChange,
    compact: boolean,
    commit?: string,
  ) {
    selected.value = file;
    const id = ++request;
    diff.value = undefined;
    const timer = setTimeout(() => {
      if (id === request) loading.value = true;
    }, 80);
    try {
      const key = JSON.stringify([root, file, compact, commit]);
      let result = cache.get(key);
      if (!result) {
        result = await api.gitDiff(root, file, compact, commit);
        cache.set(key, result);
        if (cache.size > 24) cache.delete(cache.keys().next().value!);
      }
      if (id === request) diff.value = result;
    } finally {
      clearTimeout(timer);
      if (id === request) loading.value = false;
    }
  }
  function reset() {
    refreshEpoch++;
    request++;
    rows.value = [];
    selected.value = undefined;
    diff.value = undefined;
    loading.value = false;
    cache.clear();
  }
  return { rows, selected, diff, loading, refresh, select, reset };
});
