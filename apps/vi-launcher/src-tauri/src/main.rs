//! VI launcher: validates a game folder and spawns `vi-runtime`.
//!
//! This process never maps game code. It only checks the folder, locates the
//! runtime, starts it, and streams its output back to the UI as events.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

const TITLE_EXE: &str = "game_scarlett_master.exe";

#[derive(Default)]
struct RuntimeProc(Mutex<Option<Child>>);

#[derive(Serialize)]
struct GameInfo {
    folder: String,
    exe: bool,
    build: Option<String>,
    runtime: Option<String>,
    error: Option<String>,
}

/// Where `vi-runtime` lives: `VI_RUNTIME`, then beside this executable,
/// then `PATH`.
fn find_runtime() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("VI_RUNTIME") {
        let p = PathBuf::from(p);
        if p.is_file() {
            return Some(p);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for name in ["vi-runtime", "larp", "larp-tools"] {
                let cand = dir.join(name);
                if cand.is_file() {
                    return Some(cand);
                }
            }
        }
    }
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let cand = dir.join("vi-runtime");
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

/// Best-effort build id: a `build.txt`/`BUILD.txt`/`version.txt` in the folder.
fn read_build(folder: &Path) -> Option<String> {
    for name in ["build.txt", "BUILD.txt", "version.txt"] {
        if let Ok(s) = std::fs::read_to_string(folder.join(name)) {
            let line = s.lines().next().unwrap_or("").trim().to_owned();
            if !line.is_empty() {
                return Some(line);
            }
        }
    }
    None
}

#[tauri::command]
fn detect_game(folder: String) -> GameInfo {
    let dir = PathBuf::from(&folder);
    if !dir.is_dir() {
        return GameInfo {
            folder,
            exe: false,
            build: None,
            runtime: None,
            error: Some("folder does not exist".into()),
        };
    }
    let exe = dir.join(TITLE_EXE).is_file();
    let runtime = find_runtime().map(|p| p.display().to_string());
    GameInfo {
        folder,
        exe,
        build: read_build(&dir),
        runtime,
        error: None,
    }
}

/// Pump one of the child's pipes into `runtime-log` events.
fn spawn_logger<R: std::io::Read + Send + 'static>(app: AppHandle, pipe: R) {
    std::thread::spawn(move || {
        let mut reader = BufReader::new(pipe);
        let mut line = String::new();
        while reader.read_line(&mut line).map(|n| n > 0).unwrap_or(false) {
            let _ = app.emit("runtime-log", line.trim_end_matches('\n').to_owned());
            line.clear();
        }
    });
}

#[tauri::command]
fn launch(app: AppHandle, state: State<RuntimeProc>, folder: String) -> Result<u32, String> {
    let dir = PathBuf::from(&folder);
    if !dir.join(TITLE_EXE).is_file() {
        return Err(format!("{TITLE_EXE} not found in {folder}"));
    }
    let runtime = find_runtime().ok_or("vi-runtime not found (set VI_RUNTIME)")?;

    let mut child = Command::new(&runtime)
        .arg("run")
        .arg(dir.join(TITLE_EXE))
        .arg("--game")
        .arg(&dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawn {}: {e}", runtime.display()))?;

    let pid = child.id();

    if let Some(err) = child.stderr.take() {
        spawn_logger(app.clone(), err);
    }
    if let Some(out) = child.stdout.take() {
        spawn_logger(app.clone(), out);
    }

    *state.0.lock().unwrap() = Some(child);

    // Watch for exit without blocking the UI.
    let app2 = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(250));
        let st = app2.state::<RuntimeProc>();
        let mut guard = st.0.lock().unwrap();
        match guard.as_mut() {
            Some(c) => match c.try_wait() {
                Ok(Some(status)) => {
                    let code = status.code().unwrap_or(-1);
                    *guard = None;
                    drop(guard);
                    let _ = app2.emit("runtime-exit", code);
                    break;
                }
                Ok(None) => {}
                Err(_) => {
                    *guard = None;
                    break;
                }
            },
            None => break, // stopped through the UI
        }
    });

    Ok(pid)
}

#[tauri::command]
fn stop(state: State<RuntimeProc>) -> Result<(), String> {
    if let Some(mut child) = state.0.lock().unwrap().take() {
        child.kill().map_err(|e| e.to_string())?;
        let _ = child.wait();
    }
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .manage(RuntimeProc::default())
        .invoke_handler(tauri::generate_handler![detect_game, launch, stop])
        .run(tauri::generate_context!())
        .expect("error while running the VI launcher");
}
