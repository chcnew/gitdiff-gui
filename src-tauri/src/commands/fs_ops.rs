use super::repo::{canonical, contained};
use serde::Serialize;
use std::{
    fs,
    path::Path,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    name: String,
    path: String,
    is_dir: bool,
}
#[tauri::command]
pub fn list_files(root: String, path: String) -> Result<Vec<Entry>, String> {
    let base = canonical(&root)?;
    let dir = if path.is_empty() {
        base.clone()
    } else {
        contained(&root, &path)?
    };
    let mut rows = Vec::new();
    for item in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let item = item.map_err(|e| e.to_string())?;
        let p = item.path();
        let name = item.file_name().to_string_lossy().into_owned();
        if name == ".git" {
            continue;
        }
        if item.file_type().map_err(|e| e.to_string())?.is_symlink() {
            continue;
        }
        rows.push(Entry {
            name,
            path: p
                .strip_prefix(&base)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/"),
            is_dir: p.is_dir(),
        });
    }
    rows.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(rows)
}
#[tauri::command]
pub fn read_file(root: String, path: String) -> Result<String, String> {
    let p = contained(&root, &path)?;
    if fs::metadata(&p).map_err(|e| e.to_string())?.len() > 10_000_000 {
        return Err("文件大于 10MB，无法编辑".into());
    }
    let bytes = fs::read(p).map_err(|e| e.to_string())?;
    if bytes.contains(&0) {
        return Err("二进制文件无法编辑".into());
    }
    String::from_utf8(bytes).map_err(|_| "文件不是 UTF-8，已阻止编辑以避免编码损坏".into())
}
#[tauri::command]
pub fn write_file(root: String, path: String, content: String) -> Result<(), String> {
    fs::write(contained(&root, &path)?, content).map_err(|e| e.to_string())
}
fn excluded(name: &str) -> bool {
    matches!(
        name,
        ".git" | "node_modules" | "target" | "dist" | "logs" | ".idea" | ".vscode" | "__pycache__"
    )
}
fn walk(base: &Path, dir: &Path, rows: &mut Vec<String>) {
    if rows.len() >= 80_000 {
        return;
    }
    if let Ok(items) = fs::read_dir(dir) {
        for item in items.flatten() {
            let p = item.path();
            if item.file_type().map(|t| t.is_symlink()).unwrap_or(true) {
                continue;
            }
            if p.is_dir() {
                if !excluded(&item.file_name().to_string_lossy()) {
                    walk(base, &p, rows);
                }
            } else {
                rows.push(
                    p.strip_prefix(base)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/"),
                );
            }
            if rows.len() >= 80_000 {
                break;
            }
        }
    }
}
#[tauri::command]
pub fn file_index(root: String) -> Result<Vec<String>, String> {
    if let Ok(out) = crate::git::run(&root, &["ls-files", "-z", "-c", "-o", "--exclude-standard"]) {
        let mut rows: Vec<_> = out
            .split('\0')
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect();
        rows.sort();
        rows.dedup();
        rows.truncate(80_000);
        return Ok(rows);
    }
    let base = canonical(&root)?;
    let mut rows = vec![];
    walk(&base, &base, &mut rows);
    Ok(rows)
}
#[derive(Default, Clone)]
pub struct SearchState(pub Arc<AtomicU64>);
#[derive(Serialize)]
pub struct Match {
    path: String,
    line: usize,
    text: String,
}
#[derive(Serialize)]
pub struct SearchResult {
    matches: Vec<Match>,
    truncated: bool,
}
#[tauri::command]
pub fn cancel_search(state: tauri::State<SearchState>) {
    state.0.fetch_add(1, Ordering::SeqCst);
}
#[tauri::command]
pub async fn search_text(
    state: tauri::State<'_, SearchState>,
    root: String,
    query: String,
) -> Result<SearchResult, String> {
    let generation = state.0.fetch_add(1, Ordering::SeqCst) + 1;
    let token = state.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut matches = vec![];
        if query.trim().is_empty() {
            return Ok(SearchResult {
                matches,
                truncated: false,
            });
        }
        let query = query.to_lowercase();
        let paths = file_index(root.clone())?;
        for path in paths {
            if token.load(Ordering::SeqCst) != generation {
                return Err("搜索已取消".into());
            }
            let Ok(p) = contained(&root, &path) else {
                continue;
            };
            if fs::metadata(&p)
                .map(|m| m.len() > 1_048_576)
                .unwrap_or(true)
            {
                continue;
            }
            let Ok(bytes) = fs::read(p) else {
                continue;
            };
            if bytes.contains(&0) {
                continue;
            }
            let Ok(text) = std::str::from_utf8(&bytes) else {
                continue;
            };
            for (i, line) in text.lines().enumerate() {
                if line.to_lowercase().contains(&query) {
                    if matches.len() == 200 {
                        return Ok(SearchResult {
                            matches,
                            truncated: true,
                        });
                    }
                    matches.push(Match {
                        path: path.clone(),
                        line: i + 1,
                        text: line.chars().take(200).collect(),
                    });
                }
            }
        }
        Ok(SearchResult {
            matches,
            truncated: false,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
pub fn reveal_file(root: String, path: String) -> Result<(), String> {
    let p = if path.is_empty() {
        canonical(&root)?
    } else {
        contained(&root, &path)?
    };
    #[cfg(windows)]
    {
        let mut cmd = std::process::Command::new("explorer.exe");
        if p.is_file() {
            cmd.arg(format!("/select,{}", p.display()));
        } else {
            cmd.arg(p);
        }
        cmd.spawn().map_err(|e| e.to_string())?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refuses_escape_and_symlink_targets() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("ok"), "test").unwrap();
        let root = dir.path().to_str().unwrap();
        assert!(contained(root, "ok").is_ok());
        assert!(contained(root, "../outside").is_err());
        assert!(contained(root, ".git/config").is_err());
    }
}
