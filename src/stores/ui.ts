import { defineStore } from "pinia";
import { ref, watch } from "vue";
export const useUi = defineStore("ui", () => {
  const theme = ref(
    localStorage.getItem("gitdiff.theme") ||
      (matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light"),
  );
  const terminal = ref(false);
  const mode = ref<"split" | "unified">(
    (localStorage.getItem("gitdiff.diffMode") as "split" | "unified") ||
      "split",
  );
  watch(
    theme,
    (v) => {
      document.documentElement.dataset.theme = v;
      localStorage.setItem("gitdiff.theme", v);
    },
    { immediate: true },
  );
  watch(mode, (v) => localStorage.setItem("gitdiff.diffMode", v));
  return { theme, terminal, mode };
});
