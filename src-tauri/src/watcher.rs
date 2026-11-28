use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use parking_lot::Mutex;
use tauri::Emitter;
#[derive(Default)]
pub struct WatchState(Mutex<Option<RecommendedWatcher>>);
impl WatchState {
    pub fn stop(&self) {
        self.0.lock().take();
    }
    pub fn start(&self, app: tauri::AppHandle, path: Option<String>) -> Result<(), String> {
        self.stop();
        let Some(path) = path else {
            return Ok(());
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let mut watcher =
            notify::recommended_watcher(move |event: Result<notify::Event, notify::Error>| {
                if let Ok(e) = event {
                    if e.kind.is_access() {
                        return;
                    }
                    if e.paths.iter().any(|p| {
                        !p.components().any(|c| {
                            matches!(
                                c.as_os_str().to_str(),
                                Some(".git" | "node_modules" | "target" | "dist" | "logs")
                            )
                        })
                    }) {
                        let _ = tx.send(());
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        watcher
            .watch(std::path::Path::new(&path), RecursiveMode::Recursive)
            .map_err(|e| e.to_string())?;
        std::thread::spawn(move || {
            while rx.recv().is_ok() {
                loop {
                    match rx.recv_timeout(std::time::Duration::from_millis(900)) {
                        Ok(_) => continue,
                        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                            let _ = app.emit("repo-changed", &path);
                            break;
                        }
                        Err(_) => return,
                    }
                }
            }
        });
        *self.0.lock() = Some(watcher);
        Ok(())
    }
}
