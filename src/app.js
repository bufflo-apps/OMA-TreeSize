"use strict";
const invoke = window.__TAURI__?.core?.invoke;
const listen = window.__TAURI__?.event?.listen;
const DEMO = !invoke;

const THEMES = ["black","dark-green","navy","dark-gray","caramel","light-gray","slate","beige-pink","lavender","clean-white"];
const THEME_LABELS = {black:"Black","dark-green":"Dark Green",navy:"Navy","dark-gray":"Dark Gray",
  caramel:"Cafe Caramel","light-gray":"Light Gray",slate:"Slate Blue","beige-pink":"Beige Pink",
  lavender:"Lavender","clean-white":"Clean White"};

const I18N = {
  en:{menuFile:"File",menuEdit:"Edit",menuTools:"Tools",menuHelp:"Help",
    browse:"Choose folder…",browseBtn:"Browse…",scan:"Scan",rescan:"Rescan",quit:"Quit",
    copyPath:"Copy selected path",copySummary:"Copy summary",settings:"Settings",about:"About",close:"Close",
    manualOnly:"Manual scan only — nothing runs on its own",
    folder:"Folder",cancelScan:"Cancel scan",sort:"Sort",
    sortSizeDesc:"Size, biggest first",sortSizeAsc:"Size, smallest first",
    sortNameAsc:"Name A–Z",sortNameDesc:"Name Z–A",sortFiles:"File count",
    filterPh:"Filter items…",pathPh:"/home/user or ~/Downloads",
    scanHint:"Pick a folder and press Scan. Nothing is scanned automatically; the previous result for a folder is shown from cache until you press Scan again. You can also drop a folder onto this window.",
    treeTab:"Folder tree",largestTab:"Largest files",
    treeHead:"Folders · % of total",
    filesHead:(name)=>`${name} — files & folders · % of total`,
    open:"Open",openParent:"Open containing folder",trash:"Move to Trash…",
    largeMin:"At least",
    largestHint:"The biggest files found during the scan (capped list, biggest first). Double-click opens; right-click for Open / containing folder / Trash.",
    trashTitle:"Move to Trash?",
    trashHint:"Preview first: this is what will move to the Trash. It is not a permanent delete — you can restore it from the Trash. Nothing else is touched.",
    thPath:"Path",thSize:"Size",thKind:"Kind",kindFolder:"Folder",kindFile:"File",
    cancel:"Cancel",trashConfirm:"Move to Trash",
    theme:"Theme",language:"Language",saveClose:"Save & Close",
    maxDepth:"Tree depth",childrenCap:"Children per folder (max)",largeCap:"Largest files kept (max)",
    capsHint:"These caps bound memory on huge disks. Sizes stay exact even where the displayed tree is cut; the summary says when that happened. Changes apply to the next scan.",
    settingsSaved:"Settings saved",dataFile:"Settings file: ",
    aboutText:"Folder size tree for Linux, split out of BuffloExplorer's TreeSize. Pick a folder, press Scan, and see folders and files sorted by size with % of the total and bars, plus the largest files found. Scans run in the background with progress and cancel; finished folders appear as they complete, and the previous result is shown from cache until you rescan. Nothing scans automatically. Delete means Move to Trash after a preview and confirmation — never permanent. Symlinks are not followed.",
    emptyTree:"No scan yet.\nPick a folder above and press Scan.",
    emptyFiles:"Nothing to show here.",
    noCache:(p)=>`No previous result for ${p}. Press Scan to measure it.`,
    cachedNote:(when)=>`Previous scan result (${when}). Not rescanned automatically — press Rescan for current sizes.`,
    scanning:(p)=>`Scanning ${p}…`,
    scanCounts:(f,d,b)=>`${f} files · ${d} folders · ${b} so far`,
    scanDone:(p,total,f,d)=>`Scan complete: ${p} — ${total} · ${f} files · ${d} folders`,
    scanCancelled:(b)=>`Scan cancelled. Showing finished folders only (${b} so far).`,
    scanFailed:"Scan failed",
    errorsNote:(n)=>`${n} place(s) could not be read (permission) — sizes there are missing.`,
    truncatedNote:"The displayed tree was cut by the depth/caps in Settings; totals are still exact.",
    summary:(total,f,d)=>`Total <b>${total}</b> · ${f} files · ${d} folders`,
    largestCount:(shown,total)=>`${shown} of ${total} largest file(s) shown`,
    largestEmpty:"No largest files yet — run a scan first.",
    selectFirst:"Select an item first.",
    cannotTrashRoot:"The scan root itself cannot be moved to Trash from here. Scan its parent folder instead.",
    trashed:(name)=>`Moved to Trash: ${name}. Press Rescan to refresh sizes.`,
    opened:(p)=>`Opened: ${p}`,
    copied:"Copied",copyFailed:"Copy failed",failed:"Failed",
    ctxOpen:"Open",ctxOpenParent:"Open containing folder",ctxScanThis:"Scan this folder",
    ctxCopyPath:"Copy path",ctxTrash:"Move to Trash…",
    demoNote:"Demo preview (not connected to the desktop) — sizes are made up",
    dropped:(p)=>`Folder set from drop: ${p}. Press Scan to measure it.`},
  ko:{menuFile:"파일",menuEdit:"편집",menuTools:"도구",menuHelp:"도움말",
    browse:"폴더 선택…",browseBtn:"찾아보기…",scan:"스캔",rescan:"다시 스캔",quit:"종료",
    copyPath:"선택 경로 복사",copySummary:"요약 복사",settings:"설정",about:"정보",close:"닫기",
    manualOnly:"수동 스캔 전용 — 자동으로 실행되지 않아요",
    folder:"폴더",cancelScan:"스캔 취소",sort:"정렬",
    sortSizeDesc:"크기 큰 순",sortSizeAsc:"크기 작은 순",
    sortNameAsc:"이름 A–Z",sortNameDesc:"이름 Z–A",sortFiles:"파일 개수 순",
    filterPh:"항목 필터…",pathPh:"/home/user 또는 ~/Downloads",
    scanHint:"폴더를 고르고 스캔을 누르세요. 자동으로 스캔하지 않으며, 이전 결과는 캐시로 보여주고 다시 스캔을 눌러야 새로 측정해요. 폴더를 창에 끌어다 놓아도 돼요.",
    treeTab:"폴더 트리",largestTab:"큰 파일",
    treeHead:"폴더 · 전체 대비 %",
    filesHead:(name)=>`${name} 안의 파일·폴더 · 전체 대비 %`,
    open:"열기",openParent:"들어 있는 폴더 열기",trash:"휴지통으로 이동…",
    largeMin:"최소 크기",
    largestHint:"스캔 중 찾은 가장 큰 파일들이에요 (상한 있는 목록, 큰 순). 더블클릭하면 열리고, 우클릭하면 열기/들어 있는 폴더/휴지통 메뉴가 나와요.",
    trashTitle:"휴지통으로 이동할까요?",
    trashHint:"미리보기예요: 아래 항목이 휴지통으로 이동해요. 영구 삭제가 아니라 휴지통에서 복원할 수 있고, 다른 것은 건드리지 않아요.",
    thPath:"경로",thSize:"크기",thKind:"종류",kindFolder:"폴더",kindFile:"파일",
    cancel:"취소",trashConfirm:"휴지통으로 이동",
    theme:"테마",language:"언어",saveClose:"저장하고 닫기",
    maxDepth:"트리 깊이",childrenCap:"폴더당 자식 최대",largeCap:"큰 파일 보관 최대",
    capsHint:"이 상한이 큰 디스크에서도 메모리를 제한해요. 표시 트리가 잘려도 크기는 정확하고, 잘렸으면 요약에 표시해요. 변경은 다음 스캔부터 적용돼요.",
    settingsSaved:"설정을 저장했어요",dataFile:"설정 파일: ",
    aboutText:"리눅스 폴더 용량 트리예요. BuffloExplorer의 TreeSize만 분리했어요. 폴더를 고르고 스캔을 누르면 폴더·파일을 크기 순으로 전체 대비 %와 막대와 함께 보여주고, 큰 파일 목록도 보여줘요. 스캔은 백그라운드에서 진행 상태와 취소와 함께 돌고, 끝난 폴더부터 나타나며, 이전 결과는 다시 스캔하기 전까지 캐시로 보여줘요. 자동으로 스캔하지 않아요. 삭제는 미리보기와 확인 뒤 휴지통 이동이며 영구 삭제는 없어요. 심볼릭 링크는 따라가지 않아요.",
    emptyTree:"아직 스캔하지 않았어요.\n위에서 폴더를 고르고 스캔을 누르세요.",
    emptyFiles:"여기에 표시할 항목이 없어요.",
    noCache:(p)=>`${p}의 이전 결과가 없어요. 스캔을 눌러 측정하세요.`,
    cachedNote:(when)=>`이전 스캔 결과예요 (${when}). 자동 재스캔은 안 해요 — 최신 크기는 다시 스캔을 누르세요.`,
    scanning:(p)=>`스캔 중… ${p}`,
    scanCounts:(f,d,b)=>`파일 ${f}개 · 폴더 ${d}개 · 지금까지 ${b}`,
    scanDone:(p,total,f,d)=>`스캔 완료: ${p} — ${total} · 파일 ${f}개 · 폴더 ${d}개`,
    scanCancelled:(b)=>`스캔을 취소했어요. 끝난 폴더까지만 보여줘요 (지금까지 ${b}).`,
    scanFailed:"스캔 실패",
    errorsNote:(n)=>`못 읽은 곳 ${n}곳 (권한) — 그곳 크기는 빠져 있어요.`,
    truncatedNote:"표시 트리는 설정의 깊이/상한으로 잘렸어요. 합계는 그래도 정확해요.",
    summary:(total,f,d)=>`전체 <b>${total}</b> · 파일 ${f}개 · 폴더 ${d}개`,
    largestCount:(shown,total)=>`큰 파일 ${total}개 중 ${shown}개 표시`,
    largestEmpty:"아직 큰 파일 목록이 없어요 — 먼저 스캔하세요.",
    selectFirst:"먼저 항목을 선택하세요.",
    cannotTrashRoot:"스캔 루트 자체는 여기서 휴지통으로 보낼 수 없어요. 상위 폴더를 스캔하세요.",
    trashed:(name)=>`휴지통으로 이동했어요: ${name}. 크기를 새로 보려면 다시 스캔하세요.`,
    opened:(p)=>`열었어요: ${p}`,
    copied:"복사했어요",copyFailed:"복사에 실패했어요",failed:"실패했어요",
    ctxOpen:"열기",ctxOpenParent:"들어 있는 폴더 열기",ctxScanThis:"이 폴더 스캔",
    ctxCopyPath:"경로 복사",ctxTrash:"휴지통으로 이동…",
    demoNote:"데모 미리보기 (데스크톱과 연결 안 됨) — 크기는 가짜예요",
    dropped:(p)=>`끌어다 놓은 폴더를 넣었어요: ${p}. 스캔을 눌러 측정하세요.`}
};

let settings = {theme:"caramel",lang:"en",last_path:"",max_depth:8,children_cap:200,large_cap:200};
let dataPathStr = "";
let places = [];
let root = null;              // SizeNode | null
let largest = [];             // LargeFile[]
let expanded = new Set();
let selFolderPath = "";       // folder shown on the right
let selItem = null;           // {path,name,size,is_dir}
let sortMode = "size-desc";
let tab = "tree";
let scanning = false;
let scanJobId = null;
let scanMeta = {errors:0, truncated:false, cachedAt:0};
const $ = (id) => document.getElementById(id);
const t = () => I18N[settings.lang === "ko" ? "ko" : "en"];
const esc = (s) => String(s ?? "").replace(/[&<>"']/g,
  (c) => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));

function fmtBytes(v) {
  const units = ["B","KB","MB","GB","TB","PB"];
  let i = 0;
  v = Number(v || 0);
  while (v >= 1024 && i < units.length - 1) { v /= 1024; i++; }
  if (i === 0) return `${Math.round(v)} ${units[i]}`;
  if (v >= 100) return `${v.toFixed(0)} ${units[i]}`;
  if (v >= 10) return `${v.toFixed(1)} ${units[i]}`;
  return `${v.toFixed(2)} ${units[i]}`;
}
const fmtCount = (n) => Number(n || 0).toLocaleString(settings.lang === "ko" ? "ko-KR" : "en-US");
function pct(size, total) {
  if (!total || total <= 0) return 0;
  return Math.min(100, Math.max(0, (size || 0) / total * 100));
}
function pctText(size, total) {
  const p = pct(size, total);
  if (p > 0 && p < 0.05) return "<0.1%";
  return p.toFixed(1) + "%";
}
function barHtml(size, total) {
  const w = pct(size, total);
  return `<div class="ts-bar"><i style="width:${w ? Math.max(0.5, w) : 0}%"></i></div>`;
}

function toast(msg) {
  const el = $("toast");
  el.textContent = msg;
  el.classList.remove("hidden");
  clearTimeout(toast._timer);
  toast._timer = setTimeout(() => el.classList.add("hidden"), 2800);
}
function showResult(kind, text) {
  const bar = $("resultBar");
  bar.className = "result " + kind;
  $("resultText").textContent = text;
  bar.classList.remove("hidden");
}
async function call(cmd, args) {
  if (DEMO) return null;
  return invoke(cmd, args);
}

// --- common progress status window (docked panel: partial results
// stay visible under it, indeterminate bar, no fake percent) ---
function progShow(title, item, count) {
  $("progTitle").textContent = title || "";
  const it = $("progItem");
  it.textContent = item || "";
  it.title = item || "";
  $("progCount").textContent = count || "";
  $("progPct").textContent = "";
  $("progPanel").classList.remove("hidden");
}
function progHide() { $("progPanel").classList.add("hidden"); }

// ---------- tree helpers ----------
function findNode(node, path) {
  if (!node) return null;
  if (node.path === path) return node;
  for (const c of node.children || []) {
    const hit = findNode(c, path);
    if (hit) return hit;
  }
  return null;
}
function sortedKids(node) {
  const kids = (node?.children || []).slice();
  switch (sortMode) {
    case "size-asc": kids.sort((a,b) => (a.size||0) - (b.size||0)); break;
    case "name-asc": kids.sort((a,b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase())); break;
    case "name-desc": kids.sort((a,b) => b.name.toLowerCase().localeCompare(a.name.toLowerCase())); break;
    case "files-desc": kids.sort((a,b) => (b.files||0) - (a.files||0)); break;
    default: kids.sort((a,b) => (b.size||0) - (a.size||0));
  }
  return kids;
}
function filterText() { return $("filterInput").value.trim().toLowerCase(); }
function matchesFilter(name, path) {
  const q = filterText();
  return !q || name.toLowerCase().includes(q) || path.toLowerCase().includes(q);
}

function rowHtml(node, total, depth, inTree) {
  const kids = inTree ? sortedKids(node).filter(c => c.is_dir) : [];
  const isExpanded = expanded.has(node.path);
  const indent = inTree ? Math.min(depth, 10) * 16 : 0;
  const icon = node.is_dir ? "📁" : "📄";
  const toggle = inTree && kids.length
    ? `<button class="ts-toggle" type="button" data-toggle="${esc(node.path)}" aria-label="toggle">${isExpanded ? "▾" : "▸"}</button>`
    : `<span class="ts-toggle-empty"></span>`;
  let html = `<div class="ts-node" style="margin-left:${indent}px">
    <div class="ts-row ${selItem && selItem.path === node.path ? "on" : ""}"
      data-path="${esc(node.path)}" data-dir="${node.is_dir ? 1 : 0}"
      data-name="${esc(node.name)}" data-size="${node.size || 0}"
      title="${esc(node.path)}">
      ${toggle}
      <span class="ts-name"><span>${icon}</span><span class="nm">${esc(node.name)}</span></span>
      <b class="ts-size">${fmtBytes(node.size)}</b>
      <span class="ts-pct">${pctText(node.size, total)}</span>
    </div>
    ${barHtml(node.size, total)}`;
  if (inTree && kids.length && isExpanded) {
    html += kids.slice(0, 200).map(c => rowHtml(c, total, depth + 1, true)).join("");
  }
  return html + "</div>";
}

function render() {
  const total = root ? (root.size || 0) : 0;
  // summary
  if (root) {
    let s = t().summary(fmtBytes(total), fmtCount(root.files), fmtCount(root.dirs));
    s += ` · ${esc(root.path)}`;
    if (scanMeta.cachedAt) {
      s += " · " + esc(t().cachedNote(new Date(scanMeta.cachedAt * 1000).toLocaleString()));
    }
    if (scanMeta.errors) s += " · " + esc(t().errorsNote(fmtCount(scanMeta.errors)));
    if (scanMeta.truncated || root.truncated) s += " · " + esc(t().truncatedNote);
    $("summary").innerHTML = s;
  } else {
    $("summary").textContent = "";
  }
  $("scanBtn").textContent = root ? t().rescan : t().scan;

  // tree (folders only, original layout)
  const treeBox = $("treeBox");
  if (!root) {
    treeBox.innerHTML = `<div class="ts-empty">${esc(t().emptyTree).replace(/\n/g, "<br>")}</div>`;
  } else {
    treeBox.innerHTML = rowHtml(root, total, 0, true);
  }

  // right: children of the selected folder
  const sel = (root && findNode(root, selFolderPath)) || root;
  $("filesHead").textContent = sel ? t().filesHead(sel.name) : t().filesHead("—");
  const filesBox = $("filesBox");
  if (!sel) {
    filesBox.innerHTML = `<div class="ts-empty">${esc(t().emptyFiles)}</div>`;
  } else {
    const items = sortedKids(sel).filter(c => matchesFilter(c.name, c.path)).slice(0, 500);
    filesBox.innerHTML = items.length
      ? items.map(c => rowHtml(c, total, 0, false)).join("")
      : `<div class="ts-empty">${esc(t().emptyFiles)}</div>`;
  }

  // largest files
  const minSize = Number($("largeMinSel").value || 0);
  const shown = largest
    .filter(f => (f.size || 0) >= minSize && matchesFilter(f.name, f.path))
    .slice(0, 500);
  $("largestCount").textContent = largest.length
    ? t().largestCount(fmtCount(shown.length), fmtCount(largest.length)) : "";
  $("largestBox").innerHTML = shown.length
    ? shown.map(f => rowHtml(
        {name:f.name, path:f.path, size:f.size, is_dir:false, children:[]}, total, 0, false)).join("")
    : `<div class="ts-empty">${esc(largest.length ? t().emptyFiles : t().largestEmpty)}</div>`;

  $("selInfo").textContent = selItem
    ? `${selItem.path} — ${fmtBytes(selItem.size)}${total ? " · " + pctText(selItem.size, total) : ""}`
    : "";
  $("tabTree").classList.toggle("on", tab === "tree");
  $("tabLargest").classList.toggle("on", tab === "largest");
  $("treeView").classList.toggle("hidden", tab !== "tree");
  $("largestView").classList.toggle("hidden", tab !== "largest");
}

function setRoot(newRoot, newLargest, meta) {
  root = newRoot;
  largest = newLargest || [];
  scanMeta = meta || {errors:0, truncated:false, cachedAt:0};
  expanded = new Set();
  if (root) {
    expanded.add(root.path);
    sortedKids(root).filter(c => c.is_dir).forEach(c => expanded.add(c.path));
    selFolderPath = root.path;
    selItem = {path:root.path, name:root.name, size:root.size || 0, is_dir:!!root.is_dir};
  } else {
    selFolderPath = "";
    selItem = null;
  }
  render();
}

function selectRow(row, fromTree) {
  const item = {
    path: row.dataset.path,
    name: row.dataset.name,
    size: Number(row.dataset.size || 0),
    is_dir: row.dataset.dir === "1",
  };
  selItem = item;
  if (item.is_dir && fromTree) {
    selFolderPath = item.path;
    expanded.add(item.path);
  }
  render();
}

// ---------- path / cache / scan ----------
async function loadCacheFor(path) {
  if (DEMO || !path) return false;
  try {
    const cache = await call("cache_load", {path});
    if (cache && cache.root) {
      setRoot(cache.root, cache.largest || [],
        {errors:0, truncated:!!cache.root.truncated, cachedAt:cache.saved_at || 0});
      $("status").textContent =
        t().cachedNote(new Date((cache.saved_at || 0) * 1000).toLocaleString());
      return true;
    }
  } catch (e) { /* no cache: empty state below */ }
  setRoot(null, [], {errors:0, truncated:false, cachedAt:0});
  $("status").textContent = t().noCache(path);
  return false;
}

async function setPath(path, announce) {
  $("pathInput").value = path;
  settings.last_path = path;
  saveSettings(false);
  if (announce) toast(announce);
  await loadCacheFor(path);
}

async function startScan() {
  if (scanning) return;
  const path = $("pathInput").value.trim();
  if (!path) { $("pathInput").focus(); return; }
  if (DEMO) {
    progShow(t().scanning(path), path, "");
    setTimeout(() => {
      progHide();
      setRoot(demoRoot(), demoLargest(), {errors:0, truncated:false, cachedAt:0});
      showResult("ok", t().scanDone(path, fmtBytes(root.size), fmtCount(root.files), fmtCount(root.dirs)));
      toast(t().scanDone(path, fmtBytes(root.size), fmtCount(root.files), fmtCount(root.dirs)));
    }, 600);
    return;
  }
  scanning = true;
  $("scanBtn").disabled = true;
  $("cancelBtn").classList.remove("hidden");
  progShow(t().scanning(path), path, "");
  try {
    scanJobId = await call("scan_start", {path});
    settings.last_path = path;
    saveSettings(false);
    let lastPartialKids = -1;
    let lastRender = 0;
    for (;;) {
      const st = await call("scan_status", {jobId: scanJobId});
      progShow(t().scanning(path), st.current || path,
        t().scanCounts(fmtCount(st.files), fmtCount(st.dirs), fmtBytes(st.bytes)));
      const kids = st.partial ? (st.partial.children || []).length : 0;
      if (st.state === "running" && st.partial &&
          (kids !== lastPartialKids || Date.now() - lastRender > 900)) {
        lastPartialKids = kids;
        lastRender = Date.now();
        const keepSel = selFolderPath;
        setRoot(st.partial, largest,
          {errors:st.errors || 0, truncated:!!st.truncated, cachedAt:0});
        if (keepSel && findNode(root, keepSel)) { selFolderPath = keepSel; render(); }
      }
      if (st.state !== "running") {
        if (st.state === "done" && st.result) {
          setRoot(st.result, st.largest || [],
            {errors:st.errors || 0, truncated:!!st.truncated, cachedAt:0});
          const msg = t().scanDone(st.result.path, fmtBytes(st.result.size),
            fmtCount(st.files), fmtCount(st.dirs));
          showResult("ok", msg + (st.errors ? " · " + t().errorsNote(fmtCount(st.errors)) : ""));
          toast(msg);
          $("status").textContent = msg;
        } else if (st.state === "cancelled") {
          if (st.partial) {
            setRoot(st.partial, st.largest || [],
              {errors:st.errors || 0, truncated:!!st.truncated, cachedAt:0});
          }
          const msg = t().scanCancelled(fmtBytes(st.bytes));
          showResult("busy", msg);
          toast(msg);
          $("status").textContent = msg;
        } else {
          const msg = `${t().scanFailed}: ${st.error || st.state}`;
          showResult("fail", msg);
          toast(msg);
          $("status").textContent = msg;
        }
        break;
      }
      await new Promise(r => setTimeout(r, 300));
    }
  } catch (e) {
    const msg = `${t().scanFailed}: ${e}`;
    showResult("fail", msg);
    toast(msg);
  } finally {
    progHide();
    scanning = false;
    scanJobId = null;
    $("scanBtn").disabled = false;
    $("cancelBtn").classList.add("hidden");
    render();
  }
}

async function cancelScan() {
  if (scanJobId && !DEMO) {
    try { await call("scan_cancel", {jobId: scanJobId}); } catch (e) { /* already done */ }
  }
}

async function browse() {
  if (DEMO) { toast(t().demoNote); return; }
  try {
    const picked = await call("pick_folder", {current: $("pathInput").value.trim()});
    if (picked) await setPath(picked);
  } catch (e) {
    showResult("fail", `${t().failed}: ${e}`);
    toast(`${t().failed}: ${e}`);
  }
}

// ---------- open / trash ----------
async function openItem(item, parent) {
  if (!item) { toast(t().selectFirst); return; }
  if (DEMO) { toast(t().opened(item.path)); return; }
  try {
    await call(parent ? "open_parent" : "open_path", {path: item.path});
    toast(t().opened(item.path));
  } catch (e) {
    showResult("fail", `${t().failed}: ${e}`);
    toast(`${t().failed}: ${e}`);
  }
}

let trashTarget = null;
function askTrash(item) {
  if (!item) { toast(t().selectFirst); return; }
  if (root && item.path === root.path) {
    showResult("fail", t().cannotTrashRoot);
    toast(t().cannotTrashRoot);
    return;
  }
  trashTarget = item;
  $("trashName").textContent = item.name;
  $("trashPath").textContent = item.path;
  $("trashSize").textContent = fmtBytes(item.size);
  $("trashKind").textContent = item.is_dir ? t().kindFolder : t().kindFile;
  $("trashPanel").classList.remove("hidden");
}

function removeFromTree(node, path) {
  if (!node) return null;
  const idx = (node.children || []).findIndex(c => c.path === path);
  if (idx >= 0) {
    const [gone] = node.children.splice(idx, 1);
    node.size = Math.max(0, (node.size || 0) - (gone.size || 0));
    node.files = Math.max(0, (node.files || 0) - (gone.files || 0));
    node.dirs = Math.max(0, (node.dirs || 0) - (gone.dirs || 0));
    return gone;
  }
  for (const c of node.children || []) {
    const gone = removeFromTree(c, path);
    if (gone) {
      node.size = Math.max(0, (node.size || 0) - (gone.size || 0));
      node.files = Math.max(0, (node.files || 0) - (gone.files || 0));
      node.dirs = Math.max(0, (node.dirs || 0) - (gone.dirs || 0));
      return gone;
    }
  }
  return null;
}

async function confirmTrash() {
  const item = trashTarget;
  $("trashPanel").classList.add("hidden");
  trashTarget = null;
  if (!item) return;
  progShow(t().trashConfirm, item.path, fmtBytes(item.size));
  try {
    if (!DEMO) await call("trash_paths", {paths: [item.path]});
    if (root) removeFromTree(root, item.path);
    largest = largest.filter(f => f.path !== item.path &&
      !f.path.startsWith(item.path.replace(/\/?$/, "/")));
    if (selFolderPath === item.path) selFolderPath = root ? root.path : "";
    selItem = root
      ? {path:root.path, name:root.name, size:root.size || 0, is_dir:!!root.is_dir}
      : null;
    const msg = t().trashed(item.name);
    showResult("ok", msg);
    toast(msg);
    $("status").textContent = msg;
  } catch (e) {
    showResult("fail", `${t().failed}: ${e}`);
    toast(`${t().failed}: ${e}`);
  } finally {
    progHide();
    render();
  }
}

// ---------- context menu ----------
function hideCtx() { $("ctxMenu").classList.add("hidden"); }
function showCtx(x, y, item) {
  const menu = $("ctxMenu");
  const entries = [
    [t().ctxOpen, () => openItem(item, false)],
    [t().ctxOpenParent, () => openItem(item, true)],
  ];
  if (item.is_dir) {
    entries.push([t().ctxScanThis, async () => {
      $("pathInput").value = item.path;
      settings.last_path = item.path;
      saveSettings(false);
      await startScan();
    }]);
  }
  entries.push([t().ctxCopyPath, async () => {
    try { await navigator.clipboard.writeText(item.path); toast(t().copied); }
    catch { toast(t().copyFailed); }
  }]);
  menu.innerHTML = "";
  for (const [label, fn] of entries) {
    const b = document.createElement("button");
    b.textContent = label;
    b.onclick = () => { hideCtx(); fn(); };
    menu.appendChild(b);
  }
  menu.appendChild(document.createElement("hr"));
  const del = document.createElement("button");
  del.textContent = t().ctxTrash;
  del.className = "danger";
  del.onclick = () => { hideCtx(); askTrash(item); };
  menu.appendChild(del);
  menu.classList.remove("hidden");
  menu.style.left = Math.max(4, Math.min(x, innerWidth - 250)) + "px";
  menu.style.top = Math.max(4, Math.min(y, innerHeight - 260)) + "px";
}

function wireBox(boxId, fromTree) {
  const box = $(boxId);
  box.addEventListener("click", (e) => {
    const toggle = e.target.closest("[data-toggle]");
    if (toggle) {
      const p = toggle.dataset.toggle;
      if (expanded.has(p)) expanded.delete(p); else expanded.add(p);
      render();
      return;
    }
    const row = e.target.closest(".ts-row[data-path]");
    if (row) selectRow(row, fromTree);
  });
  box.addEventListener("dblclick", (e) => {
    const row = e.target.closest(".ts-row[data-path]");
    if (!row) return;
    selectRow(row, fromTree);
    if (row.dataset.dir === "1" && !fromTree) {
      selFolderPath = row.dataset.path;
      expanded.add(row.dataset.path);
      tab = "tree";
      render();
    } else if (row.dataset.dir !== "1") {
      openItem(selItem, false);
    }
  });
  box.addEventListener("contextmenu", (e) => {
    const row = e.target.closest(".ts-row[data-path]");
    if (!row) return;
    e.preventDefault();
    selectRow(row, fromTree);
    showCtx(e.clientX, e.clientY, selItem);
  });
}

// ---------- settings / language ----------
async function saveSettings(announce) {
  if (DEMO) { if (announce) toast(t().settingsSaved); return; }
  try {
    await call("save_settings", {settings});
    if (announce) { showResult("ok", t().settingsSaved); toast(t().settingsSaved); }
  } catch (e) {
    if (announce) { showResult("fail", `${t().failed}: ${e}`); toast(`${t().failed}: ${e}`); }
  }
}

function renderPlaces() {
  const row = $("placeRow");
  row.innerHTML = "";
  for (const p of places) {
    const b = document.createElement("button");
    b.className = "chip";
    b.textContent = p.name;
    b.title = p.path;
    b.onclick = () => setPath(p.path);
    row.appendChild(b);
  }
}

function applyLangTheme() {
  document.documentElement.dataset.theme = settings.theme || "caramel";
  document.documentElement.lang = settings.lang || "en";
  document.querySelectorAll("[data-i18n]").forEach(el => {
    const v = t()[el.dataset.i18n];
    if (typeof v === "string") el.textContent = v;
  });
  $("filterInput").placeholder = t().filterPh;
  $("pathInput").placeholder = t().pathPh;
  if (dataPathStr) $("dataPath").textContent = t().dataFile + dataPathStr;
  renderPlaces();
  render();
}

// ---------- demo data ----------
function demoRoot() {
  const f = (name, size) => ({name, path:"/home/user/" + name, size, is_dir:false, files:1, dirs:0, children:[]});
  const d = (name, children) => ({
    name, path:"/home/user/" + name, is_dir:true, children,
    size: children.reduce((a,c) => a + c.size, 0),
    files: children.reduce((a,c) => a + (c.files || 0), 0),
    dirs: 1 + children.reduce((a,c) => a + (c.dirs || 0), 0),
  });
  const videos = d("Videos", [
    {...f("movie.mp4", 4_200_000_000), path:"/home/user/Videos/movie.mp4"},
    {...f("clip.mkv", 900_000_000), path:"/home/user/Videos/clip.mkv"},
  ]);
  const downloads = d("Downloads", [
    {...f("backup.zip", 1_500_000_000), path:"/home/user/Downloads/backup.zip"},
    {...f("setup.iso", 700_000_000), path:"/home/user/Downloads/setup.iso"},
  ]);
  const docs = d("Documents", [
    {...f("report.pdf", 12_000_000), path:"/home/user/Documents/report.pdf"},
  ]);
  const rootNode = d("user", [videos, downloads, docs]);
  rootNode.path = "/home/user";
  return rootNode;
}
function demoLargest() {
  return [
    {name:"movie.mp4", path:"/home/user/Videos/movie.mp4", size:4_200_000_000},
    {name:"backup.zip", path:"/home/user/Downloads/backup.zip", size:1_500_000_000},
    {name:"clip.mkv", path:"/home/user/Videos/clip.mkv", size:900_000_000},
    {name:"setup.iso", path:"/home/user/Downloads/setup.iso", size:700_000_000},
    {name:"report.pdf", path:"/home/user/Documents/report.pdf", size:12_000_000},
  ];
}

// ---------- wiring ----------
document.querySelectorAll(".menu-btn").forEach(btn => {
  btn.onclick = (e) => {
    e.stopPropagation();
    const list = $("menu-" + btn.dataset.menu);
    const wasHidden = list.classList.contains("hidden");
    document.querySelectorAll(".menu-list").forEach(m => m.classList.add("hidden"));
    document.querySelectorAll(".menu-btn").forEach(b => b.classList.remove("open"));
    if (wasHidden) { list.classList.remove("hidden"); btn.classList.add("open"); }
  };
});
document.addEventListener("click", (e) => {
  document.querySelectorAll(".menu-list").forEach(m => m.classList.add("hidden"));
  document.querySelectorAll(".menu-btn").forEach(b => b.classList.remove("open"));
  if (!e.target.closest("#ctxMenu")) hideCtx();
});

$("mBrowse").onclick = browse;
$("browseBtn").onclick = browse;
$("mScan").onclick = startScan;
$("scanBtn").onclick = startScan;
$("cancelBtn").onclick = cancelScan;
$("mQuit").onclick = () => { if (!DEMO) call("quit"); };
$("mLargest").onclick = () => { tab = "largest"; render(); };
$("tabTree").onclick = () => { tab = "tree"; render(); };
$("tabLargest").onclick = () => { tab = "largest"; render(); };
$("sortSel").onchange = () => { sortMode = $("sortSel").value; render(); };
$("filterInput").oninput = render;
$("largeMinSel").onchange = render;
$("openBtn").onclick = () => openItem(selItem, false);
$("openParentBtn").onclick = () => openItem(selItem, true);
$("trashBtn").onclick = () => askTrash(selItem);
$("trashCancel").onclick = () => { $("trashPanel").classList.add("hidden"); trashTarget = null; };
$("trashConfirm").onclick = confirmTrash;
$("resultClose").onclick = () => $("resultBar").classList.add("hidden");
$("pathInput").addEventListener("keydown", (e) => { if (e.key === "Enter") startScan(); });
$("mCopyPath").onclick = async () => {
  if (!selItem) { toast(t().selectFirst); return; }
  try { await navigator.clipboard.writeText(selItem.path); toast(t().copied); }
  catch { toast(t().copyFailed); }
};
$("mCopySummary").onclick = async () => {
  if (!root) { toast(t().selectFirst); return; }
  const text = `${root.path} — ${fmtBytes(root.size)} · ${root.files} files · ${root.dirs} folders`;
  try { await navigator.clipboard.writeText(text); toast(t().copied); }
  catch { toast(t().copyFailed); }
};
$("mSettings").onclick = () => {
  $("setTheme").value = settings.theme;
  $("setLang").value = settings.lang;
  $("setDepth").value = settings.max_depth;
  $("setChildren").value = settings.children_cap;
  $("setLarge").value = settings.large_cap;
  $("settingsPanel").classList.remove("hidden");
};
$("mAbout").onclick = () => $("aboutPanel").classList.remove("hidden");
$("aboutClose").onclick = () => $("aboutPanel").classList.add("hidden");
$("settingsClose").onclick = () => {
  settings.theme = $("setTheme").value;
  settings.lang = $("setLang").value;
  settings.max_depth = Math.min(12, Math.max(1, Number($("setDepth").value) || 8));
  settings.children_cap = Math.min(1000, Math.max(10, Number($("setChildren").value) || 200));
  settings.large_cap = Math.min(1000, Math.max(10, Number($("setLarge").value) || 200));
  $("settingsPanel").classList.add("hidden");
  applyLangTheme();
  saveSettings(true);
};
wireBox("treeBox", true);
wireBox("filesBox", false);
wireBox("largestBox", false);

async function init() {
  const themeSel = $("setTheme");
  for (const name of THEMES) {
    const o = document.createElement("option");
    o.value = name;
    o.textContent = THEME_LABELS[name] || name;
    themeSel.appendChild(o);
  }
  let initialPath = "";
  if (!DEMO) {
    try {
      const state = await call("get_state");
      if (state?.settings) settings = {...settings, ...state.settings};
      dataPathStr = state?.data_path || "";
      places = state?.places || [];
      initialPath = state?.initial_path || "";
    } catch (e) {
      $("status").textContent = `${t().failed}: ${e}`;
    }
  } else {
    places = [
      {name:"Home", path:"/home/user", kind:"home"},
      {name:"Downloads", path:"/home/user/Downloads", kind:"folder"},
      {name:"/", path:"/", kind:"drive"},
    ];
    $("status").textContent = t().demoNote;
  }
  applyLangTheme();
  // Prefill only. A cached previous result may be shown; a scan
  // starts only when the user presses Scan.
  const startPath = initialPath || settings.last_path || "";
  if (DEMO) {
    $("pathInput").value = "/home/user";
    setRoot(demoRoot(), demoLargest(), {errors:0, truncated:false, cachedAt:0});
  } else if (startPath) {
    $("pathInput").value = startPath;
    await loadCacheFor(startPath);
  } else {
    render();
  }
  if (listen) {
    await listen("tauri://drag-enter", () => document.body.classList.add("dragging"));
    await listen("tauri://drag-leave", () => document.body.classList.remove("dragging"));
    await listen("tauri://drag-drop", async (event) => {
      document.body.classList.remove("dragging");
      const paths = event.payload?.paths || [];
      if (paths.length) await setPath(paths[0], t().dropped(paths[0]));
    });
  }
}
init();
