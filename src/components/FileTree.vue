<script setup lang="ts">
import AppIcon from "./AppIcon.vue";
import { ref, onMounted, watch } from "vue";
import { api } from "../lib/tauri";
import { useRepo } from "../stores/repo";
import type { Entry } from "../lib/types";
import FileMenu from "./FileMenu.vue";
defineOptions({ name: "FileTree" });
const props = withDefaults(
  defineProps<{ path?: string; depth?: number; revision: number }>(),
  { path: "", depth: 0 },
);
const emit = defineEmits<{ open: [path: string] }>();
const repo = useRepo();
const entries = ref<Entry[]>([]),
  expanded = ref<string[]>([]);
async function load() {
  await repo.task(
    async () =>
      (entries.value = await api.listFiles(repo.project!.path, props.path)),
  );
}
onMounted(load);
watch(() => props.revision, load);
const menu = ref<{ x: number; y: number; path: string; isDir: boolean }>();
function context(event: MouseEvent, entry: Entry) {
  menu.value = {
    x: event.clientX,
    y: event.clientY,
    path: entry.path,
    isDir: entry.isDir,
  };
}
function toggle(path: string) {
  expanded.value = expanded.value.includes(path)
    ? expanded.value.filter((p) => p !== path)
    : [...expanded.value, path];
}
</script>
<template>
  <div v-for="entry in entries" :key="entry.path">
    <button
      class="tree-row"
      :aria-expanded="entry.isDir ? expanded.includes(entry.path) : undefined"
      :style="{ paddingLeft: 12 + depth * 14 + 'px' }"
      @click="entry.isDir ? toggle(entry.path) : emit('open', entry.path)"
      @contextmenu.prevent="context($event, entry)"
    >
      <AppIcon
        class="file-icon"
        :name="entry.isDir ? 'folder' : 'file'"
        :size="15"
      />
      <span
        :class="{
          muted: ['node_modules', 'target', 'dist'].includes(entry.name),
        }"
        >{{ entry.name }}</span
      ></button
    ><FileTree
      v-if="entry.isDir && expanded.includes(entry.path)"
      :path="entry.path"
      :depth="depth + 1"
      :revision="revision"
      @open="emit('open', $event)"
    />
  </div>
  <Teleport to="body"
    ><FileMenu
      v-if="menu"
      v-bind="menu"
      @close="menu = undefined"
      @refresh="load"
  /></Teleport>
</template>
