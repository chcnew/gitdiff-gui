use parking_lot::Mutex;
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};
use std::{
    collections::HashMap,
    io::{Read, Write},
    sync::atomic::{AtomicU64, Ordering},
};
use tauri::{Emitter, State};
pub struct Session {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn Child + Send + Sync>,
}
#[derive(Default)]
pub struct Terminals {
    sessions: Mutex<HashMap<String, Session>>,
    next: AtomicU64,
}
#[derive(serde::Serialize, Clone)]
struct Data {
    id: String,
    data: Vec<u8>,
}
#[tauri::command]
pub fn terminal_create(
    app: tauri::AppHandle,
    state: State<Terminals>,
    root: String,
) -> Result<String, String> {
    let dir = super::repo::canonical(&root)?;
    let pair = native_pty_system()
        .openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|e| e.to_string())?;
    #[cfg(windows)]
    let mut cmd = CommandBuilder::new("powershell.exe");
    #[cfg(not(windows))]
    let mut cmd = CommandBuilder::new(std::env::var("SHELL").unwrap_or("/bin/sh".into()));
    #[cfg(windows)]
    cmd.arg("-NoLogo");
    cmd.cwd(dir);
    let child = pair.slave.spawn_command(cmd).map_err(|e| e.to_string())?;
    drop(pair.slave);
    let mut reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
    let writer = pair.master.take_writer().map_err(|e| e.to_string())?;
    let id = state.next.fetch_add(1, Ordering::SeqCst).to_string();
    state.sessions.lock().insert(
        id.clone(),
        Session {
            master: pair.master,
            writer,
            child,
        },
    );
    let event_id = id.clone();
    std::thread::spawn(move || {
        let mut buf = [0u8; 8192];
        while let Ok(n) = reader.read(&mut buf) {
            if n == 0 {
                break;
            }
            let _ = app.emit(
                "terminal-data",
                Data {
                    id: event_id.clone(),
                    data: buf[..n].to_vec(),
                },
            );
        }
        let _ = app.emit("terminal-exit", event_id);
    });
    Ok(id)
}
#[tauri::command]
pub fn terminal_write(state: State<Terminals>, id: String, data: String) -> Result<(), String> {
    let mut sessions = state.sessions.lock();
    let s = sessions.get_mut(&id).ok_or("终端已关闭")?;
    s.writer
        .write_all(data.as_bytes())
        .and_then(|_| s.writer.flush())
        .map_err(|e| e.to_string())
}
#[tauri::command]
pub fn terminal_resize(
    state: State<Terminals>,
    id: String,
    rows: u16,
    cols: u16,
) -> Result<(), String> {
    state
        .sessions
        .lock()
        .get(&id)
        .ok_or("终端已关闭")?
        .master
        .resize(PtySize {
            rows: rows.max(1),
            cols: cols.max(1),
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|e| e.to_string())
}
#[tauri::command]
pub fn terminal_close(state: State<Terminals>, id: String) {
    if let Some(mut s) = state.sessions.lock().remove(&id) {
        let _ = s.child.kill();
        std::thread::spawn(move || {
            let _ = s.child.wait();
        });
    }
}
impl Drop for Terminals {
    fn drop(&mut self) {
        for (_, mut s) in self.sessions.get_mut().drain() {
            let _ = s.child.kill();
            let _ = s.child.wait();
        }
    }
}
