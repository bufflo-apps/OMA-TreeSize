//! OMA-TreeSize core: folder size tree scan, largest files, trash.
//!
//! Split out of BuffloExplorer v29's TreeSize only
//! (`src-tauri/src/rclone_treesize.rs` treesize part + explorer-core
//! trash/open/home helpers). FTP/SSH/Dock/backup/BuildTest/bookmarks
//! are not here. No Tauri dependency, so this crate is unit-tested
//! headlessly.
//!
//! Memory caps (hard, from v1): children are materialised only to
//! `max_depth`, at most `children_cap` children per folder, at most
//! `max_nodes` tree nodes in total, and at most `large_cap` largest
//! files are kept. Below/over those caps the walk still counts the
//! real size — only the displayed tree is cut, and the node says so
//! (`truncated`). Symlinks are never followed.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub type R<T> = Result<T, String>;
fn err<T>(e: impl std::fmt::Display) -> R<T> {
    Err(e.to_string())
}

// ---------- settings ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub theme: String,
    pub lang: String,
    /// Last folder the user scanned (prefilled next time; never
    /// auto-scanned — only its cached result may be shown).
    pub last_path: String,
    pub max_depth: u32,
    pub children_cap: usize,
    pub large_cap: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "caramel".into(),
            lang: "en".into(),
            last_path: String::new(),
            max_depth: 8,
            children_cap: 200,
            large_cap: 200,
        }
    }
}

impl Settings {
    pub fn normalize(&mut self) {
        if self.theme.trim().is_empty() {
            self.theme = "caramel".into();
        }
        if self.lang != "ko" {
            self.lang = "en".into();
        }
        self.max_depth = self.max_depth.clamp(1, 12);
        self.children_cap = self.children_cap.clamp(10, 1000);
        self.large_cap = self.large_cap.clamp(10, 1000);
    }
    pub fn limits(&self) -> ScanLimits {
        ScanLimits {
            max_depth: self.max_depth,
            children_cap: self.children_cap,
            large_cap: self.large_cap,
            ..ScanLimits::default()
        }
    }
}

// ---------- scan types ----------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScanLimits {
    pub max_depth: u32,
    pub children_cap: usize,
    pub large_cap: usize,
    /// Total materialised tree nodes; over this, sizes still count
    /// but no more nodes are kept in memory.
    pub max_nodes: u64,
}

impl Default for ScanLimits {
    fn default() -> Self {
        Self {
            max_depth: 8,
            children_cap: 200,
            large_cap: 200,
            max_nodes: 250_000,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SizeNode {
    pub name: String,
    pub path: String,
    /// Real subtree size in bytes, even when children are cut.
    pub size: u64,
    pub is_dir: bool,
    /// Files in this subtree.
    pub files: u64,
    /// Folders in this subtree, including this one when it is a folder.
    pub dirs: u64,
    /// True when the child list was cut (depth, per-folder cap or the
    /// node budget). The size above is still the real total.
    #[serde(default)]
    pub truncated: bool,
    pub children: Vec<SizeNode>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LargeFile {
    pub name: String,
    pub path: String,
    pub size: u64,
}

#[derive(Default)]
struct LargeState {
    items: Vec<LargeFile>,
    /// Files at or below this size cannot enter once the list is full.
    threshold: u64,
}

/// Shared scan state: cancel flag, live counters, current folder and
/// the capped largest-files list. The shell polls this for progress.
pub struct ScanCtx {
    cancel: AtomicBool,
    pub files: AtomicU64,
    pub dirs: AtomicU64,
    pub bytes: AtomicU64,
    pub errors: AtomicU64,
    nodes: AtomicU64,
    pub truncated: AtomicBool,
    current: Mutex<String>,
    large: Mutex<LargeState>,
    pub limits: ScanLimits,
}

impl Default for ScanCtx {
    fn default() -> Self {
        Self::new(ScanLimits::default())
    }
}

impl ScanCtx {
    pub fn new(limits: ScanLimits) -> Self {
        Self {
            cancel: AtomicBool::new(false),
            files: AtomicU64::new(0),
            dirs: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            errors: AtomicU64::new(0),
            nodes: AtomicU64::new(0),
            truncated: AtomicBool::new(false),
            current: Mutex::new(String::new()),
            large: Mutex::new(LargeState::default()),
            limits,
        }
    }
    pub fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
    pub fn current(&self) -> String {
        self.current.lock().unwrap().clone()
    }
    fn note_current(&self, p: &Path) {
        // Cheap throttle, same as the original: only when the folder
        // counter crosses a multiple of 256.
        if self.dirs.load(Ordering::Relaxed) % 256 == 0 {
            if let Ok(mut c) = self.current.lock() {
                *c = p.to_string_lossy().into_owned();
            }
        }
    }
    fn note_file(&self, p: &Path, size: u64) {
        self.files.fetch_add(1, Ordering::Relaxed);
        self.bytes.fetch_add(size, Ordering::Relaxed);
        let cap = self.limits.large_cap.max(1);
        let mut st = self.large.lock().unwrap();
        if st.items.len() >= cap && size <= st.threshold {
            return;
        }
        st.items.push(LargeFile {
            name: p
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| p.to_string_lossy().into_owned()),
            path: p.to_string_lossy().into_owned(),
            size,
        });
        // Compact in batches so a huge disk never grows this list:
        // at most 2*cap entries exist at any moment.
        if st.items.len() >= cap * 2 {
            st.items.sort_by(|a, b| b.size.cmp(&a.size));
            st.items.truncate(cap);
            st.threshold = st.items.last().map(|f| f.size).unwrap_or(0);
        }
    }
    /// Largest files seen so far, biggest first, at most large_cap.
    pub fn largest_files(&self) -> Vec<LargeFile> {
        let mut items = self.large.lock().unwrap().items.clone();
        items.sort_by(|a, b| b.size.cmp(&a.size));
        items.truncate(self.limits.large_cap.max(1));
        items
    }
    fn over_node_budget(&self) -> bool {
        self.nodes.load(Ordering::Relaxed) >= self.limits.max_nodes
    }
    fn claim_node(&self) -> bool {
        let n = self.nodes.fetch_add(1, Ordering::Relaxed) + 1;
        if n > self.limits.max_nodes {
            self.truncated.store(true, Ordering::Relaxed);
            false
        } else {
            true
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Totals {
    size: u64,
    files: u64,
    dirs: u64,
}

impl Totals {
    fn add(&mut self, other: Totals) {
        self.size = self.size.saturating_add(other.size);
        self.files = self.files.saturating_add(other.files);
        self.dirs = self.dirs.saturating_add(other.dirs);
    }
}

/// Walk for the real size without keeping nodes (below max_depth or
/// over the node budget). Symlinks count as their own link size and
/// are not followed, same as the original.
fn walk_size_ctx(p: &Path, ctx: &ScanCtx) -> Totals {
    if ctx.cancelled() {
        return Totals::default();
    }
    let md = fs::symlink_metadata(p);
    let is_dir = md.as_ref().map(|m| m.is_dir()).unwrap_or(false);
    if !is_dir {
        let n = md.map(|m| m.len()).unwrap_or(0);
        ctx.note_file(p, n);
        return Totals {
            size: n,
            files: 1,
            dirs: 0,
        };
    }
    ctx.dirs.fetch_add(1, Ordering::Relaxed);
    ctx.note_current(p);
    let mut total = Totals {
        size: 0,
        files: 0,
        dirs: 1,
    };
    match fs::read_dir(p) {
        Ok(rd) => {
            for e in rd.flatten() {
                if ctx.cancelled() {
                    break;
                }
                total.add(walk_size_ctx(&e.path(), ctx));
            }
        }
        Err(_) => {
            ctx.errors.fetch_add(1, Ordering::Relaxed);
        }
    }
    total
}

fn node_name(p: &Path) -> String {
    p.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.to_string_lossy().into_owned())
}

fn dir_size_ctx(p: &Path, depth: u32, ctx: &ScanCtx) -> SizeNode {
    let md = fs::symlink_metadata(p);
    let is_dir = md.as_ref().map(|m| m.is_dir()).unwrap_or(false);
    if !is_dir {
        let n = md.map(|m| m.len()).unwrap_or(0);
        ctx.claim_node();
        ctx.note_file(p, n);
        return SizeNode {
            name: node_name(p),
            path: p.to_string_lossy().into_owned(),
            size: n,
            is_dir: false,
            files: 1,
            dirs: 0,
            truncated: false,
            children: vec![],
        };
    }
    if depth >= ctx.limits.max_depth || !ctx.claim_node() {
        if depth >= ctx.limits.max_depth {
            ctx.truncated.store(true, Ordering::Relaxed);
        }
        let t = walk_size_ctx(p, ctx);
        return SizeNode {
            name: node_name(p),
            path: p.to_string_lossy().into_owned(),
            size: t.size,
            is_dir: true,
            files: t.files,
            dirs: t.dirs,
            truncated: true,
            children: vec![],
        };
    }
    ctx.dirs.fetch_add(1, Ordering::Relaxed);
    ctx.note_current(p);
    let mut children = Vec::new();
    let mut total = Totals {
        size: 0,
        files: 0,
        dirs: 1,
    };
    let mut read_ok = true;
    match fs::read_dir(p) {
        Ok(rd) => {
            for e in rd.flatten() {
                if ctx.cancelled() {
                    break;
                }
                if ctx.over_node_budget() {
                    // Node budget spent: count the real size, keep
                    // no more nodes in memory.
                    ctx.truncated.store(true, Ordering::Relaxed);
                    let t = walk_size_ctx(&e.path(), ctx);
                    total.add(t);
                    continue;
                }
                let child = dir_size_ctx(&e.path(), depth + 1, ctx);
                total.size = total.size.saturating_add(child.size);
                total.files = total.files.saturating_add(child.files);
                total.dirs = total.dirs.saturating_add(child.dirs);
                children.push(child);
            }
        }
        Err(_) => {
            read_ok = false;
            ctx.errors.fetch_add(1, Ordering::Relaxed);
        }
    }
    children.sort_by(|a, b| b.size.cmp(&a.size));
    let truncated = !read_ok
        || children.len() > ctx.limits.children_cap
        || (ctx.over_node_budget() && total.files + total.dirs > children.len() as u64 + 1);
    if truncated && children.len() > ctx.limits.children_cap {
        ctx.truncated.store(true, Ordering::Relaxed);
    }
    children.truncate(ctx.limits.children_cap);
    SizeNode {
        name: node_name(p),
        path: p.to_string_lossy().into_owned(),
        size: total.size,
        is_dir: true,
        files: total.files,
        dirs: total.dirs,
        truncated,
        children,
    }
}

/// Scan one folder/file into a size tree. Runs on the caller's thread;
/// the shell runs it in the background and polls `ctx` for progress.
pub fn scan_path(path: &str, ctx: &ScanCtx) -> R<SizeNode> {
    let p = expand_home(path);
    if fs::symlink_metadata(&p).is_err() {
        return err(format!("path does not exist: {}", p.display()));
    }
    Ok(dir_size_ctx(&p, 0, ctx))
}

/// Scan like the original background job: top-level children one by
/// one, calling `on_partial` with the tree so far (throttled by the
/// caller through the returned partials). Returns the finished tree.
pub fn scan_with_partials<F: FnMut(SizeNode)>(
    path: &str,
    ctx: &ScanCtx,
    mut on_partial: F,
) -> R<SizeNode> {
    let p = expand_home(path);
    let md =
        fs::symlink_metadata(&p).map_err(|_| format!("path does not exist: {}", p.display()))?;
    if !md.is_dir() {
        return Ok(dir_size_ctx(&p, 0, ctx));
    }
    ctx.dirs.fetch_add(1, Ordering::Relaxed);
    let rd = fs::read_dir(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    let entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    let mut children: Vec<SizeNode> = Vec::new();
    let mut total = Totals {
        size: 0,
        files: 0,
        dirs: 1,
    };
    for child_path in entries {
        if ctx.cancelled() {
            break;
        }
        let child = dir_size_ctx(&child_path, 1, ctx);
        total.size = total.size.saturating_add(child.size);
        total.files = total.files.saturating_add(child.files);
        total.dirs = total.dirs.saturating_add(child.dirs);
        children.push(child);
        let mut partial_children = children.clone();
        partial_children.sort_by(|a, b| b.size.cmp(&a.size));
        partial_children.truncate(ctx.limits.children_cap);
        on_partial(SizeNode {
            name: node_name(&p),
            path: p.to_string_lossy().into_owned(),
            size: total.size,
            is_dir: true,
            files: total.files,
            dirs: total.dirs,
            truncated: children.len() > ctx.limits.children_cap,
            children: partial_children,
        });
    }
    children.sort_by(|a, b| b.size.cmp(&a.size));
    let truncated = children.len() > ctx.limits.children_cap;
    children.truncate(ctx.limits.children_cap);
    Ok(SizeNode {
        name: node_name(&p),
        path: p.to_string_lossy().into_owned(),
        size: total.size,
        is_dir: true,
        files: total.files,
        dirs: total.dirs,
        truncated,
        children,
    })
}

/// Re-sort every child list in the tree. Modes: "size-desc" (default),
/// "size-asc", "name-asc", "name-desc", "files-desc".
pub fn sort_tree(node: &mut SizeNode, mode: &str) {
    match mode {
        "size-asc" => node.children.sort_by(|a, b| a.size.cmp(&b.size)),
        "name-asc" => node
            .children
            .sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
        "name-desc" => node
            .children
            .sort_by(|a, b| b.name.to_lowercase().cmp(&a.name.to_lowercase())),
        "files-desc" => node.children.sort_by(|a, b| b.files.cmp(&a.files)),
        _ => node.children.sort_by(|a, b| b.size.cmp(&a.size)),
    }
    for c in node.children.iter_mut() {
        sort_tree(c, mode);
    }
}

/// Percent of the scan total, 0..=100 (original tsPct).
pub fn percent(size: u64, total: u64) -> f64 {
    if total == 0 {
        return 0.0;
    }
    (size as f64 / total as f64 * 100.0).clamp(0.0, 100.0)
}

pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    let mut v = bytes as f64;
    let mut i = 0;
    while v >= 1024.0 && i < UNITS.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{:.0} {}", v, UNITS[i])
    } else if v >= 100.0 {
        format!("{:.0} {}", v, UNITS[i])
    } else if v >= 10.0 {
        format!("{:.1} {}", v, UNITS[i])
    } else {
        format!("{:.2} {}", v, UNITS[i])
    }
}

/// FNV-1a cache file key (original; only a file name, not a hash).
pub fn cache_key(path: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in path.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

// ---------- paths / places ----------

pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

pub fn expand_home(p: &str) -> PathBuf {
    if p == "~" {
        return home_dir();
    }
    if let Some(rest) = p.strip_prefix("~/") {
        return home_dir().join(rest);
    }
    PathBuf::from(p)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub name: String,
    pub path: String,
    pub kind: String,
}

/// Quick-pick folders: home, XDG folders that exist (English and
/// Korean names), root and mounted drives. Listing only — nothing is
/// scanned until the user presses Scan.
pub fn places() -> Vec<Place> {
    let home = home_dir();
    let mut out = vec![Place {
        name: "Home".into(),
        path: home.to_string_lossy().into(),
        kind: "home".into(),
    }];
    for (name, sub, ko) in [
        ("Desktop", "Desktop", "바탕 화면"),
        ("Downloads", "Downloads", "다운로드"),
        ("Documents", "Documents", "문서"),
        ("Pictures", "Pictures", "사진"),
        ("Videos", "Videos", "비디오"),
        ("Music", "Music", "음악"),
    ] {
        for cand in [sub, ko] {
            let p = home.join(cand);
            if p.is_dir() {
                out.push(Place {
                    name: name.into(),
                    path: p.to_string_lossy().into(),
                    kind: "folder".into(),
                });
                break;
            }
        }
    }
    out.push(Place {
        name: "/".into(),
        path: "/".into(),
        kind: "drive".into(),
    });
    let user = std::env::var("USER").unwrap_or_default();
    for base in [
        format!("/run/media/{user}"),
        format!("/media/{user}"),
        "/mnt".to_string(),
    ] {
        if let Ok(rd) = fs::read_dir(&base) {
            for e in rd.flatten() {
                if e.path().is_dir() {
                    out.push(Place {
                        name: e.file_name().to_string_lossy().into_owned(),
                        path: e.path().to_string_lossy().into(),
                        kind: "drive".into(),
                    });
                }
            }
        }
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out.dedup_by(|a, b| a.path == b.path);
    // Home stays first even after the sort above would move it.
    out.sort_by_key(|p| if p.kind == "home" { 0 } else { 1 });
    out
}

// ---------- open / trash (from explorer-core) ----------

/// Open a file/folder with the desktop default app (xdg-open).
pub fn open_default(path: &str) -> R<()> {
    let p = expand_home(path);
    if fs::symlink_metadata(&p).is_err() {
        return err(format!("path does not exist: {}", p.display()));
    }
    let mut cmd = if cfg!(target_os = "macos") {
        Command::new("open")
    } else {
        Command::new("xdg-open")
    };
    let mut child = cmd
        .arg(&p)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    // Reap in a thread so xdg-open does not leave zombies.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// Open the folder containing `path` in the file manager.
pub fn open_parent(path: &str) -> R<()> {
    let p = expand_home(path);
    let parent = if p.is_dir() {
        p.clone()
    } else {
        p.parent().map(|x| x.to_path_buf()).unwrap_or(p.clone())
    };
    open_default(&parent.to_string_lossy())
}

fn unique_dest(dir: &Path, name: &str) -> PathBuf {
    let mut cand = dir.join(name);
    if !cand.exists() {
        return cand;
    }
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s.to_string(), format!(".{e}")),
        _ => (name.to_string(), String::new()),
    };
    for i in 2..10000 {
        cand = dir.join(format!("{stem} ({i}){ext}"));
        if !cand.exists() {
            return cand;
        }
    }
    cand
}

fn remove_path(p: &Path) -> R<()> {
    if p.is_dir() && !p.is_symlink() {
        fs::remove_dir_all(p)
    } else {
        fs::remove_file(p)
    }
    .map_err(|e| e.to_string())
}

fn copy_recursive(src: &Path, dest: &Path) -> R<()> {
    let meta = fs::symlink_metadata(src).map_err(|e| e.to_string())?;
    if meta.file_type().is_symlink() {
        #[cfg(unix)]
        {
            let target = fs::read_link(src).map_err(|e| e.to_string())?;
            std::os::unix::fs::symlink(&target, dest).map_err(|e| e.to_string())?;
            return Ok(());
        }
        #[cfg(not(unix))]
        return err("symlink copy unsupported");
    }
    if meta.is_dir() {
        fs::create_dir_all(dest).map_err(|e| e.to_string())?;
        for e in fs::read_dir(src).map_err(|e| e.to_string())?.flatten() {
            copy_recursive(&e.path(), &dest.join(e.file_name()))?;
        }
        Ok(())
    } else if meta.is_file() {
        fs::copy(src, dest).map_err(|e| e.to_string())?;
        Ok(())
    } else {
        // FIFO/device/socket — opening would block forever.
        err(format!("special file is not copied: {}", src.display()))
    }
}

/// Guard for trash: never the root, never the home folder itself,
/// never an empty/missing path. The UI still shows a preview and
/// asks for confirmation before calling this.
pub fn trash_guard(path: &str) -> R<PathBuf> {
    let p = expand_home(path.trim());
    if path.trim().is_empty() {
        return err("empty path");
    }
    if p == Path::new("/") {
        return err("refusing to trash /");
    }
    if p == home_dir() {
        return err("refusing to trash the home folder itself");
    }
    if fs::symlink_metadata(&p).is_err() {
        return err(format!("path does not exist: {}", p.display()));
    }
    Ok(p)
}

/// Freedesktop trash: ~/.local/share/Trash/{files,info}. Never
/// permanent. Returns where each item landed in the trash.
pub fn trash(paths: &[String]) -> R<Vec<String>> {
    let base = home_dir().join(".local/share/Trash");
    let files = base.join("files");
    let info = base.join("info");
    fs::create_dir_all(&files).map_err(|e| e.to_string())?;
    fs::create_dir_all(&info).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for p in paths {
        let src = trash_guard(p)?;
        let abs = if src.is_absolute() {
            src.clone()
        } else {
            std::env::current_dir().unwrap_or_default().join(&src)
        };
        let name = abs
            .file_name()
            .ok_or("bad path")?
            .to_string_lossy()
            .into_owned();
        let target = unique_dest(&files, &name);
        let tname = target.file_name().unwrap().to_string_lossy().into_owned();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let info_text = format!(
            "[Trash Info]\nPath={}\nDeletionDate={}\n",
            percent_encode_path(&abs.to_string_lossy()),
            iso_from_unix(now as i64)
        );
        fs::write(info.join(format!("{tname}.trashinfo")), info_text).map_err(|e| e.to_string())?;
        if fs::rename(&abs, &target).is_err() {
            copy_recursive(&abs, &target)?;
            remove_path(&abs)?;
        }
        out.push(target.to_string_lossy().into_owned());
    }
    Ok(out)
}

fn percent_encode_path(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Minimal UTC ISO-8601 from unix seconds (no chrono dependency).
pub fn iso_from_unix(secs: i64) -> String {
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let (h, mi, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    // civil from days (Howard Hinnant's algorithm)
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}")
}
