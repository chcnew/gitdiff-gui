<script setup lang="ts">
import AppIcon from "./AppIcon.vue";
import { ref, onMounted, onBeforeUnmount, nextTick } from "vue";
import { Terminal } from "@xterm/xterm";
import { FitAddon } from "@xterm/addon-fit";
import "@xterm/xterm/css/xterm.css";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { useTerminals } from "../stores/terminals";
import { api } from "../lib/tauri";
import { useRepo } from "../stores/repo";
const configs = useTerminals();
const repo = useRepo();
const host = ref<HTMLElement>();
const tabs = ref<
  { id: string; name: string; directory: string; pinned: boolean }[]
>([]);
const active = ref("");
const instances = new Map<
  string,
  { term: Terminal; fit: FitAddon; node: HTMLDivElement }
>();
let observer: ResizeObserver;
let disposed = false;
const unlisten: UnlistenFn[] = [];
const pending = new Map<string, number[][]>();
async function add(
  directory = repo.project!.path,
  name?: string,
  pinned = false,
) {
  await repo.task(async () => {
    const id = await api.terminalCreate(directory);
    if (disposed) {
      await api.terminalClose(id);
      return;
    }
    const node = document.createElement("div");
    node.className = "terminal-instance";
    host.value!.appendChild(node);
    const term = new Terminal({
      fontFamily: "Cascadia Code, Consolas, monospace",
      fontSize: 13,
      theme: { background: "#11151b", foreground: "#d1d9e2" },
      cursorBlink: true,
      convertEol: false,
    });
    const fit = new FitAddon();
    term.loadAddon(fit);
    term.open(node);
    instances.set(id, { term, fit, node });
    tabs.value.push({
      id,
      name: name || `终端 ${tabs.value.length + 1}`,
      directory,
      pinned,
    });
    term.onData((data) =>
      api.terminalWrite(id, data).catch((e) => repo.notify(String(e), true)),
    );
    term.onResize(({ rows, cols }) =>
      api.terminalResize(id, rows, cols).catch(() => {}),
    );
    for (const chunk of pending.get(id) || [])
      term.write(new Uint8Array(chunk));
    pending.delete(id);
    await select(id);
  });
}
async function select(id: string) {
  active.value = id;
  instances.forEach(
    (instance, key) =>
      (instance.node.style.display = key === id ? "block" : "none"),
  );
  await nextTick();
  const instance = instances.get(id);
  instance?.fit.fit();
  instance?.term.focus();
}
async function close(id: string) {
  await api.terminalClose(id);
  instances.get(id)?.term.dispose();
  instances.get(id)?.node.remove();
  instances.delete(id);
  tabs.value = tabs.value.filter((t) => t.id !== id);
  persist();
  if (active.value === id && tabs.value.length) await select(tabs.value[0].id);
}
function persist() {
  configs.save(
    repo.project!.path,
    tabs.value
      .filter((t) => t.pinned)
      .map((t) => ({ name: t.name, directory: t.directory })),
  );
}
function pin() {
  const tab = tabs.value.find((t) => t.id === active.value);
  if (tab) {
    tab.pinned = !tab.pinned;
    persist();
  }
}
function move(direction: number) {
  const i = tabs.value.findIndex((t) => t.id === active.value),
    j = i + direction;
  if (i >= 0 && j >= 0 && j < tabs.value.length) {
    [tabs.value[i], tabs.value[j]] = [tabs.value[j], tabs.value[i]];
    persist();
  }
}
function custom() {
  const dir = prompt("终端启动目录", repo.project!.path);
  if (dir?.trim()) void add(dir.trim());
}
function rename(id: string) {
  const tab = tabs.value.find((t) => t.id === id)!;
  const name = prompt("终端名称", tab.name);
  if (name?.trim()) {
    tab.name = name.trim();
    persist();
  }
}
onMounted(async () => {
  unlisten.push(
    await listen<{ id: string; data: number[] }>("terminal-data", (e) => {
      const instance = instances.get(e.payload.id);
      if (instance) instance.term.write(new Uint8Array(e.payload.data));
      else {
        const list = pending.get(e.payload.id) || [];
        list.push(e.payload.data);
        pending.set(e.payload.id, list);
      }
    }),
  );
  unlisten.push(
    await listen<string>("terminal-exit", (e) =>
      instances.get(e.payload)?.term.write("\r\n[进程已退出]\r\n"),
    ),
  );
  if (disposed) {
    unlisten.forEach((fn) => fn());
    return;
  }
  observer = new ResizeObserver(() => instances.get(active.value)?.fit.fit());
  observer.observe(host.value!);
  const saved = configs.pinned[repo.project!.path] || [];
  if (saved.length) {
    for (const item of saved) await add(item.directory, item.name, true);
  } else await add();
});
onBeforeUnmount(() => {
  disposed = true;
  observer?.disconnect();
  unlisten.forEach((fn) => fn());
  instances.forEach((v, id) => {
    v.term.dispose();
    void api.terminalClose(id);
  });
});
</script>
<template>
  <section class="terminal-panel">
    <div class="panel-toolbar">
      <span class="section-label">终端</span>
      <div
        v-for="tab in tabs"
        :key="tab.id"
        class="terminal-tab"
        :class="{ active: active === tab.id }"
      >
        <button
          @click="select(tab.id)"
          @dblclick="rename(tab.id)"
          :aria-pressed="active === tab.id"
        >
          <AppIcon v-if="tab.pinned" name="pin" :size="12" />{{
            tab.name
          }}</button
        ><button
          @click="close(tab.id)"
          :aria-label="`关闭${tab.name}`"
          :title="`关闭${tab.name}`"
        >
          <AppIcon name="close" :size="12" />
        </button>
      </div>
      <button @click="add()" title="新建终端">
        <AppIcon name="plus" :size="14" />新建</button
      ><button @click="pin" title="固定或取消固定当前终端">
        <AppIcon name="pin" :size="14" />固定</button
      ><button @click="move(-1)" title="向左移动" aria-label="向左移动终端">
        <AppIcon
          name="arrow"
          :size="14"
          style="transform: rotate(180deg)"
        /></button
      ><button @click="move(1)" title="向右移动" aria-label="向右移动终端">
        <AppIcon name="arrow" :size="14" /></button
      ><button @click="custom" title="指定启动目录">
        <AppIcon name="folder" :size="14" />目录
      </button>
      <div class="spacer" />
      <small>双击标签重命名</small>
    </div>
    <div ref="host" class="terminal-host" />
  </section>
</template>
