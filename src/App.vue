<script setup lang="ts">
import AppIcon from "./components/AppIcon.vue";
import { onMounted, onBeforeUnmount, defineAsyncComponent } from "vue";
import { open, confirm as confirmDialog } from "@tauri-apps/plugin-dialog";
import { getCurrentWindow } from "@tauri-apps/api/window";
import WelcomeView from "./views/WelcomeView.vue";
const WorkspaceView = defineAsyncComponent(
  () => import("./views/WorkspaceView.vue"),
);
import { useRepo } from "./stores/repo";
import { useFiles } from "./stores/files";
import { useChanges } from "./stores/changes";
import { useUi } from "./stores/ui";
import { api, desktop } from "./lib/tauri";
const repo = useRepo(),
  files = useFiles(),
  changes = useChanges(),
  ui = useUi();
let closeListener: (() => void) | undefined;
async function canLeave() {
  if (!files.dirty()) return true;
  const message = "项目中有未保存的文件。丢弃这些修改并继续？";
  return desktop
    ? confirmDialog(message, {
        title: "未保存的修改",
        kind: "warning",
        okLabel: "丢弃修改并继续",
        cancelLabel: "取消",
      })
    : window.confirm(message);
}
async function openPath(path: string) {
  if (!(await canLeave())) return;
  const next = await repo.open(path);
  if (next) {
    files.reset();
    changes.reset();
    ui.terminal = false;
    repo.project = next;
  }
}
async function choose() {
  await repo.task(async () => {
    const path = await open({
      directory: true,
      multiple: false,
      title: "打开 Git 仓库或文件夹",
    });
    if (typeof path === "string") await openPath(path);
  });
}
async function closeProject() {
  if (!(await canLeave())) return;
  await repo.task(async () => {
    await api.closeProject();
    repo.project = undefined;
    files.reset();
    changes.reset();
  });
}
function keydown(e: KeyboardEvent) {
  if (e.ctrlKey && e.key.toLowerCase() === "o") {
    e.preventDefault();
    void choose();
  }
}
function beforeUnload(e: BeforeUnloadEvent) {
  if (!desktop && files.dirty()) {
    e.preventDefault();
    e.returnValue = "";
  }
}
onMounted(async () => {
  document.addEventListener("keydown", keydown);
  window.addEventListener("beforeunload", beforeUnload);
  if (desktop) {
    let closing = false;
    try {
      closeListener = await getCurrentWindow().onCloseRequested(
        async (event) => {
          if (closing) {
            event.preventDefault();
            return;
          }
          closing = true;
          try {
            if (!(await canLeave())) {
              event.preventDefault();
              closing = false;
            }
          } catch (error) {
            event.preventDefault();
            closing = false;
            repo.notify(`关闭窗口失败：${String(error)}`, true);
          }
        },
      );
    } catch (error) {
      repo.notify(`无法注册窗口关闭事件：${String(error)}`, true);
    }
  }
  await repo.init();
});
onBeforeUnmount(() => {
  closeListener?.();
  document.removeEventListener("keydown", keydown);
  window.removeEventListener("beforeunload", beforeUnload);
});
</script>
<template>
  <div class="app-shell">
    <header class="app-header">
      <div class="wordmark">
        <span class="brand-symbol"><AppIcon name="branch" :size="21" /></span
        >GitDiff<span class="header-caption">{{
          repo.project ? "项目工作区" : "本地代码工作台"
        }}</span>
      </div>
      <div class="spacer" />
      <span class="local-badge"><span class="status-dot" />本地运行</span
      ><button v-if="repo.project" :disabled="repo.busy" @click="choose">
        <AppIcon name="folder" :size="16" />打开项目</button
      ><button v-if="repo.project" @click="closeProject">关闭项目</button
      ><button
        class="theme-toggle"
        title="切换主题"
        :aria-label="ui.theme === 'dark' ? '切换浅色主题' : '切换深色主题'"
        @click="ui.theme = ui.theme === 'dark' ? 'light' : 'dark'"
      >
        <AppIcon
          :name="ui.theme === 'dark' ? 'sun' : 'moon'"
          :size="17"
        /><span>{{ ui.theme === "dark" ? "浅色" : "深色" }}</span>
      </button>
    </header>
    <WorkspaceView v-if="repo.project" :key="repo.project.path" /><WelcomeView
      v-else
      @open="choose"
      @recent="openPath"
    />
    <div v-if="repo.toast" class="toast" role="status">
      <AppIcon name="log" /><span>{{ repo.toast }}</span
      ><button @click="repo.toast = ''" aria-label="关闭提示">
        <AppIcon name="close" :size="16" />
      </button>
    </div>
    <div v-if="desktop && !repo.gitAvailable" class="git-warning">
      未检测到版本管理工具，仍可打开普通文件夹。请安装 Git 并加入系统路径。
    </div>
  </div>
</template>
