<script setup lang="ts">
import { api } from "../lib/tauri";
import { useRepo } from "../stores/repo";
const props = defineProps<{
  x: number;
  y: number;
  path: string;
  isDir: boolean;
}>();
const emit = defineEmits<{ close: []; refresh: [] }>();
const repo = useRepo();
const innerWidth = window.innerWidth,
  innerHeight = window.innerHeight;
async function run(action: "copy" | "paste" | "reveal" | "path") {
  emit("close");
  await repo.task(async () => {
    const root = repo.project!.path;
    if (action === "copy") await api.copyFile(root, props.path);
    else if (action === "paste") {
      await api.pasteFiles(
        root,
        props.isDir ? props.path : props.path.split("/").slice(0, -1).join("/"),
      );
      emit("refresh");
    } else if (action === "reveal") await api.reveal(root, props.path);
    else await navigator.clipboard.writeText(props.path);
  });
}
</script>
<template>
  <div
    class="menu-backdrop"
    @click="emit('close')"
    @contextmenu.prevent="emit('close')"
  >
    <div
      class="file-menu"
      :style="{
        left: Math.min(x, innerWidth - 190) + 'px',
        top: Math.min(y, innerHeight - 165) + 'px',
      }"
      @click.stop
    >
      <button @click="run('reveal')">在资源管理器中显示</button
      ><button @click="run('copy')">复制文件</button
      ><button @click="run('paste')">粘贴文件到此目录</button
      ><button @click="run('path')">复制相对路径</button>
    </div>
  </div>
</template>
