use crate::{
    commands::repo::contained,
    git::{
        self,
        parse::{self, FileChange},
    },
};
use serde::Serialize;
#[tauri::command]
pub fn git_status(root: String) -> Result<Vec<FileChange>, String> {
    Ok(parse::status(
        &git::output(&root, &["status", "--porcelain=v1", "-z", "-uall"]).and_then(|o| {
            if o.status.success() {
                Ok(o.stdout)
            } else {
                Err(String::from_utf8_lossy(&o.stderr).into_owned())
            }
        })?,
    ))
}
#[tauri::command]
pub fn git_action(
    root: String,
    action: String,
    paths: Vec<String>,
    message: Option<String>,
) -> Result<String, String> {
    log::info!("Git operation: {}", action);
    let mut args = match action.as_str() {
        "stage" => vec!["add"],
        "unstage" => {
            if git::run(&root, &["rev-parse", "--verify", "HEAD"]).is_err() {
                vec!["rm", "--cached", "-f"]
            } else {
                vec!["restore", "--staged"]
            }
        }
        "commit" => {
            if message.as_deref().unwrap_or("").trim().is_empty() {
                return Err("请输入提交说明".into());
            }
            if !git_status(root.clone())?.iter().any(|c| c.area == "staged") {
                return Err("暂存区为空".into());
            }
            vec!["commit", "-m", message.as_deref().unwrap()]
        }
        "pull" => vec!["pull", "--rebase=false"],
        "push" => vec!["push"],
        _ => return Err("不支持的 Git 操作".into()),
    };
    if action == "stage" || action == "unstage" {
        if paths.is_empty() {
            return Err("未选择文件".into());
        }
        args.push("--");
        args.extend(paths.iter().map(String::as_str));
    }
    git::run(&root, &args)
}
#[tauri::command]
pub fn git_discard(root: String, path: String, area: String) -> Result<(), String> {
    let changes = git_status(root.clone())?;
    let change = changes
        .iter()
        .find(|c| c.path == path && c.area == area)
        .ok_or("文件状态已改变，请刷新")?;
    if area == "untracked" {
        let p = contained(&root, &path)?;
        if !p.is_file() {
            return Err("只允许丢弃单个文件".into());
        }
        std::fs::remove_file(p).map_err(|e| e.to_string())
    } else {
        if area == "staged" && change.status == "A" {
            contained(&root, &path)?;
            return git::run(&root, &["rm", "-f", "--", &path]).map(|_| ());
        }
        let mut args = if area == "staged" {
            vec![
                "restore",
                "--source=HEAD",
                "--staged",
                "--worktree",
                "--",
                &path,
            ]
        } else {
            vec!["restore", "--worktree", "--", &path]
        };
        if let Some(old) = &change.old_path {
            args.push(old);
        }
        git::run(&root, &args).map(|_| ())
    }
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffSides {
    patch: String,
    binary: bool,
}
#[tauri::command]
pub fn git_diff(
    root: String,
    path: String,
    area: String,
    commit: Option<String>,
    compact: bool,
    old_path: Option<String>,
) -> Result<DiffSides, String> {
    if area == "history" && commit.is_none() {
        return Err("请先选择有效的历史提交".into());
    }
    let large = std::fs::metadata(std::path::Path::new(&root).join(&path))
        .map(|m| m.len() > 1_500_000)
        .unwrap_or(false);
    let context = if compact || large {
        "--unified=3"
    } else {
        "--unified=99999"
    };
    let mut args = if let Some(ref hash) = commit {
        if hash.is_empty() || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err("请先选择有效的历史提交".into());
        }
        vec!["show", "--format=", context, hash, "--", &path]
    } else if area == "untracked" {
        #[cfg(windows)]
        let null = "NUL";
        #[cfg(not(windows))]
        let null = "/dev/null";
        contained(&root, &path)?;
        vec![
            "diff",
            "--no-index",
            "--no-ext-diff",
            context,
            "--",
            null,
            &path,
        ]
    } else {
        let mut a = vec!["diff", "--no-ext-diff", context];
        if area == "staged" {
            a.push("--cached");
        }
        a.extend(["--", &path]);
        a
    };
    if area != "untracked" {
        if let Some(ref old) = old_path {
            args.push(old);
        }
    }
    let out = git::output(&root, &args)?;
    if !out.status.success() && !(area == "untracked" && out.status.code() == Some(1)) {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    let patch = String::from_utf8_lossy(&out.stdout).into_owned();
    let binary = patch.contains("Binary files ") || patch.contains("GIT binary patch");
    Ok(DiffSides { patch, binary })
}
#[derive(Serialize)]
pub struct Branch {
    name: String,
    current: bool,
}
#[tauri::command]
pub fn git_branches(root: String) -> Result<Vec<Branch>, String> {
    Ok(
        git::run(&root, &["branch", "--format=%(HEAD)%(refname:short)"])?
            .lines()
            .filter(|s| s.len() > 1)
            .map(|s| Branch {
                name: s[1..].to_string(),
                current: s.starts_with('*'),
            })
            .collect(),
    )
}
#[tauri::command]
pub fn git_checkout(root: String, name: String, create: bool) -> Result<String, String> {
    if name.starts_with('-') || name.trim().is_empty() {
        return Err("无效分支名".into());
    }
    git::run(&root, &["check-ref-format", "--branch", &name])?;
    if create {
        git::run(&root, &["checkout", "-b", &name])
    } else {
        git::run(&root, &["checkout", &name])
    }
}
#[derive(Serialize)]
pub struct Commit {
    hash: String,
    author: String,
    date: String,
    subject: String,
}
#[tauri::command]
pub fn git_history(root: String) -> Result<Vec<Commit>, String> {
    if git::run(&root, &["rev-parse", "--verify", "HEAD"]).is_err() {
        return Ok(vec![]);
    }
    Ok(git::run(
        &root,
        &["log", "-100", "--format=%H%x1f%an%x1f%aI%x1f%s%x1e"],
    )?
    .split('\x1e')
    .filter_map(|row| {
        let f: Vec<_> = row.trim().splitn(4, '\x1f').collect();
        if f.len() != 4 {
            return None;
        }
        Some(Commit {
            hash: f[0].into(),
            author: f[1].into(),
            date: f[2].into(),
            subject: f[3].into(),
        })
    })
    .collect())
}
#[tauri::command]
pub fn git_commit_files(root: String, hash: String) -> Result<Vec<FileChange>, String> {
    if hash.is_empty() || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("无效提交".into());
    }
    let out = git::run(
        &root,
        &[
            "diff-tree",
            "--root",
            "--no-commit-id",
            "--name-status",
            "-r",
            "-M",
            "-z",
            &hash,
        ],
    )?;
    let mut parts = out.split('\0').filter(|s| !s.is_empty());
    let mut rows = vec![];
    while let Some(status) = parts.next() {
        let Some(first) = parts.next() else {
            break;
        };
        let renamed = status.starts_with('R') || status.starts_with('C');
        let path = if renamed {
            parts.next().unwrap_or(first)
        } else {
            first
        };
        rows.push(FileChange {
            path: path.into(),
            old_path: if renamed { Some(first.into()) } else { None },
            status: status[..1].into(),
            area: "history".into(),
        });
    }
    Ok(rows)
}
