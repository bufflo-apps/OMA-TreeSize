//! OMA-TreeSize shell: background folder-size scans with progress,
//! partial results and cancel (from BuffloExplorer v29 TreeSize),
//! previous-result cache, folder picker, open and trash.
//! Nothing scans on its own: a scan starts only from the Scan button
//! (or Rescan). A folder passed on the command line only prefills
//! the path box.

use omatreesize_core as core;
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Serialize, Clone)]
struct StateView {
    settings: core::Settings,
    data_path: String,
    initial_path: String,
    places: Vec<core::Place>,
}

fn data_dir() -> PathBuf {
    if let Ok(x) = std::env::var("XDG_DATA_HOME") {
        if !x.is_empty() {
            return PathBuf::from(x).join("omatreesize");
        }
    }
    core::home_dir().join(".local/share/omatreesize")
}

fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

fn load_settings() -> core::Settings {
    let mut s: core::Settings = std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    s.normalize();
    s
}

fn state_view(initial_path: &str) -> StateView {
    StateView {
        settings: load_settings(),
        data_path: settings_path().to_string_lossy().to_string(),
        initial_path: initial_path.to_string(),
        places: core::places(),
    }
}

struct InitialPath(String);

// ---------- background scan jobs ----------

struct ScanJob {
    ctx: Arc<core::ScanCtx>,
    state: Mutex<String>, // running | done | cancelled | error
    error: Mutex<String>,
    partial: Mutex<Option<core::SizeNode>>,
    result: Mutex<Option<core::SizeNode>>,
}

#[derive(Default)]
struct ScanJobs {
    jobs: Mutex<HashMap<String, Arc<ScanJob>>>,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn cache_file(path: &str) -> PathBuf {
    data_dir()
        .join("treesize-cache")
        .join(format!("{}.json", core::cache_key(path)))
}

#[derive(serde::Serialize, serde::Deserialize)]
struct TreeCache {
    path: String,
    saved_at: u64,
    root: core::SizeNode,
    #[serde(default)]
    largest: Vec<core::LargeFile>,
}

/// Previous scan result for instant display; None if never scanned.
/// Showing the cache is not a scan — rescanning is a button press.
#[tauri::command]
fn cache_load(path: String) -> Option<serde_json::Value> {
    let expanded = core::expand_home(path.trim());
    let key_path = expanded.to_string_lossy().into_owned();
    let text = std::fs::read_to_string(cache_file(&key_path)).ok()?;
    let cache: TreeCache = serde_json::from_str(&text).ok()?;
    if cache.path != key_path {
        return None;
    }
    Some(serde_json::json!({
        "saved_at": cache.saved_at,
        "root": serde_json::to_value(&cache.root).ok()?,
        "largest": serde_json::to_value(&cache.largest).ok()?,
    }))
}

fn cache_save(path: &str, root: &core::SizeNode, largest: &[core::LargeFile]) {
    let file = cache_file(path);
    if let Some(parent) = file.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let cache = TreeCache {
        path: path.to_string(),
        saved_at: now_secs(),
        root: root.clone(),
        largest: largest.to_vec(),
    };
    if let Ok(text) = serde_json::to_string(&cache) {
        let _ = std::fs::write(&file, text);
    }
    // Keep at most 50 cached scans, oldest out first.
    if let Some(dir) = file.parent() {
        if let Ok(rd) = std::fs::read_dir(dir) {
            let mut files: Vec<(SystemTime, PathBuf)> = rd
                .flatten()
                .filter_map(|e| {
                    let modified = e.metadata().ok()?.modified().ok()?;
                    Some((modified, e.path()))
                })
                .collect();
            if files.len() > 50 {
                files.sort();
                for (_, old) in files.iter().take(files.len() - 50) {
                    let _ = std::fs::remove_file(old);
                }
            }
        }
    }
}

/// Start a background scan. Returns a job id immediately; poll
/// scan_status. Any still-running scan is cancelled first so two
/// whole-disk walks never pile up in memory.
#[tauri::command]
fn scan_start(state: tauri::State<ScanJobs>, path: String) -> Result<String, String> {
    let trimmed = path.trim().to_string();
    if trimmed.is_empty() {
        return Err("choose a folder first".into());
    }
    let expanded = core::expand_home(&trimmed);
    if std::fs::symlink_metadata(&expanded).is_err() {
        return Err(format!("path does not exist: {}", expanded.display()));
    }
    let scan_path = expanded.to_string_lossy().into_owned();
    let limits = load_settings().limits();
    let job = Arc::new(ScanJob {
        ctx: Arc::new(core::ScanCtx::new(limits)),
        state: Mutex::new("running".into()),
        error: Mutex::new(String::new()),
        partial: Mutex::new(None),
        result: Mutex::new(None),
    });
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let id = format!(
        "scan-{}-{}-{}",
        std::process::id(),
        now_secs() * 1000
            + SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.subsec_millis() as u64)
                .unwrap_or(0),
        SEQ.fetch_add(1, Ordering::Relaxed)
    );
    {
        let mut map = state.jobs.lock().unwrap();
        for other in map.values() {
            if *other.state.lock().unwrap() == "running" {
                other.ctx.cancel();
            }
        }
        if map.len() > 8 {
            map.retain(|_, j| *j.state.lock().unwrap() == "running");
        }
        map.insert(id.clone(), job.clone());
    }
    std::thread::spawn(move || {
        let ctx = job.ctx.clone();
        let job_for_partial = job.clone();
        let mut last_partial = Instant::now() - Duration::from_millis(300);
        let result = core::scan_with_partials(&scan_path, &ctx, move |partial| {
            // Cloning the partial tree per top-level folder is O(n^2)
            // on huge top levels; publish at most every 250 ms
            // (the UI polls at 300 ms anyway), as in the original.
            if last_partial.elapsed() < Duration::from_millis(250) {
                return;
            }
            last_partial = Instant::now();
            *job_for_partial.partial.lock().unwrap() = Some(partial);
        });
        match result {
            Ok(root) => {
                if ctx.cancelled() {
                    *job.state.lock().unwrap() = "cancelled".into();
                    return;
                }
                let largest = ctx.largest_files();
                cache_save(&scan_path, &root, &largest);
                *job.result.lock().unwrap() = Some(root);
                *job.state.lock().unwrap() = "done".into();
            }
            Err(e) => {
                *job.error.lock().unwrap() = e;
                *job.state.lock().unwrap() = "error".into();
            }
        }
    });
    Ok(id)
}

#[derive(Serialize)]
struct ScanStatus {
    state: String,
    files: u64,
    dirs: u64,
    bytes: u64,
    errors: u64,
    current: String,
    error: String,
    truncated: bool,
    partial: Option<core::SizeNode>,
    result: Option<core::SizeNode>,
    largest: Vec<core::LargeFile>,
}

#[tauri::command]
fn scan_status(state: tauri::State<ScanJobs>, job_id: String) -> Result<ScanStatus, String> {
    let job = state
        .jobs
        .lock()
        .unwrap()
        .get(&job_id)
        .cloned()
        .ok_or_else(|| "scan job not found".to_string())?;
    let job_state = job.state.lock().unwrap().clone();
    let error = job.error.lock().unwrap().clone();
    let partial = job.partial.lock().unwrap().clone();
    let result = job.result.lock().unwrap().clone();
    Ok(ScanStatus {
        largest: if job_state == "running" {
            Vec::new()
        } else {
            job.ctx.largest_files()
        },
        state: job_state,
        files: job.ctx.files.load(Ordering::Relaxed),
        dirs: job.ctx.dirs.load(Ordering::Relaxed),
        bytes: job.ctx.bytes.load(Ordering::Relaxed),
        errors: job.ctx.errors.load(Ordering::Relaxed),
        current: job.ctx.current(),
        error,
        truncated: job.ctx.truncated.load(Ordering::Relaxed),
        partial,
        result,
    })
}

#[tauri::command]
fn scan_cancel(state: tauri::State<ScanJobs>, job_id: String) -> Result<(), String> {
    if let Some(job) = state.jobs.lock().unwrap().get(&job_id) {
        job.ctx.cancel();
    }
    Ok(())
}

// ---------- folder picker (kdialog / zenity, as in OMA-FastCopy) ----------

fn which(bin: &str) -> bool {
    Command::new("sh")
        .args(["-c", &format!("command -v {bin}")])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn run_cmd(argv: &[String]) -> Result<String, String> {
    match Command::new(&argv[0]).args(&argv[1..]).output() {
        Ok(out) if out.status.success() => Ok(String::from_utf8_lossy(&out.stdout).to_string()),
        Ok(out) => Err(String::from_utf8_lossy(&out.stderr).trim().to_string()),
        Err(e) => Err(format!("{}: {e}", argv[0])),
    }
}

/// Folder picker via kdialog (KDE) or zenity. None = user cancelled.
/// Picking a folder does not scan it — Scan is a separate button.
#[tauri::command]
async fn pick_folder(current: String) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let start = if PathBuf::from(&current).is_dir() {
            current.clone()
        } else {
            core::home_dir().to_string_lossy().into_owned()
        };
        if which("kdialog") {
            return match run_cmd(&["kdialog".into(), "--getexistingdirectory".into(), start]) {
                Ok(out) => {
                    let p = out.trim().to_string();
                    Ok(if p.is_empty() { None } else { Some(p) })
                }
                Err(_) => Ok(None),
            };
        }
        if which("zenity") {
            return match run_cmd(&[
                "zenity".into(),
                "--file-selection".into(),
                "--directory".into(),
                format!("--filename={start}/"),
            ]) {
                Ok(out) => {
                    let p = out.trim().to_string();
                    Ok(if p.is_empty() { None } else { Some(p) })
                }
                Err(_) => Ok(None),
            };
        }
        let install = if which("pacman") && !which("apt") {
            "sudo pacman -S kdialog"
        } else {
            "sudo apt install kdialog"
        };
        Err(format!(
            "No folder picker found (kdialog/zenity). Type or drop a path instead, or install: {install}"
        ))
    })
    .await
    .map_err(|e| e.to_string())?
}

// ---------- commands ----------

#[tauri::command]
fn get_state(initial: tauri::State<InitialPath>) -> StateView {
    state_view(&initial.0)
}

#[tauri::command]
fn save_settings(
    initial: tauri::State<InitialPath>,
    mut settings: core::Settings,
) -> Result<StateView, String> {
    settings.normalize();
    let dir = data_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    std::fs::write(settings_path(), text).map_err(|e| e.to_string())?;
    Ok(state_view(&initial.0))
}

/// Move to the freedesktop trash. The UI shows a preview and asks
/// for confirmation first; this is never a permanent delete.
#[tauri::command]
async fn trash_paths(paths: Vec<String>) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || core::trash(&paths))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn open_path(path: String) -> Result<(), String> {
    core::open_default(&path)
}

#[tauri::command]
fn open_parent(path: String) -> Result<(), String> {
    core::open_parent(&path)
}

#[tauri::command]
fn quit(app: tauri::AppHandle) {
    app.exit(0);
}

pub fn run() {
    // A folder passed by the file manager ("Open With") only
    // prefills the path box; it is never scanned automatically.
    let initial_path = std::env::args()
        .nth(1)
        .filter(|a| !a.starts_with('-'))
        .filter(|a| std::fs::symlink_metadata(core::expand_home(a)).is_ok())
        .unwrap_or_default();
    tauri::Builder::default()
        .manage(InitialPath(initial_path))
        .manage(ScanJobs::default())
        .invoke_handler(tauri::generate_handler![
            get_state,
            save_settings,
            pick_folder,
            scan_start,
            scan_status,
            scan_cancel,
            cache_load,
            trash_paths,
            open_path,
            open_parent,
            quit
        ])
        .run(tauri::generate_context!())
        .expect("error while running OMA-TreeSize");
}
