<script setup lang="ts">
import AppIcon from "./AppIcon.vue";
import { computed, ref, watch, onBeforeUnmount } from "vue";
import { parsePatch } from "../lib/sideBySide";
import { escapeHtml } from "../lib/diffHighlight";
import { useUi } from "../stores/ui";
import type { DiffSides } from "../lib/types";
const props = defineProps<{
  diff?: DiffSides;
  path: string;
  loading: boolean;
}>();
const ui = useUi();
const viewport = ref<HTMLElement>();
const top = ref(0);
const height = ref(600);
const highlighted = ref<{ left: string[]; right: string[] }>();
let worker: Worker | undefined;
let observer: ResizeObserver | undefined;
const rows = computed(() => parsePatch(props.diff?.patch || ""));
const start = computed(() => Math.max(0, Math.floor(top.value / 20) - 50));
const visible = computed(() =>
  rows.value.slice(
    start.value,
    start.value + Math.ceil(height.value / 20) + 100,
  ),
);
watch(
  () => [props.diff, props.path],
  () => {
    worker?.terminate();
    highlighted.value = undefined;
    top.value = 0;
    if (viewport.value) viewport.value.scrollTop = 0;
    if (!rows.value.length) return;
    worker = new Worker(
      new URL("../lib/diffHighlight.worker.ts", import.meta.url),
      { type: "module" },
    );
    worker.onmessage = (e) => (highlighted.value = e.data);
    worker.postMessage({ rows: rows.value, path: props.path });
  },
  { immediate: true },
);
watch(viewport, (el) => {
  observer?.disconnect();
  if (el) {
    observer = new ResizeObserver(() => (height.value = el.clientHeight));
    observer.observe(el);
  }
});
onBeforeUnmount(() => {
  worker?.terminate();
  observer?.disconnect();
});
function navigate(direction: number) {
  const positions = rows.value.flatMap((r, i) => (r.header ? [i] : []));
  const current = Math.floor(top.value / 20);
  const target =
    direction > 0
      ? positions.find((i) => i > current + 1)
      : positions.reverse().find((i) => i < current);
  if (target !== undefined && viewport.value)
    viewport.value.scrollTop = target * 20;
}
</script>
<template>
  <div class="diff-view">
    <div class="panel-toolbar">
      <AppIcon name="file" :size="15" class="diff-path-icon" /><span
        class="mono"
        >{{ path || "差异预览" }}</span
      >
      <div class="spacer" />
      <button
        @click="navigate(-1)"
        title="上一个差异块"
        :disabled="!diff?.patch"
        aria-label="上一个差异块"
      >
        <AppIcon name="up" :size="14" /></button
      ><button
        @click="navigate(1)"
        title="下一个差异块"
        :disabled="!diff?.patch"
        aria-label="下一个差异块"
      >
        <AppIcon name="down" :size="14" /></button
      ><span class="toolbar-divider" /><button
        :class="{ active: ui.mode === 'split' }"
        @click="ui.mode = 'split'"
      >
        <AppIcon name="split" :size="14" />并排对比</button
      ><button
        :class="{ active: ui.mode === 'unified' }"
        @click="ui.mode = 'unified'"
      >
        <AppIcon name="list" :size="14" />行内对比</button
      ><slot />
    </div>
    <div v-if="loading" class="empty">正在读取差异…</div>
    <div v-else-if="diff?.binary" class="empty">二进制文件无法显示文本差异</div>
    <div v-else-if="!diff?.patch" class="empty">
      <div class="empty-illustration"><AppIcon name="split" :size="30" /></div>
      <strong>{{ path ? "没有可显示的文本差异" : "让改动一目了然" }}</strong>
      <p>
        {{
          path
            ? "此文件与对比版本一致，或没有可显示的文本内容。"
            : "从左侧选择一个变更文件，即可并排审阅修改前后的代码。"
        }}
      </p>
      <small v-if="!path">选择变更 · 审阅差异 · 准备提交</small>
    </div>
    <pre
      v-else-if="ui.mode === 'unified'"
      class="unified"
    ><div v-for="(line,i) in diff.patch.split('\n').slice(0,2500)" :key="i" :class="{added:line.startsWith('+'),deleted:line.startsWith('-'),hunk:line.startsWith('@@')}">{{line}}</div></pre>
    <template v-else
      ><div class="diff-labels"><span>原始版本</span><span>修改后</span></div>
      <div
        ref="viewport"
        class="diff-scroll"
        @scroll="top = ($event.target as HTMLElement).scrollTop"
      >
        <div
          :style="{
            height: rows.length * 20 + 'px',
            position: 'relative',
            minWidth: '100%',
          }"
        >
          <div
            :style="{ transform: `translateY(${start * 20}px)` }"
            class="diff-lines"
          >
            <div
              v-for="(row, offset) in visible"
              :key="start + offset"
              class="diff-row"
            >
              <div v-if="row.header" class="hunk">{{ row.header }}</div>
              <template v-else
                ><div
                  v-for="side in ['left', 'right'] as const"
                  :key="side"
                  class="diff-cell"
                  :class="row[side]?.kind"
                >
                  <span class="line-number">{{ row[side]?.number }}</span
                  ><code
                    v-html="
                      highlighted?.[side][start + offset] ??
                      escapeHtml(row[side]?.text || '')
                    "
                  /></div
              ></template>
            </div>
          </div>
        </div>
      </div>
      <small v-if="rows.length >= 20000" class="limit-note"
        >显示上限为 20,000 行</small
      ></template
    >
  </div>
</template>
