<script setup lang="ts">
withDefaults(defineProps<{ name: string; size?: number }>(), { size: 18 });
const paths: Record<string, string> = {
  branch:
    "M6 7v8a3 3 0 0 0 3 3h7 M18 6v5a4 4 0 0 1-4 4H6 M8 5a2 2 0 1 1-4 0 2 2 0 0 1 4 0 M20 4a2 2 0 1 1-4 0 2 2 0 0 1 4 0 M20 18a2 2 0 1 1-4 0 2 2 0 0 1 4 0",
  folder:
    "M3 7V5a1 1 0 0 1 1-1h5l2 3h9a1 1 0 0 1 1 1v11a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V7Z",
  file: "M14 3H5v18h14V8l-5-5Z M14 3v6h5 M8 13h8 M8 17h5",
  search: "M21 21l-5-5 M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0",
  history: "M3 11a9 9 0 1 1 2 7 M3 4v7h7 M12 7v5l3 2",
  terminal: "M4 5h16v14H4V5Z M7 9l3 3-3 3 M13 15h4",
  refresh:
    "M20 7a9 9 0 0 0-15-2L2 8 M2 3v5h5 M4 17a9 9 0 0 0 15 2l3-3 M17 16h5v5",
  down: "M12 3v16 M6 13l6 6 6-6",
  up: "M12 21V5 M6 11l6-6 6 6",
  plus: "M12 5v14 M5 12h14",
  minus: "M5 12h14",
  check: "M5 12l4 4L19 6",
  close: "M6 6l12 12 M6 18L18 6",
  undo: "M9 5 3 11l6 6 M3 11h11a6 6 0 0 1 6 6",
  sun: "M12 2v2 M12 20v2 M2 12h2 M20 12h2 M5 5l1.5 1.5 M17.5 17.5l1.5 1.5 M5 19l1.5-1.5 M17.5 6.5l1.5-1.5 M16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0",
  moon: "M20 14a8 8 0 0 1-10-10 9 9 0 1 0 10 10Z",
  arrow: "M5 12h14 M13 6l6 6-6 6",
  chevron: "M9 5l7 7-7 7",
  log: "M8 6h12 M8 12h12 M8 18h12 M3 6h1 M3 12h1 M3 18h1",
  shield: "M12 3l8 3v6c0 5-8 9-8 9s-8-4-8-9V6l8-3Z M8 12l3 3 5-6",
  code: "M8 7l-5 5 5 5 M16 7l5 5-5 5 M14 4l-4 16",
  edit: "m15 4 5 5 M4 20l5-1L21 7l-5-5L4 14v6Z",
  pin: "m8 3 8 0-1 6 4 4v2H5v-2l4-4-1-6Z M12 15v7",
  split: "M3 4h18v16H3V4Z M12 4v16",
  list: "M8 6h13 M8 12h13 M8 18h13 M3 6h1 M3 12h1 M3 18h1",
  lock: "M6 10h12v11H6V10Z M8 10V6a4 4 0 0 1 8 0v4",
};
</script>
<template>
  <svg
    :width="size"
    :height="size"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.65"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
    class="app-icon"
  >
    <path :d="paths[name] || paths.file" />
  </svg>
</template>
