use std::{
    fs::{self, OpenOptions},
    path::PathBuf,
};
pub fn directory() -> PathBuf {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.join("logs"));
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        candidates.push(PathBuf::from(local).join("GitDiff/logs"));
    }
    candidates.push(std::env::temp_dir().join("GitDiff/logs"));
    for dir in candidates {
        if fs::create_dir_all(&dir).is_ok()
            && OpenOptions::new()
                .create(true)
                .append(true)
                .open(dir.join("gitdiff.log"))
                .is_ok()
        {
            return dir;
        }
    }
    std::env::temp_dir()
}
