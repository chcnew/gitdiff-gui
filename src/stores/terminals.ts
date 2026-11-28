import { defineStore } from "pinia";
import { ref } from "vue";
export interface TerminalConfig {
  name: string;
  directory: string;
}
export const useTerminals = defineStore("terminals", () => {
  const pinned = ref<Record<string, TerminalConfig[]>>(
    (() => {
      try {
        return JSON.parse(
          localStorage.getItem("gitdiff.pinnedTerminals") || "{}",
        );
      } catch {
        return {};
      }
    })(),
  );
  function save(root: string, items: TerminalConfig[]) {
    pinned.value[root] = items;
    localStorage.setItem(
      "gitdiff.pinnedTerminals",
      JSON.stringify(pinned.value),
    );
  }
  return { pinned, save };
});
