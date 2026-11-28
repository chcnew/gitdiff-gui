<script setup lang="ts">
import AppIcon from "../components/AppIcon.vue";
import { ref, computed, watch, onMounted, onBeforeUnmount } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { api } from "../lib/tauri";
import type {
  Branch,
  CommitInfo,
  FileChange,
  SearchResult,
} from "../lib/types";
import { useRepo } from "../stores/repo";
import { useChanges } from "../stores/changes";
import { useFiles } from "../stores/files";
import { useUi } from "../stores/ui";
import { matchFiles } from "../lib/fileNameMatch";
import FileTree from "../components/FileTree.vue";
import FileDiffView from "../components/FileDiffView.vue";
import FileEditor from "../components/FileEditor.vue";
import TerminalPanel from "../components/TerminalPanel.vue";
const repo = useRepo(),
  changes = useChanges(),
  files = useFiles(),
  ui = useUi();
function statusLabel(status: string) {
  return (
    (
      {
        M: "修改",
        A: "新增",
        D: "删除",
        R: "更名",
        C: "复制",
        U: "冲突",
        "?": "新增",
      } as Record<string, string>
    )[status] || "变更"
  );
}
const labels: Record<string, string> = {
  changes: "源代码管理",
  files: "文件浏览器",
  search: "搜索",
  history: "提交历史",
  logs: "操作日志",
};
const root = repo.project!.path;
const terminalStarted = ref(false);
watch(
  () => ui.terminal,
  (value) => {
    if (value) terminalStarted.value = true;
  },
  { immediate: true },
);
const isGit = repo.project!.isGit;
const section = ref(isGit ? "changes" : "files");
const center = ref<"diff" | "editor">("diff");
const revision = ref(0);
const message = ref("");
const branches = ref<Branch[]>([]),
  history = ref<CommitInfo[]>([]),
  commitFiles = ref<FileChange[]>([]),
  commit = ref("");
const selectedCommit = ref<string>();
const query = ref("");
const searchMode = ref<"name" | "text">("name");
const index = ref<string[]>([]);
const results = ref<SearchResult>();
const searching = ref(false);
let sequence = 0;
let searchTimer: ReturnType<typeof setTimeout>;
let refreshTimer: ReturnType<typeof setTimeout>;
let unlisten: UnlistenFn | undefined;
let disposed = false;
let historyRequest = 0;
const matching = computed(() => matchFiles(index.value, query.value));
const branch = computed(
  () => branches.value.find((b) => b.current)?.name || "未创建提交",
);
const currentTab = computed(() =>
  files.tabs.find((t) => t.path === files.active),
);
async function refresh() {
  await repo.task(async () => {
    revision.value++;
    if (isGit) {
      await Promise.all([
        changes.refresh(root),
        api.branches(root).then((v) => (branches.value = v)),
        api.history(root).then((v) => (history.value = v)),
      ]);
      if (changes.selected) await showDiff(changes.selected);
    }
  });
}
async function showDiff(
  file: FileChange,
  hash = file.area === "history" ? selectedCommit.value : undefined,
) {
  if (file.area === "history" && !hash?.trim()) {
    throw new Error("请先选择有效的历史提交");
  }
  selectedCommit.value = hash;
  center.value = "diff";
  await changes.select(root, file, ui.mode === "unified", hash);
}
async function select(file: FileChange) {
  await repo.task(() =>
    showDiff(file, file.area === "history" ? commit.value : undefined),
  );
}
async function openFile(path: string, line = 1) {
  await repo.task(async () => {
    await files.open(root, path, line);
    center.value = "editor";
  });
}
async function action(name: string, paths: string[] = [], text?: string) {
  await repo.task(async () => {
    await api.gitAction(root, name, paths, text);
    repo.notify(
      (
        {
          stage: "已暂存",
          unstage: "已取消暂存",
          commit: "提交成功",
          pull: "拉取完成",
          push: "推送完成",
        } as Record<string, string>
      )[name],
    );
    if (name === "commit") message.value = "";
    await refresh();
  });
}
async function discard(file: FileChange) {
  if (
    !confirm(
      `永久丢弃 ${file.path} 的${file.area === "staged" ? "暂存和工作区" : "工作区"}修改？此操作不可撤销。`,
    )
  )
    return;
  await repo.task(async () => {
    await api.discard(root, file.path, file.area);
    await refresh();
  });
}
async function checkout(event: Event) {
  const name = (event.target as HTMLSelectElement).value;
  if (name === branch.value) return;
  await repo.task(async () => {
    await api.checkout(root, name);
    await refresh();
  });
}
async function createBranch() {
  const name = prompt("新分支名称");
  if (name?.trim())
    await repo.task(async () => {
      await api.checkout(root, name.trim(), true);
      await refresh();
    });
}
async function selectCommit(hash: string) {
  commit.value = hash;
  commitFiles.value = [];
  const id = ++historyRequest;
  await repo.task(async () => {
    const rows = await api.commitFiles(root, hash);
    if (id !== historyRequest) return;
    commitFiles.value = rows;
    if (rows[0]) await showDiff(rows[0], hash);
  });
}
async function save() {
  await repo.task(async () => {
    await files.save(root);
    repo.notify("文件已保存");
  });
}
function closeTab(path: string) {
  const tab = files.tabs.find((t) => t.path === path);
  if (
    tab &&
    tab.content !== tab.original &&
    !confirm(`关闭 ${path} 并丢弃未保存内容？`)
  )
    return;
  files.tabs = files.tabs.filter((t) => t.path !== path);
  if (files.active === path) files.active = files.tabs.at(-1)?.path || "";
  if (!files.tabs.length) center.value = "diff";
}
async function openSearch(mode: "name" | "text") {
  section.value = "search";
  searchMode.value = mode;
  if (!index.value.length)
    await repo.task(async () => (index.value = await api.fileIndex(root)));
}
watch([query, searchMode], () => {
  const id = ++sequence;
  clearTimeout(searchTimer);
  results.value = undefined;
  searching.value = false;
  void api.cancelSearch().catch(() => {});
  if (searchMode.value !== "text" || !query.value.trim()) return;
  searching.value = true;
  searchTimer = setTimeout(async () => {
    try {
      const result = await api.searchText(root, query.value);
      if (id === sequence) results.value = result;
    } catch (e) {
      if (id === sequence) repo.notify(String(e), true);
    } finally {
      if (id === sequence) searching.value = false;
    }
  }, 300);
});
watch(
  () => ui.mode,
  () => {
    const file = changes.selected;
    if (file) void repo.task(() => showDiff(file));
  },
);
function keydown(e: KeyboardEvent) {
  if (e.ctrlKey && e.key.toLowerCase() === "s") {
    e.preventDefault();
    void save();
  }
  if (e.ctrlKey && e.key.toLowerCase() === "p") {
    e.preventDefault();
    void openSearch("name");
  }
  if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === "f") {
    e.preventDefault();
    void openSearch("text");
  }
  if (e.key === "F4" && changes.selected) {
    e.preventDefault();
    void openFile(changes.selected.path);
  }
  if (e.key === "Escape") query.value = "";
  if (e.ctrlKey && e.key === "`") {
    e.preventDefault();
    ui.terminal = !ui.terminal;
  }
}
onMounted(async () => {
  document.addEventListener("keydown", keydown);
  await refresh();
  unlisten = await listen<string>("repo-changed", (event) => {
    if (event.payload !== root) return;
    clearTimeout(refreshTimer);
    refreshTimer = setTimeout(
      () =>
        repo.task(async () => {
          await changes.refresh(root);
          if (changes.selected && center.value === "diff")
            await showDiff(changes.selected);
        }),
      250,
    );
  });
  if (disposed) unlisten();
});
onBeforeUnmount(() => {
  disposed = true;
  sequence++;
  historyRequest++;
  clearTimeout(searchTimer);
  clearTimeout(refreshTimer);
  unlisten?.();
  document.removeEventListener("keydown", keydown);
  void api.cancelSearch();
});
</script>
<template>
  <div class="workspace">
    <div class="workspace-toolbar">
      <div class="project-heading">
        <span class="project-heading-icon"
          ><AppIcon name="folder" :size="20"
        /></span>
        <div>
          <strong>{{ root.replace(/\\/g, "/").split("/").pop() }}</strong
          ><small :title="root">{{ root }}</small>
        </div>
      </div>
      <template v-if="isGit"
        ><div class="branch-selector">
          <AppIcon name="branch" :size="16" /><select
            :value="branch"
            aria-label="当前分支"
            @change="checkout"
            :disabled="repo.busy"
          >
            <option v-if="!branches.length">未创建提交</option>
            <option v-for="b in branches" :key="b.name" :value="b.name">
              {{ b.name }}
            </option>
          </select>
        </div>
        <button @click="createBranch" :disabled="repo.busy" title="创建分支">
          <AppIcon name="plus" :size="15" />新建分支
        </button></template
      >
      <div class="spacer" />
      <button @click="refresh" :disabled="repo.busy">
        <AppIcon name="refresh" :size="16" />刷新</button
      ><template v-if="isGit"
        ><button @click="action('pull')" :disabled="repo.busy">
          <AppIcon name="down" :size="16" />拉取</button
        ><button @click="action('push')" :disabled="repo.busy">
          <AppIcon name="up" :size="16" />推送
        </button></template
      ><button
        :class="{ active: ui.terminal }"
        :aria-pressed="ui.terminal"
        @click="ui.terminal = !ui.terminal"
      >
        <AppIcon name="terminal" :size="17" />终端
      </button>
    </div>
    <div class="work-area">
      <nav class="activity-bar" aria-label="工作区导航">
        <p class="nav-caption">工作区</p>
        <button
          v-if="isGit"
          :class="{ active: section === 'changes' }"
          :aria-current="section === 'changes' ? 'page' : undefined"
          title="变更"
          @click="section = 'changes'"
        >
          <AppIcon name="branch" /><span>代码变更</span
          ><small v-if="changes.rows.length">{{
            changes.rows.length
          }}</small></button
        ><button
          :class="{ active: section === 'files' }"
          :aria-current="section === 'files' ? 'page' : undefined"
          title="文件"
          @click="section = 'files'"
        >
          <AppIcon name="folder" /><span>项目文件</span></button
        ><button
          :class="{ active: section === 'search' }"
          :aria-current="section === 'search' ? 'page' : undefined"
          title="搜索 Ctrl+P"
          @click="openSearch('name')"
        >
          <AppIcon name="search" /><span>全局搜索</span></button
        ><button
          v-if="isGit"
          :class="{ active: section === 'history' }"
          :aria-current="section === 'history' ? 'page' : undefined"
          title="提交历史"
          @click="section = 'history'"
        >
          <AppIcon name="history" /><span>提交历史</span>
        </button>
        <div class="spacer" />
        <div class="nav-bottom">
          <button
            title="操作日志"
            :class="{ active: section === 'logs' }"
            @click="section = 'logs'"
          >
            <AppIcon name="log" /><span>操作日志</span>
          </button>
          <div class="nav-local">
            <AppIcon name="shield" :size="15" /><span>代码始终在本地</span>
          </div>
        </div>
      </nav>
      <aside class="sidebar">
        <div class="sidebar-title">
          <div>
            <strong>{{ labels[section] }}</strong
            ><small>{{
              section === "changes"
                ? "审阅改动，准备下一次提交"
                : section === "files"
                  ? "浏览与编辑项目文件"
                  : section === "history"
                    ? "每一次提交，都有迹可循"
                    : section === "search"
                      ? "快速找到文件和代码"
                      : "查看最近的操作记录"
            }}</small>
          </div>
          <span class="count" v-if="section === 'changes'">{{
            changes.rows.length
          }}</span>
        </div>
        <template v-if="section === 'changes'"
          ><div class="commit-box">
            <label for="commit-message">提交说明</label
            ><textarea
              id="commit-message"
              v-model="message"
              placeholder="描述这次修改的内容…"
              aria-label="提交说明"
            />
            <div class="commit-meta">
              <span
                >{{
                  changes.rows.filter((r) => r.area === "staged").length
                }}
                个文件已暂存</span
              ><span>提交到当前分支</span>
            </div>
            <button
              class="primary"
              :disabled="
                repo.busy ||
                !message.trim() ||
                !changes.rows.some((r) => r.area === 'staged')
              "
              @click="action('commit', [], message)"
            >
              <AppIcon name="check" :size="17" />提交暂存更改
            </button>
          </div>
          <div class="sidebar-scroll">
            <div
              v-for="area in ['staged', 'unstaged', 'untracked'] as const"
              :key="area"
              class="change-group"
            >
              <div class="group-heading">
                <span class="group-dot" :class="area" /><span>{{
                  area === "staged"
                    ? "已暂存"
                    : area === "unstaged"
                      ? "未暂存"
                      : "未跟踪"
                }}</span
                ><span class="count">{{
                  changes.rows.filter((r) => r.area === area).length
                }}</span>
                <div class="spacer" />
                <button
                  v-if="changes.rows.some((r) => r.area === area)"
                  :disabled="repo.busy"
                  :title="area === 'staged' ? '取消全部暂存' : '暂存全部'"
                  @click="
                    action(
                      area === 'staged' ? 'unstage' : 'stage',
                      changes.rows
                        .filter((r) => r.area === area)
                        .flatMap((r) =>
                          r.oldPath ? [r.path, r.oldPath] : [r.path],
                        ),
                    )
                  "
                >
                  {{ area === "staged" ? "全部取消" : "全部暂存" }}
                </button>
              </div>
              <div
                v-for="file in changes.rows.filter((r) => r.area === area)"
                :key="file.path"
                class="change-row"
                :class="{
                  selected:
                    changes.selected?.path === file.path &&
                    changes.selected?.area === area,
                }"
              >
                <button
                  class="change-path"
                  :title="
                    file.oldPath ? `${file.oldPath} → ${file.path}` : file.path
                  "
                  @click="select(file)"
                >
                  <AppIcon name="file" :size="16" /><span>{{ file.path }}</span
                  ><span class="status" :class="file.status">{{
                    statusLabel(file.status)
                  }}</span></button
                ><button
                  class="file-action"
                  :disabled="repo.busy"
                  :title="area === 'staged' ? '取消暂存' : '暂存'"
                  @click="
                    action(
                      area === 'staged' ? 'unstage' : 'stage',
                      file.oldPath ? [file.path, file.oldPath] : [file.path],
                    )
                  "
                >
                  <AppIcon
                    :name="area === 'staged' ? 'minus' : 'plus'"
                    :size="15"
                  /></button
                ><button
                  class="file-action discard-action"
                  :disabled="repo.busy"
                  title="丢弃修改"
                  @click="discard(file)"
                >
                  <AppIcon name="undo" :size="15" />
                </button>
              </div>
            </div>
            <div v-if="!changes.rows.length" class="clean-state">
              <span class="clean-icon"><AppIcon name="check" :size="28" /></span
              ><strong>工作区很干净</strong
              ><small>所有更改都已提交，可以安心继续。</small>
            </div>
          </div></template
        >
        <div v-else-if="section === 'files'" class="sidebar-scroll">
          <FileTree :revision="revision" @open="openFile" />
        </div>
        <template v-else-if="section === 'search'"
          ><div class="search-box">
            <div class="segmented">
              <button
                :class="{ active: searchMode === 'name' }"
                @click="openSearch('name')"
              >
                查找文件</button
              ><button
                :class="{ active: searchMode === 'text' }"
                @click="openSearch('text')"
              >
                搜索内容
              </button>
            </div>
            <label for="search-query">{{
              searchMode === "name" ? "文件名或路径" : "代码关键词"
            }}</label>
            <div class="search-input">
              <AppIcon name="search" :size="16" /><input
                id="search-query"
                v-model="query"
                autofocus
                placeholder="输入关键词…"
                aria-label="搜索关键词"
              />
            </div>
          </div>
          <div class="sidebar-scroll">
            <template v-if="searchMode === 'name'"
              ><button
                v-for="path in matching"
                :key="path"
                class="search-result"
                @click="openFile(path)"
              >
                <AppIcon name="file" :size="15" />{{ path }}
              </button></template
            ><template v-else
              ><p v-if="searching" class="muted padded">正在搜索…</p>
              <button
                v-for="(row, i) in results?.matches"
                :key="i"
                class="search-result"
                @click="openFile(row.path, row.line)"
              >
                <strong>{{ row.path }}:{{ row.line }}</strong
                ><small>{{ row.text }}</small>
              </button>
              <p v-if="results?.truncated" class="padded muted">
                仅显示前 200 条结果
              </p>
              <p v-if="results && !results.matches.length" class="padded muted">
                未找到匹配内容，试试其他关键词。
              </p></template
            >
          </div></template
        >
        <div v-else-if="section === 'history'" class="sidebar-scroll">
          <div v-if="!history.length" class="padded muted">还没有提交记录</div>
          <div v-for="item in history" :key="item.hash">
            <button
              class="history-row"
              :class="{ selected: commit === item.hash }"
              @click="selectCommit(item.hash)"
            >
              <strong>{{ item.subject }}</strong
              ><small
                ><span class="accent mono">{{ item.hash.slice(0, 7) }}</span> ·
                {{ item.author }} ·
                {{ new Date(item.date).toLocaleDateString() }}</small
              ></button
            ><template v-if="commit === item.hash"
              ><button
                v-for="file in commitFiles"
                :key="file.path"
                class="tree-row"
                @click="select(file)"
              >
                <span class="status">{{ statusLabel(file.status) }}</span
                >{{ file.path }}
              </button></template
            >
          </div>
        </div>
        <div v-else class="sidebar-scroll">
          <div v-if="!repo.logs.length" class="padded muted">暂无操作记录</div>
          <div
            v-for="(entry, i) in repo.logs"
            :key="i"
            class="log-entry"
            :class="{ error: entry.error }"
          >
            <small
              >{{ entry.time }} ·
              {{ entry.error ? "操作失败" : "操作完成" }}</small
            >
            <p>{{ entry.message }}</p>
          </div>
        </div>
      </aside>
      <section class="main-panel" aria-label="文件与差异查看区">
        <div class="editor-tabs">
          <button
            class="view-tab"
            :class="{ active: center === 'diff' }"
            @click="center = 'diff'"
          >
            <AppIcon name="split" :size="15" />{{
              section === "history" ? "提交差异" : "工作区差异"
            }}
          </button>
          <div
            v-for="tab in files.tabs"
            :key="tab.path"
            class="file-tab"
            :class="{
              active: center === 'editor' && files.active === tab.path,
            }"
          >
            <button
              :title="tab.path"
              class="view-tab"
              @click="
                files.active = tab.path;
                center = 'editor';
              "
            >
              <AppIcon name="file" :size="14" />{{ tab.path.split("/").pop()
              }}<span
                v-if="tab.content !== tab.original"
                class="dirty-dot"
                aria-label="未保存"
              /></button
            ><button
              class="tab-close"
              :aria-label="`关闭 ${tab.path}`"
              @click="closeTab(tab.path)"
            >
              <AppIcon name="close" :size="13" />
            </button>
          </div>
          <div class="spacer" />
          <button
            v-if="center === 'editor'"
            @click="save"
            title="保存文件 Ctrl+S"
          >
            <AppIcon name="check" :size="15" />保存
          </button>
        </div>
        <div class="main-content">
          <FileEditor
            v-if="files.tabs.length"
            v-show="center === 'editor'"
          /><FileDiffView
            v-if="center === 'diff'"
            :diff="changes.diff"
            :path="changes.selected?.path || ''"
            :loading="changes.loading"
            ><button
              v-if="changes.selected"
              @click="openFile(changes.selected!.path)"
              title="编辑文件 F4"
            >
              <AppIcon name="edit" :size="15" />编辑文件
            </button></FileDiffView
          >
        </div>
        <TerminalPanel v-if="terminalStarted" v-show="ui.terminal" />
      </section>
    </div>
    <footer class="statusbar">
      <span
        ><AppIcon :name="isGit ? 'branch' : 'folder'" :size="13" />{{
          isGit ? branch : "普通文件夹"
        }}</span
      ><span v-if="isGit"
        >{{ changes.rows.filter((r) => r.area === "staged").length }} 个已暂存 ·
        {{ changes.rows.filter((r) => r.area !== "staged").length }}
        个待处理</span
      >
      <div class="spacer" />
      <span v-if="repo.busy"><span class="status-dot" />正在处理…</span
      ><span
        ><AppIcon name="lock" :size="12" />{{
          currentTab && center === "editor" ? "UTF-8 编码" : "本地工作区"
        }}</span
      >
    </footer>
  </div>
</template>
