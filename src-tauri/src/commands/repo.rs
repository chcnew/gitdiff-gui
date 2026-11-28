use crate::{git, watcher::WatchState};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
use tauri::{Manager, State};
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub path: String,
    pub is_git: bool,
    pub opened_at: String,
}
pub fn canonical(path: &str) -> Result<PathBuf, String> {
    fs::canonicalize(path).map_err(|e| e.to_string())
}
pub fn contained(root: &str, path: &str) -> Result<PathBuf, String> {
    let base = canonical(root)?;
    let relative = Path::new(path);
    if relative.is_absolute()
        || relative
            .components()
            .any(|p| !matches!(p, std::path::Component::Normal(_)))
    {
        return Err("路径必须是项目内的相对路径".into());
    }
    if relative
        .components()
        .any(|p| p.as_os_str().to_string_lossy().eq_ignore_ascii_case(".git"))
    {
        return Err("不能直接操作 .git 目录".into());
    }
    let target = fs::canonicalize(base.join(relative)).map_err(|e| e.to_string())?;
    if !target.starts_with(&base) {
        return Err("路径超出项目目录".into());
    }
    Ok(target)
}
fn recent_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("recent-projects.json"))
}
#[tauri::command]
pub fn git_available() -> bool {
    git::run(".", &["--version"]).is_ok()
}
#[tauri::command]
pub fn recent_projects(app: tauri::AppHandle) -> Vec<Project> {
    recent_path(&app)
        .ok()
        .and_then(|p| fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}
#[tauri::command]
pub fn open_project(
    app: tauri::AppHandle,
    watcher: State<WatchState>,
    path: String,
) -> Result<Project, String> {
    let base = canonical(&path)?;
    if !base.is_dir() {
        return Err("请选择文件夹".into());
    }
    let base = base.to_string_lossy().to_string();
    let is_git = git::run(&base, &["rev-parse", "--is-inside-work-tree"])
        .map(|s| s.trim() == "true")
        .unwrap_or(false);
    let path = if is_git {
        git::run(&base, &["rev-parse", "--show-toplevel"])?
            .trim()
            .to_string()
    } else {
        base
    };
    let project = Project {
        path: path.clone(),
        is_git,
        opened_at: chrono::Utc::now().to_rfc3339(),
    };
    let mut recent = recent_projects(app.clone());
    recent.retain(|p| p.path != path);
    recent.insert(0, project.clone());
    recent.truncate(20);
    let file = recent_path(&app)?;
    fs::create_dir_all(file.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(
        file,
        serde_json::to_vec_pretty(&recent).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    watcher.start(app, if is_git { Some(path) } else { None })?;
    Ok(project)
}
#[tauri::command]
pub fn close_project(watcher: State<WatchState>) {
    watcher.stop();
}
