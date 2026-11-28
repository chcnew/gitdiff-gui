mod commands;
mod git;
mod log_path;
mod watcher;
use commands::clipboard::*;
use commands::{fs_ops::*, git_ops::*, repo::*, terminal::*};
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .targets([
                    tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Stdout),
                    tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Folder {
                        path: log_path::directory(),
                        file_name: Some("gitdiff".into()),
                    }),
                ])
                .build(),
        )
        .manage(watcher::WatchState::default())
        .manage(Terminals::default())
        .manage(SearchState::default())
        .invoke_handler(tauri::generate_handler![
            copy_file,
            paste_files,
            git_available,
            recent_projects,
            open_project,
            close_project,
            git_status,
            git_action,
            git_discard,
            git_diff,
            git_branches,
            git_checkout,
            git_history,
            git_commit_files,
            list_files,
            read_file,
            write_file,
            file_index,
            search_text,
            cancel_search,
            reveal_file,
            terminal_create,
            terminal_write,
            terminal_resize,
            terminal_close
        ])
        .run(tauri::generate_context!())
        .expect("GitDiff 启动失败");
}
