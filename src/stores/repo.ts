import { defineStore } from "pinia";
import { ref } from "vue";
import { api, desktop } from "../lib/tauri";
import type { Project } from "../lib/types";
export const useRepo = defineStore("repo", () => {
  const project = ref<Project>();
  const recent = ref<Project[]>([]);
  const gitAvailable = ref(false);
  const toast = ref("");
  const busy = ref(false);
  let pendingTasks = 0;
  const logs = ref<{ time: string; message: string; error: boolean }[]>([]);
  function notify(message: string, error = false) {
    toast.value = message;
    logs.value.unshift({
      time: new Date().toLocaleTimeString(),
      message,
      error,
    });
    logs.value = logs.value.slice(0, 200);
  }
  async function task<T>(fn: () => Promise<T>): Promise<T | undefined> {
    pendingTasks++;
    busy.value = true;
    try {
      return await fn();
    } catch (e) {
      notify(String(e), true);
    } finally {
      pendingTasks--;
      busy.value = pendingTasks > 0;
    }
  }
  async function init() {
    if (!desktop) return;
    await task(async () => {
      gitAvailable.value = await api.gitAvailable();
      recent.value = await api.recentProjects();
    });
  }
  async function open(path: string) {
    return task(async () => {
      const next = await api.openProject(path);
      recent.value = await api.recentProjects();
      return next;
    });
  }
  return {
    project,
    recent,
    gitAvailable,
    toast,
    busy,
    logs,
    notify,
    task,
    init,
    open,
  };
});
