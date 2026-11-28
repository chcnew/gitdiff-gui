import { invoke, isTauri } from "@tauri-apps/api/core";
import type {
  Project,
  FileChange,
  DiffSides,
  Entry,
  CommitInfo,
  Branch,
  SearchResult,
} from "./types";
export const desktop = isTauri();
async function call<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T> {
  if (!desktop)
    throw new Error(
      "请通过 npm run tauri:dev 启动桌面应用，以访问本地文件和 Git。",
    );
  return invoke<T>(command, args);
}
export const api = {
  copyFile: (root: string, path: string) =>
    call<void>("copy_file", { root, path }),
  pasteFiles: (root: string, path: string) =>
    call<void>("paste_files", { root, path }),
  gitAvailable: () => call<boolean>("git_available"),
  recentProjects: () => call<Project[]>("recent_projects"),
  openProject: (path: string) => call<Project>("open_project", { path }),
  closeProject: () => call<void>("close_project"),
  gitStatus: (root: string) => call<FileChange[]>("git_status", { root }),
  gitAction: (
    root: string,
    action: string,
    paths: string[] = [],
    message?: string,
  ) => call<string>("git_action", { root, action, paths, message }),
  discard: (root: string, path: string, area: string) =>
    call<void>("git_discard", { root, path, area }),
  gitDiff: (
    root: string,
    file: FileChange,
    compact: boolean,
    commit?: string,
  ) => call<DiffSides>("git_diff", { root, ...file, compact, commit }),
  branches: (root: string) => call<Branch[]>("git_branches", { root }),
  checkout: (root: string, name: string, create = false) =>
    call<string>("git_checkout", { root, name, create }),
  history: (root: string) => call<CommitInfo[]>("git_history", { root }),
  commitFiles: (root: string, hash: string) =>
    call<FileChange[]>("git_commit_files", { root, hash }),
  listFiles: (root: string, path = "") =>
    call<Entry[]>("list_files", { root, path }),
  readFile: (root: string, path: string) =>
    call<string>("read_file", { root, path }),
  writeFile: (root: string, path: string, content: string) =>
    call<void>("write_file", { root, path, content }),
  fileIndex: (root: string) => call<string[]>("file_index", { root }),
  searchText: (root: string, query: string) =>
    call<SearchResult>("search_text", { root, query }),
  cancelSearch: () => call<void>("cancel_search"),
  reveal: (root: string, path: string) =>
    call<void>("reveal_file", { root, path }),
  terminalCreate: (root: string) => call<string>("terminal_create", { root }),
  terminalWrite: (id: string, data: string) =>
    call<void>("terminal_write", { id, data }),
  terminalResize: (id: string, rows: number, cols: number) =>
    call<void>("terminal_resize", { id, rows, cols }),
  terminalClose: (id: string) => call<void>("terminal_close", { id }),
};
