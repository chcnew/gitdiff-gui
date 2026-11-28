export interface Project {
  path: string;
  isGit: boolean;
  openedAt: string;
}
export type Area = "staged" | "unstaged" | "untracked" | "history";
export interface FileChange {
  path: string;
  oldPath?: string;
  status: string;
  area: Area;
}
export interface DiffSides {
  patch: string;
  binary: boolean;
}
export interface Entry {
  name: string;
  path: string;
  isDir: boolean;
}
export interface CommitInfo {
  hash: string;
  author: string;
  date: string;
  subject: string;
}
export interface Branch {
  name: string;
  current: boolean;
}
export interface SearchResult {
  matches: { path: string; line: number; text: string }[];
  truncated: boolean;
}
