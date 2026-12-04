//! Full-Screen Sessrumnir-Style Encrypted USB Vault (`bifrost://home/usb-vault`)

pub const USB_VAULT_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>SESSRUMNIR // Encrypted USB Vault</title>
<style>
  :root {
    color-scheme: dark;
    --bg: #050811;
    --panel: #0b1120;
    --panel2: #111827;
    --border: rgba(56, 189, 248, 0.30);
    --emerald: #38bdf8;
    --lime: #a78bfa;
    --cyan: #22d3ee;
    --amber: #f59e0b;
    --text: #e0f2fe;
    --muted: #7aa2c4;
  }
  body.inverted {
    color-scheme: light;
    --bg: #f1f5f9;
    --panel: #ffffff;
    --panel2: #e2e8f0;
    --border: rgba(15, 23, 42, 0.18);
    --emerald: #0284c7;
    --lime: #7c3aed;
    --cyan: #0369a1;
    --amber: #d97706;
    --text: #0f172a;
    --muted: #475569;
  }
  body.inverted .btn { color: #0369a1; background: rgba(2, 132, 199, 0.12); border-color: rgba(2, 132, 199, 0.4); }
  body.inverted .folder-btn { background: #f8fafc; color: #0f172a; }
  body.inverted .folder-btn.active { background: rgba(2, 132, 199, 0.14); color: #0c4a6e; }
  body.inverted input, body.inverted select { background: #ffffff; color: #0f172a; color-scheme: light; }
  body.inverted .pill { background: #f8fafc; color: #0f172a; }
  * { box-sizing: border-box; }
  body {
    margin: 0;
    padding: 46px 18px 28px;
    background: radial-gradient(circle at 18% 8%, rgba(56, 189, 248, 0.14), transparent 42%),
                radial-gradient(circle at 85% 15%, rgba(167, 139, 250, 0.12), transparent 40%),
                var(--bg);
    color: var(--text);
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    min-height: 100vh;
  }
  .wrap { max-width: 1280px; margin: 0 auto; display: flex; flex-direction: column; gap: 14px; }
  .hdr {
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 14px;
    padding: 14px 18px;
    display: flex; justify-content: space-between; align-items: center; gap: 12px; flex-wrap: wrap;
  }
  .btn {
    background: rgba(16, 185, 129, 0.15);
    color: #6ee7b7;
    border: 1px solid rgba(16, 185, 129, 0.45);
    border-radius: 9px;
    padding: 7px 12px;
    font-family: inherit; font-size: 11.5px; font-weight: 800;
    cursor: pointer; text-decoration: none; display: inline-flex; align-items: center; gap: 6px;
  }
  .btn:hover { background: rgba(16, 185, 129, 0.28); color: #fff; }
  .btn.cyan { background: rgba(56, 189, 248, 0.14); color: #7dd3fc; border-color: rgba(56, 189, 248, 0.45); }
  .btn.amber { background: rgba(245, 158, 11, 0.14); color: #fcd34d; border-color: rgba(245, 158, 11, 0.45); }
  .btn.red { background: rgba(239, 68, 68, 0.14); color: #fca5a5; border-color: rgba(239, 68, 68, 0.45); }
  .pill {
    font-size: 10.5px; font-weight: 800; padding: 3px 9px; border-radius: 999px;
    border: 1px solid var(--border); background: rgba(2, 8, 5, 0.85);
  }
  .unlock-card {
    max-width: 560px; margin: 48px auto;
    background: var(--panel); border: 1px solid rgba(245, 158, 11, 0.45);
    border-radius: 16px; padding: 24px; display: flex; flex-direction: column; gap: 12px;
  }
  input, select {
    background: #020805; color: #fff; border: 1px solid var(--border);
    border-radius: 9px; padding: 8px 11px; font-family: inherit; font-size: 12px;
    outline: none; -webkit-appearance: none; appearance: none; color-scheme: dark;
  }
  input:focus, select:focus { border-color: var(--cyan); }
  .layout { display: grid; grid-template-columns: 230px 1fr; gap: 14px; align-items: start; }
  @media (max-width: 820px) { .layout { grid-template-columns: 1fr; } }
  .sidebar {
    background: var(--panel); border: 1px solid var(--border);
    border-radius: 14px; padding: 14px; display: flex; flex-direction: column; gap: 8px;
  }
  .folder-btn {
    width: 100%; text-align: left; background: rgba(2, 8, 5, 0.8);
    border: 1px solid rgba(148, 198, 168, 0.18); color: #cbd5e1;
    border-radius: 9px; padding: 8px 10px; font-family: inherit; font-size: 11.5px;
    font-weight: 700; cursor: pointer; display: flex; justify-content: space-between;
  }
  .folder-btn.active { background: rgba(16, 185, 129, 0.2); border-color: var(--emerald); color: #fff; }
  .main-pane { display: flex; flex-direction: column; gap: 12px; }
  .toolbar {
    background: var(--panel); border: 1px solid var(--border); border-radius: 14px;
    padding: 12px 14px; display: flex; gap: 8px; flex-wrap: wrap; align-items: center;
  }
  .dropzone {
    border: 1.5px dashed rgba(132, 204, 22, 0.45); border-radius: 12px;
    padding: 12px 16px; text-align: center; font-size: 11.5px; color: #bef264;
    background: rgba(132, 204, 22, 0.05);
  }
  .dropzone.drag { background: rgba(132, 204, 22, 0.16); border-color: #bef264; }
  .grid {
    display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 12px;
  }
  .card {
    background: var(--panel2); border: 1px solid var(--border); border-radius: 12px;
    overflow: hidden; display: flex; flex-direction: column;
  }
  .thumb {
    height: 142px; background: #020705; display: flex; align-items: center;
    justify-content: center; border-bottom: 1px solid rgba(16, 185, 129, 0.18); overflow: hidden;
  }
  .thumb img { width: 100%; height: 100%; object-fit: cover; }
  .card-body { padding: 11px 12px; display: flex; flex-direction: column; gap: 6px; flex: 1; }
  .card-title { font-size: 12px; font-weight: 800; color: #fff; word-break: break-all; }
  .card-meta { font-size: 10px; color: var(--muted); }
  .card-acts { display: flex; gap: 6px; margin-top: auto; padding-top: 6px; }
  .modal-bg {
    position: fixed; inset: 0; background: rgba(2, 6, 4, 0.88);
    display: none; align-items: center; justify-content: center; padding: 48px 20px 20px; z-index: 90;
  }
  .modal-bg.open { display: flex; }
  .modal-box {
    width: min(940px, 94vw); max-height: 88vh; background: var(--panel);
    border: 1px solid rgba(56, 189, 248, 0.5); border-radius: 14px; padding: 16px;
    display: flex; flex-direction: column; gap: 12px;
  }
</style>
</head>
<body>
<div class="wrap">
  <header class="hdr">
    <div style="display:flex;align-items:center;gap:12px;flex-wrap:wrap;">
      <a class="btn cyan" href="bifrost://home/">← BIFROST HOME</a>
      <div>
        <div style="font-size:15px;font-weight:800;color:var(--text);letter-spacing:0.06em;">👻 SESSRUMNIR // GHOST USB VAULT</div>
        <div style="font-size:10.5px;color:var(--muted);">AES-256-GCM (IPF1) · Zero-SSD RAM Decryption · CIRPASS-2 Role Identity</div>
      </div>
    </div>
    <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
      <span class="pill" id="v-who" style="color:#6ee7b7;border-color:rgba(16,185,129,0.5);">🔒 LOCKED</span>
      <span class="pill" id="v-what" style="display:none;color:#7dd3fc;border-color:rgba(56,189,248,0.5);">—</span>
      <button type="button" class="btn" onclick="document.body.classList.toggle('inverted')" title="Toggle Inverted Ghost Mode">🌓 INVERT</button>
      <button type="button" class="btn cyan" id="v-sync-btn" style="display:none;" onclick="toggleSessSync()">🔄 SYNC SESSRUMNIR</button>
      <button type="button" class="btn red" id="v-lock-btn" style="display:none;" onclick="lockVault()">🔒 LOCK &amp; WIPE RAM</button>
    </div>
  </header>

  <section id="unlock-view" class="unlock-card">
    <div style="font-size:13px;font-weight:800;color:#fcd34d;">🔑 UNLOCK IRONPASS USB STICK (IPK1)</div>
    <div style="font-size:11.5px;color:var(--muted);">Plug in your encrypted USB stick and enter its passphrase to open its folders and files in zeroized RAM.</div>
    <div style="display:flex;gap:8px;">
      <select id="usb-sel" style="flex:1;"></select>
      <button type="button" class="btn" onclick="loadStatus()">↻ SCAN</button>
    </div>
    <form onsubmit="event.preventDefault(); unlockVault();" style="display:flex;gap:8px;">
      <input id="usb-pass" type="password" placeholder="Enter USB vault passphrase..." style="flex:1;" />
      <button type="submit" class="btn amber">🔓 UNLOCK IN RAM</button>
    </form>
    <div id="unlock-msg" style="font-size:11px;color:var(--muted);"></div>
  </section>

  <section id="vault-view" class="layout" style="display:none;">
    <aside class="sidebar">
      <div style="font-size:10.5px;font-weight:800;color:#6ee7b7;letter-spacing:0.08em;">📁 ENCRYPTED FOLDERS</div>
      <div id="folder-list" style="display:flex;flex-direction:column;gap:6px;"></div>
      <form onsubmit="event.preventDefault(); createFolder();" style="display:flex;gap:5px;margin-top:6px;">
        <input id="new-folder" placeholder="New folder..." style="flex:1;min-width:0;padding:6px 8px;font-size:11px;" />
        <button type="submit" class="btn" style="padding:6px 9px;">＋</button>
      </form>
    </aside>

    <div class="main-pane">
      <div class="toolbar">
        <input id="search-in" placeholder="🔍 Search encrypted USB files..." oninput="renderGrid()" style="flex:1;min-width:180px;" />
        <select id="sort-sel" onchange="renderGrid()">
          <option value="newest">Newest</option>
          <option value="name">Name A→Z</option>
          <option value="size">Largest</option>
          <option value="type">Type</option>
        </select>
        <label class="btn" style="cursor:pointer;">
          ＋ ENCRYPT FILE TO <span id="active-folder-lbl">General</span>
          <input type="file" style="display:none;" multiple onchange="uploadFiles(this.files); this.value='';" />
        </label>
      </div>

      <div class="dropzone" id="dropzone">
        Drag &amp; drop files here to AES-256-GCM encrypt them straight into <strong id="drop-folder-lbl">General</strong> on your USB stick.
        <span id="status-msg" style="margin-left:8px;color:#7dd3fc;"></span>
      </div>

      <div id="sess-sync-box" style="display:none;background:var(--panel);border:1px solid rgba(56,189,248,0.42);border-radius:14px;padding:14px;">
        <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;margin-bottom:10px;">
          <div style="font-size:12px;font-weight:800;color:#7dd3fc;">🏰 LIVE SESSRUMNIR RETICULUM VAULT SYNC</div>
          <button type="button" class="btn cyan" onclick="fetchSess()">↻ REFRESH SESSRUMNIR</button>
        </div>
        <div id="sess-msg" style="font-size:11px;color:var(--muted);margin-bottom:8px;">Click Refresh to list files from guatemala over Reticulum.</div>
        <div id="sess-grid" class="grid"></div>
      </div>

      <div id="file-grid" class="grid"></div>
    </div>
  </section>
</div>

<div class="modal-bg" id="prev-modal" onclick="if(event.target===this) closePrev()">
  <div class="modal-box">
    <div style="display:flex;justify-content:space-between;align-items:center;gap:10px;">
      <div id="prev-title" style="font-size:13px;font-weight:800;color:#e0f2fe;">👁 RAM PREVIEW</div>
      <div style="display:flex;gap:8px;">
        <button type="button" class="btn cyan" id="prev-save">⬇ SAVE TO DOWNLOADS</button>
        <button type="button" class="btn red" onclick="closePrev()">✕ CLOSE PREVIEW</button>
      </div>
    </div>
    <div id="prev-body" style="display:flex;align-items:center;justify-content:center;overflow:auto;max-height:74vh;background:#020705;border-radius:10px;padding:8px;"></div>
  </div>
</div>

<script>
let allFiles = [];
let customFolders = ['General', '3D_Bots', 'Hardware_Twins', 'DPPs', 'Documents', 'Media'];
let activeFolder = 'ALL';
let sessHash = '7b940270ec9ce7685a533112fd603723';

function esc(s) {
  return String(s || '').replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
}
function fileKind(name) {
  const n = (name || '').toLowerCase();
  if (['.jpg','.jpeg','.png','.webp','.gif','.svg'].some(e => n.endsWith(e))) return 'IMG';
  if (['.glb','.obj','.gltf'].some(e => n.endsWith(e))) return '3D';
  if (n.endsWith('.json')) return 'DPP';
  if (['.pdf','.md','.txt'].some(e => n.endsWith(e))) return 'DOC';
  return 'FILE';
}
async function loadStatus() {
  const r = await fetch('/api/usb/status?_t=' + Date.now());
  const d = await r.json();
  const sel = document.getElementById('usb-sel');
  const devs = d.detected || [];
  sel.innerHTML = devs.length
    ? devs.map(x => `<option value="${esc(x.vault_path)}">🔑 ${esc(x.mount_name)} (${esc(x.vault_path)})</option>`).join('')
    : '<option value="">No USB with vault.ironpass found</option>';

  const uv = document.getElementById('unlock-view');
  const vv = document.getElementById('vault-view');
  const who = document.getElementById('v-who');
  const what = document.getElementById('v-what');
  const sb = document.getElementById('v-sync-btn');
  const lb = document.getElementById('v-lock-btn');

  if (d.unlocked) {
    uv.style.display = 'none'; vv.style.display = 'grid';
    who.textContent = `WHO: ${d.label || 'KEY'} (${d.site || ''})`;
    what.style.display = 'inline-flex';
    what.textContent = `WHAT: ${d.role_id || '—'} · ${d.espr_tier || ''}`;
    sb.style.display = 'inline-flex'; lb.style.display = 'inline-flex';
    allFiles = d.files || [];
    allFiles.forEach(f => { if (f.folder && !customFolders.includes(f.folder)) customFolders.push(f.folder); });
    renderFolders();
    renderGrid();
  } else {
    uv.style.display = 'flex'; vv.style.display = 'none';
    who.textContent = '🔒 LOCKED';
    what.style.display = 'none'; sb.style.display = 'none'; lb.style.display = 'none';
  }
}
async function unlockVault() {
  const vp = document.getElementById('usb-sel').value;
  const passEl = document.getElementById('usb-pass');
  const msg = document.getElementById('unlock-msg');
  if (!vp) { msg.textContent = 'Select a USB drive with vault.ironpass first.'; return; }
  msg.textContent = 'Deriving Argon2id key in RAM...';
  const r = await fetch('/api/usb/unlock', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ vault_path: vp, passphrase: passEl.value }) });
  const d = await r.json();
  passEl.value = '';
  if (!d.ok) { msg.style.color = '#fca5a5'; msg.textContent = d.error || 'Unlock failed'; return; }
  msg.textContent = '';
  loadStatus();
}
async function lockVault() {
  await fetch('/api/usb/lock');
  loadStatus();
}
function selectFolder(fd) {
  activeFolder = fd;
  const target = fd === 'ALL' ? 'General' : fd;
  document.getElementById('active-folder-lbl').textContent = target;
  document.getElementById('drop-folder-lbl').textContent = target;
  renderFolders();
  renderGrid();
}
function createFolder() {
  const inp = document.getElementById('new-folder');
  const name = (inp.value || '').trim().replace(/[\/\\]+/g, '');
  if (!name) return;
  if (!customFolders.includes(name)) customFolders.push(name);
  inp.value = '';
  selectFolder(name);
}
function renderFolders() {
  const counts = {};
  allFiles.forEach(f => { const fd = f.folder || 'General'; counts[fd] = (counts[fd] || 0) + 1; });
  const el = document.getElementById('folder-list');
  const mkBtn = (key, label, cnt) =>
    `<button type="button" class="folder-btn ${activeFolder===key?'active':''}" onclick="selectFolder('${esc(key)}')"><span>${esc(label)}</span><span>${cnt}</span></button>`;
  el.innerHTML = mkBtn('ALL', '🗄 ALL FILES', allFiles.length)
    + customFolders.map(fd => mkBtn(fd, '📁 ' + fd, counts[fd] || 0)).join('');
}
function renderGrid() {
  const q = (document.getElementById('search-in').value || '').trim().toLowerCase();
  const sort = document.getElementById('sort-sel').value;
  let items = allFiles.filter(f => {
    const fd = f.folder || 'General';
    if (activeFolder !== 'ALL' && fd !== activeFolder) return false;
    if (q && !(f.filename || '').toLowerCase().includes(q) && !fd.toLowerCase().includes(q)) return false;
    return true;
  });
  items.sort((a, b) => {
    if (sort === 'name') return (a.filename || '').localeCompare(b.filename || '');
    if (sort === 'size') return (b.size_bytes || 0) - (a.size_bytes || 0);
    if (sort === 'type') return fileKind(a.filename).localeCompare(fileKind(b.filename));
    return (b.created_at || 0) - (a.created_at || 0);
  });
  const grid = document.getElementById('file-grid');
  grid.innerHTML = items.length ? items.map(f => {
    const k = fileKind(f.filename);
    const thumb = k === 'IMG'
      ? `<img src="/api/usb/get?name=${encodeURIComponent(f.ipf1_name)}" alt="${esc(f.filename)}" />`
      : `<div style="font-size:28px;font-weight:800;color:${k==='3D'?'#38bdf8':k==='DPP'?'#fcd34d':'#c084fc'};">${k}</div>`;
    return `<div class="card">
      <div class="thumb">${thumb}</div>
      <div class="card-body">
        <div class="card-title">${esc(f.filename)}</div>
        <div class="card-meta">📁 ${esc(f.folder || 'General')} · ${(f.size_bytes/1024).toFixed(1)} KB · ${esc(f.sha256_short)}</div>
        <div class="card-acts">
          <button type="button" class="btn" onclick="openPrev('${esc(f.ipf1_name)}','${esc(f.filename)}')">👁 VIEW</button>
          <button type="button" class="btn cyan" onclick="saveFile('${esc(f.ipf1_name)}')">⬇ SAVE</button>
          <button type="button" class="btn amber" onclick="delFile('${esc(f.ipf1_name)}')">🗑</button>
        </div>
      </div>
    </div>`;
  }).join('') : '<div style="grid-column:1/-1;padding:24px;text-align:center;color:var(--muted);">No encrypted files in this folder yet. Drop files above or sync from Sessrumnir.</div>';
}
async function uploadFiles(fileList) {
  const folder = activeFolder === 'ALL' ? 'General' : activeFolder;
  const msg = document.getElementById('status-msg');
  for (const file of fileList) {
    msg.textContent = `Encrypting ${file.name}...`;
    const buf = await file.arrayBuffer();
    const bytes = new Uint8Array(buf);
    let bin = '';
    for (let i = 0; i < bytes.length; i += 0x8000) bin += String.fromCharCode.apply(null, bytes.subarray(i, i + 0x8000));
    await fetch('/api/usb/put', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ folder, filename: file.name, data_b64: btoa(bin) }) });
  }
  msg.textContent = 'Encrypted!';
  loadStatus();
}
function openPrev(ipf1, filename) {
  document.getElementById('prev-title').textContent = `👁 RAM PREVIEW · ${filename}`;
  document.getElementById('prev-save').onclick = () => saveFile(ipf1);
  const url = `/api/usb/get?name=${encodeURIComponent(ipf1)}`;
  const body = document.getElementById('prev-body');
  body.innerHTML = fileKind(filename) === 'IMG'
    ? `<img src="${url}" style="max-width:100%;max-height:72vh;border-radius:8px;object-fit:contain;" />`
    : `<iframe src="${url}" style="width:100%;height:72vh;border:none;border-radius:8px;background:#020805;"></iframe>`;
  document.getElementById('prev-modal').classList.add('open');
}
function closePrev() {
  document.getElementById('prev-modal').classList.remove('open');
  document.getElementById('prev-body').innerHTML = '';
}
async function saveFile(ipf1) {
  const r = await fetch(`/api/usb/save?name=${encodeURIComponent(ipf1)}`);
  const d = await r.json();
  document.getElementById('status-msg').textContent = d.ok ? `Saved to ${d.saved_to}` : (d.error || 'Save failed');
}
async function delFile(ipf1) {
  await fetch(`/api/usb/delete?name=${encodeURIComponent(ipf1)}`);
  loadStatus();
}
function toggleSessSync() {
  const b = document.getElementById('sess-sync-box');
  const g = document.getElementById('grid');
  const btn = document.getElementById('v-sync-btn');
  const show = b.style.display === 'none';
  b.style.display = show ? 'block' : 'none';
  if (g) g.style.display = show ? 'none' : 'grid';
  if (btn) btn.textContent = show ? '📁 BACK TO USB FILES' : '🔄 SYNC SESSRUMNIR';
  if (show) fetchSess();
}
async function fetchSess() {
  const msg = document.getElementById('sess-msg');
  const grid = document.getElementById('sess-grid');
  msg.textContent = 'Querying Sessrumnir over Reticulum...';
  try {
    const pr = await fetch('/api/peers?_t=' + Date.now());
    const pd = await pr.json();
    const match = (pd.peers || []).find(p => p.hash === '7b940270ec9ce7685a533112fd603723' || (p.alias || '').toLowerCase().includes('sess'));
    if (match) sessHash = match.hash;
    const r = await fetch(`/api/usb/sess-list?hash=${encodeURIComponent(sessHash)}`);
    const d = await r.json();
    const files = d.files || [];
    msg.textContent = d.ok ? `Found ${files.length} files in Sessrumnir (${sessHash.slice(0,8)}...).` : (d.error || 'Unreachable');
    grid.innerHTML = files.slice(0, 24).map(f => `<div class="card"><div class="card-body">
      <div class="card-title">${esc(f.name)}</div>
      <div class="card-meta">📁 ${esc(f.folder || 'Sessrumnir')} · ${(Number(f.size||0)/1024).toFixed(1)} KB</div>
      <div class="card-acts"><button type="button" class="btn amber" onclick="pullSess('${esc(f.url)}','${esc(f.name)}','${esc(f.folder||'Sessrumnir')}')">🔒 ENCRYPT TO USB</button></div>
    </div></div>`).join('');
  } catch (e) { msg.textContent = 'Error querying Sessrumnir'; }
}
async function pullSess(url, name, folder) {
  document.getElementById('sess-msg').textContent = `Pulling ${name} over Reticulum...`;
  const r = await fetch('/api/usb/sess-pull', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ hash: sessHash, url, name, folder }) });
  const d = await r.json();
  document.getElementById('sess-msg').textContent = d.ok ? `Encrypted ${name} into 📁 ${folder}!` : (d.error || 'Sync failed');
  loadStatus();
}

const dz = document.getElementById('dropzone');
dz.addEventListener('dragover', e => { e.preventDefault(); dz.classList.add('drag'); });
dz.addEventListener('dragleave', () => dz.classList.remove('drag'));
dz.addEventListener('drop', e => { e.preventDefault(); dz.classList.remove('drag'); if (e.dataTransfer.files.length) uploadFiles(e.dataTransfer.files); });

loadStatus();
</script>
</body>
</html>
"##;
