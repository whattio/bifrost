//! Private Ghost Relay Map (`bifrost://home/ghost-map`)
//! Uses bundled Leaflet (`bifrost://home/vendor/leaflet.*`, zero CDN) with Dark OSM / Terrain / Satellite
//! AND an Offline Grid (0 Clearnet) mode, modeled directly on `whattio/bifrost-mesh-map`.

pub const GHOST_MAP_HTML: &str = r####"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <meta name="color-scheme" content="dark" />
  <title>BIFROST // Private Ghost Relay Map</title>
  <link rel="stylesheet" href="/vendor/leaflet.css" />
  <style>
    :root {
      color-scheme: dark;
      --bg: #0b0f14;
      --surface: #111821;
      --surface-2: #17202b;
      --surface-3: #1e2937;
      --border: #243140;
      --border-strong: #334559;
      --text: #e6edf3;
      --text-muted: #93a4b8;
      --rns: #14b8a6;
      --mc: #f59e0b;
      --mt: #38bdf8;
      --ok: #22c55e;
      --font-sans: -apple-system, BlinkMacSystemFont, "Inter", "Segoe UI", Roboto, sans-serif;
      --font-mono: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    }
    *, *::before, *::after { box-sizing: border-box; }
    html, body {
      margin: 0; padding: 0; height: 100%;
      background: var(--bg); color: var(--text);
      font-family: var(--font-sans); font-size: 13px; line-height: 1.45;
      overflow: hidden;
    }
    body { padding-top: 34px; display: flex; flex-direction: column; }
    .topbar {
      height: 52px; flex: 0 0 auto;
      display: flex; align-items: center; justify-content: space-between; gap: 10px;
      padding: 0 14px; background: var(--surface); border-bottom: 1px solid var(--border);
    }
    .brand { display: flex; align-items: center; gap: 10px; min-width: 0; }
    .brand-bars { display: inline-flex; align-items: flex-end; gap: 3px; height: 22px; }
    .brand-bars i { display: block; width: 4px; border-radius: 2px; font-style: normal; }
    .bar-rns { height: 22px; background: var(--rns); }
    .bar-mc { height: 15px; background: var(--mc); }
    .bar-mt { height: 18px; background: var(--mt); }
    .brand-title { font-size: 14px; font-weight: 800; letter-spacing: 0.02em; color: #fff; white-space: nowrap; }
    .brand-sub { font-size: 10px; color: var(--text-muted); font-family: var(--font-mono); white-space: nowrap; }
    .region-tabs { display: flex; gap: 5px; flex-wrap: wrap; }
    .tab-btn, .btn, select.basemap-sel {
      appearance: none; -webkit-appearance: none;
      border: 1px solid var(--border-strong); background: var(--surface-2); color: var(--text);
      padding: 6px 10px; border-radius: 8px; font-size: 11.5px; font-weight: 700;
      cursor: pointer; font-family: inherit; white-space: nowrap;
    }
    select.basemap-sel option { background: #111821; color: #e6edf3; }
    .tab-btn:hover, .btn:hover, select.basemap-sel:hover { border-color: var(--rns); color: #fff; }
    .tab-btn.is-active { background: rgba(20, 184, 166, 0.18); border-color: var(--rns); color: #5eead4; }
    .btn-primary { background: linear-gradient(135deg, #0d9488, #14b8a6); border-color: #14b8a6; color: #04100e; }
    .btn.is-active { background: rgba(245, 158, 11, 0.18); border-color: var(--mc); color: #fcd34d; }
    .topbar-actions { display: flex; align-items: center; gap: 7px; }

    .workspace { flex: 1 1 auto; min-height: 0; display: grid; grid-template-columns: 310px 1fr; }
    .sidebar {
      background: var(--surface); border-right: 1px solid var(--border);
      display: flex; flex-direction: column; min-height: 0; overflow: hidden;
    }
    .side-sec { padding: 12px; border-bottom: 1px solid var(--border); }
    .sec-title {
      font-size: 10.5px; font-weight: 800; letter-spacing: 0.08em; text-transform: uppercase;
      color: var(--text-muted); margin-bottom: 8px; display: flex; justify-content: space-between;
    }
    .search-box {
      width: 100%; appearance: none; -webkit-appearance: none;
      background: var(--bg); border: 1px solid var(--border-strong); color: var(--text);
      padding: 7px 10px; border-radius: 8px; font-size: 12px; outline: none;
    }
    .search-box:focus { border-color: var(--rns); }
    .filter-pills { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 8px; }
    .pill {
      appearance: none; -webkit-appearance: none;
      background: var(--surface-2); border: 1px solid var(--border); color: var(--text-muted);
      padding: 4px 8px; border-radius: 999px; font-size: 11px; font-weight: 700; cursor: pointer;
    }
    .pill.is-active { background: rgba(20, 184, 166, 0.16); border-color: var(--rns); color: #5eead4; }
    .kpis { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; margin-top: 8px; }
    .kpi { background: var(--bg); border: 1px solid var(--border); border-radius: 8px; padding: 6px 8px; }
    .kpi-v { font-size: 15px; font-weight: 800; font-family: var(--font-mono); color: #fff; }
    .kpi-l { font-size: 9.5px; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; }
    .node-list { flex: 1 1 auto; overflow-y: auto; padding: 8px 10px; display: flex; flex-direction: column; gap: 6px; }
    .node-item {
      background: var(--surface-2); border: 1px solid var(--border); border-radius: 10px;
      padding: 8px 10px; cursor: pointer; transition: all 0.12s ease;
    }
    .node-item:hover { border-color: var(--border-strong); background: var(--surface-3); }
    .node-item.is-selected { border-color: var(--rns); box-shadow: 0 0 0 1px rgba(20, 184, 166, 0.35); }
    .node-row { display: flex; justify-content: space-between; align-items: center; gap: 6px; }
    .node-name { font-weight: 800; font-size: 12.5px; color: #fff; display: flex; align-items: center; gap: 6px; }
    .status-dot { width: 8px; height: 8px; border-radius: 50%; display: inline-block; flex: 0 0 auto; }
    .status-dot.on { background: var(--ok); box-shadow: 0 0 7px var(--ok); }
    .status-dot.off { background: #475569; }
    .badge {
      font-family: var(--font-mono); font-size: 9.5px; font-weight: 800;
      padding: 2px 6px; border-radius: 999px; border: 1px solid transparent;
    }
    .b-relay { background: rgba(20, 184, 166, 0.15); color: #5eead4; border-color: rgba(20, 184, 166, 0.4); }
    .b-vault { background: rgba(56, 189, 248, 0.15); color: #7dd3fc; border-color: rgba(56, 189, 248, 0.4); }
    .b-lora { background: rgba(245, 158, 11, 0.15); color: #fcd34d; border-color: rgba(245, 158, 11, 0.4); }
    .b-npu { background: rgba(168, 85, 247, 0.16); color: #d8b4fe; border-color: rgba(168, 85, 247, 0.4); }
    .node-sub { font-size: 10.5px; color: var(--text-muted); font-family: var(--font-mono); margin-top: 3px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }

    .map-stage { position: relative; background: #070b10; overflow: hidden; }
    #map { width: 100%; height: 100%; background: #070b10; }
    .leaflet-tile-pane.dark-osm { filter: invert(1) hue-rotate(180deg) brightness(0.92) contrast(0.96) saturate(0.75); }
    .leaflet-container { background: #070b10; font-family: var(--font-sans); }
    .leaflet-control-attribution { background: rgba(11,15,20,0.75) !important; color: #64768a !important; font-size: 9.5px !important; }
    .leaflet-control-attribution a { color: #93a4b8 !important; }
    .ghost-label {
      background: rgba(11, 15, 20, 0.86); border: 1px solid rgba(36, 49, 64, 0.9);
      color: #e6edf3; font-family: var(--font-mono); font-size: 10.5px; font-weight: 700;
      padding: 2px 6px; border-radius: 6px; white-space: nowrap; box-shadow: 0 2px 8px rgba(0,0,0,0.5);
    }

    .hud-overlay {
      position: absolute; top: 12px; left: 54px; z-index: 900;
      pointer-events: none; max-width: 360px;
    }
    .hud-card {
      pointer-events: auto; background: rgba(17, 24, 33, 0.92);
      border: 1px solid var(--border-strong); border-radius: 10px;
      padding: 8px 12px; font-size: 11px;
    }
    .inspector {
      position: absolute; top: 12px; right: 12px; width: 320px; z-index: 950;
      max-height: calc(100% - 24px); overflow-y: auto;
      background: rgba(17, 24, 33, 0.96); border: 1px solid var(--border-strong);
      border-radius: 12px; padding: 13px; box-shadow: 0 16px 40px rgba(0,0,0,0.6); display: none;
    }
    .inspector.open { display: block; }
    .ins-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 8px; margin-bottom: 8px; }
    .ins-title { font-size: 14px; font-weight: 800; color: #fff; }
    .ins-kv { display: grid; grid-template-columns: 88px 1fr; gap: 5px 8px; font-size: 11px; margin: 10px 0; }
    .ins-k { color: var(--text-muted); font-family: var(--font-mono); }
    .ins-v { color: #e6edf3; font-family: var(--font-mono); word-break: break-all; }
    .ins-actions { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 10px; }
    .link-bar {
      position: absolute; bottom: 24px; right: 12px; z-index: 950;
      background: rgba(17, 24, 33, 0.96); border: 1px solid rgba(245, 158, 11, 0.55);
      border-radius: 10px; padding: 10px 13px; font-size: 11.5px; max-width: 420px; display: none;
    }
    .link-bar.open { display: block; }
  </style>
</head>
<body>
  <header class="topbar">
    <div class="brand">
      <span class="brand-bars" aria-hidden="true">
        <i class="bar-rns"></i><i class="bar-mc"></i><i class="bar-mt"></i>
      </span>
      <div>
        <div class="brand-title">BIFROST // PRIVATE GHOST RELAY MAP</div>
        <div class="brand-sub" id="mode-sub">BUNDLED LEAFLET · PRIVATE RETICULUM PEERS ONLY</div>
      </div>
    </div>

    <nav class="region-tabs">
      <button type="button" class="tab-btn is-active" data-region="corridor" onclick="focusRegion('corridor')">Dubai ↔ Sweden</button>
      <button type="button" class="tab-btn" data-region="dubai" onclick="focusRegion('dubai')">Dubai Enclave</button>
      <button type="button" class="tab-btn" data-region="skane" onclick="focusRegion('skane')">Skåne &amp; Bjärred</button>
      <button type="button" class="tab-btn" data-region="global" onclick="focusRegion('global')">Global</button>
    </nav>

    <div class="topbar-actions">
      <select id="basemap-sel" class="basemap-sel" onchange="setBasemap(this.value)">
        <option value="osmDark">🗺️ Dark OSM Map</option>
        <option value="topo">⛰️ OpenTopoMap RF</option>
        <option value="sat">🛰️ Esri Satellite</option>
        <option value="offline">🛡️ Offline Grid (0 Clearnet)</option>
      </select>
      <button type="button" id="btn-link" class="btn" onclick="toggleLinkMode()">A→B Link Check</button>
      <button type="button" id="btn-add-pin" class="btn" onclick="startAddPinOnMap()">＋ Pin LoRa Node</button>
      <button type="button" class="btn" onclick="exportGhostGeoJson()" title="Copy private GeoJSON for mesh.whattio.me">📤 GeoJSON</button>
      <button type="button" class="btn btn-primary" onclick="refreshMesh()">↻ Refresh Mesh</button>
    </div>
  </header>

  <main class="workspace">
    <aside class="sidebar">
      <div class="side-sec">
        <div class="sec-title">
          <span>Ghost Node Directory</span>
          <span id="relay-status" style="color:#5eead4;font-family:var(--font-mono);">0 Relays</span>
        </div>
        <input id="q" class="search-box" type="search" placeholder="Search relay, hash, host..." oninput="renderAll()" />
        <div class="filter-pills">
          <button type="button" class="pill is-active" data-kind="all" onclick="setKind('all', this)">All</button>
          <button type="button" class="pill" data-kind="relay" onclick="setKind('relay', this)">Relays</button>
          <button type="button" class="pill" data-kind="vault" onclick="setKind('vault', this)">Vaults</button>
          <button type="button" class="pill" data-kind="npu" onclick="setKind('npu', this)">NPU / MIMIR</button>
          <button type="button" class="pill" data-kind="lora" onclick="setKind('lora', this)">LoRa / RF</button>
        </div>
        <div class="kpis">
          <div class="kpi"><div class="kpi-v" id="k-online">0</div><div class="kpi-l">Live Online</div></div>
          <div class="kpi"><div class="kpi-v" id="k-total">0</div><div class="kpi-l">Ghost Nodes</div></div>
          <div class="kpi"><div class="kpi-v" id="k-ifac">OFF</div><div class="kpi-l">IFAC Cloak</div></div>
        </div>
      </div>
      <div class="node-list" id="node-list"></div>
    </aside>

    <section class="map-stage">
      <div id="map"></div>

      <div class="hud-overlay">
        <div class="hud-card">
          <div style="font-weight:800;color:#5eead4;margin-bottom:2px;" id="hud-title">DUBAI ↔ SWEDEN GHOST CORRIDOR</div>
          <div style="color:var(--text-muted);" id="hud-desc">Private Reticulum relays &amp; vaults only — zero public node leaks. Switch basemap to Offline Grid for 100% air-gapped ops.</div>
        </div>
      </div>

      <div class="inspector" id="inspector">
        <div class="ins-head">
          <div>
            <div class="ins-title" id="ins-name">—</div>
            <div style="font-size:10.5px;color:#5eead4;font-family:var(--font-mono);" id="ins-status">—</div>
          </div>
          <button type="button" class="btn" style="padding:3px 8px;" onclick="closeInspector()">✕</button>
        </div>
        <div class="ins-kv" id="ins-kv"></div>
        <div class="ins-actions" id="ins-actions"></div>
      </div>

      <div class="link-bar" id="link-bar"></div>
    </section>
  </main>

<script src="/vendor/leaflet.js"></script>
<script>
const BASE_NODES = [
  { id:'ventuno-relay', name:'Ventuno-TWO Relay (:14295)', kind:'relay', lat:25.1972, lon:55.2744, region:'Dubai', host:'192.168.0.223:14295', hash:'888e11a5fd6b8c3033c229f8e01f76b8', role:'Blind Reticulum Transport Relay (Dubai ↔ Sweden)', uri:'' },
  { id:'forge', name:'IronPass Forge', kind:'vault', lat:25.2048, lon:55.2865, region:'Dubai', host:'Ventuno-TWO (127.0.0.1:7492)', hash:'646f21f37516483534ee65dd42f7d08f', role:'Sovereign DPP Studio & Ed25519 Ledger (Lock 2)', uri:'bifrost://646f21f37516483534ee65dd42f7d08f/' },
  { id:'asgaard', name:'Asgaard Enterprise', kind:'vault', lat:25.1905, lon:55.2630, region:'Dubai', host:'Ventuno-TWO (127.0.0.1:7495)', hash:'bf8ac1797077050ed362a74d55e121bb', role:'Sovereign Agentic AI OS Workspace (Lock 2)', uri:'bifrost://bf8ac1797077050ed362a74d55e121bb/' },
  { id:'npu-llm', name:'Ventuno Q · Qwen3-4B NPU', kind:'npu', lat:25.2110, lon:55.2580, region:'Dubai', host:'Ventuno-TWO (40 TOPS Hexagon NPU)', hash:'7c59bece4ec5f6e0dd1a063eca029b30', role:'Local Sovereign AI Inference Node', uri:'bifrost://7c59bece4ec5f6e0dd1a063eca029b30/' },
  { id:'huginn-dell', name:'Huginn Chat · Dell Ghost', kind:'vault', lat:25.1815, lon:55.2790, region:'Dubai', host:'Dell Ghost Workstation', hash:'9229b16d5c1b1a3435d842e9a595e1f2', role:'Ed25519 P2P Sovereign Team Chat', uri:'bifrost://9229b16d5c1b1a3435d842e9a595e1f2/' },
  { id:'guatemala', name:'guatemala · Sessrumnir Vault', kind:'vault', lat:25.2360, lon:55.3290, region:'Dubai', host:'192.168.70.12 (0-Port Ghost Pi)', hash:'7b940270ec9ce7685a533112fd603723', role:'Sessrumnir 3D Twins + Microsite + DPPs', uri:'bifrost://7b940270ec9ce7685a533112fd603723/sess/' },
  { id:'db-spark-04', name:'db-spark-04 · MIMIR 128GB', kind:'npu', lat:25.2220, lon:55.3020, region:'Dubai', host:'192.168.0.244 (DGX Spark + NUT UPS)', hash:'', role:'128 GB Super-LLM Compute + UPS Telemetry', uri:'' },
  { id:'ironnode-gw', name:'IronNode-01 · LoRa Gateway', kind:'lora', lat:25.1710, lon:55.2520, region:'Dubai', host:'Heltec V4 (IS_GATEWAY=1)', hash:'', role:'Out-of-Band Sub-GHz RF Core (C2 / Telemetry)', uri:'' },
  { id:'bjarred-relay', name:'Bjärred Relay · Sweden', kind:'relay', lat:55.7220, lon:13.0280, region:'Skåne', host:'192.168.50.197 (Sweden Backbone)', hash:'', role:'Nordic Reticulum Relay ↔ Dubai :14295', uri:'' },
  { id:'ai-one', name:'AI-ONE · MIMIR Compute', kind:'npu', lat:55.7047, lon:13.1910, region:'Skåne', host:'Lund / Skåne (32 GB VRAM)', hash:'', role:'Production Sovereign Compute Server', uri:'' },
  { id:'vellinge-lab11', name:'Vellinge Lab 11 · Public RF', kind:'lora', lat:55.4712, lon:13.0205, region:'Skåne', host:'Starlink Isolated Router + Heltec V3/V4', hash:'', role:'Public EU868 868 MHz LoRa Research (Isolated)', uri:'' }
];

const TUNNELS = [
  ['ventuno-relay', 'bjarred-relay'],
  ['ventuno-relay', 'guatemala'],
  ['ventuno-relay', 'forge'],
  ['ventuno-relay', 'asgaard'],
  ['ventuno-relay', 'npu-llm'],
  ['ventuno-relay', 'huginn-dell'],
  ['ventuno-relay', 'db-spark-04'],
  ['ventuno-relay', 'ironnode-gw'],
  ['bjarred-relay', 'ai-one'],
  ['bjarred-relay', 'vellinge-lab11']
];

const map = L.map('map', { zoomControl: true }).setView([41.5, 34.0], 4);
const tunnelLayer = L.layerGroup().addTo(map);
const nodeLayer = L.layerGroup().addTo(map);
const linkLayer = L.layerGroup().addTo(map);

const OfflineGrid = L.GridLayer.extend({
  createTile: function(coords) {
    const t = document.createElement('canvas');
    const sz = this.getTileSize();
    t.width = sz.x; t.height = sz.y;
    const ctx = t.getContext('2d');
    ctx.fillStyle = '#080d13';
    ctx.fillRect(0, 0, sz.x, sz.y);
    ctx.strokeStyle = 'rgba(36, 49, 64, 0.55)';
    ctx.lineWidth = 1;
    ctx.strokeRect(0, 0, sz.x, sz.y);
    ctx.fillStyle = 'rgba(100, 118, 138, 0.4)';
    ctx.font = '10px ui-monospace, monospace';
    ctx.fillText(`z${coords.z} ${coords.x},${coords.y}`, 8, 16);
    return t;
  }
});

let currentTileLayer = null;
function setBasemap(kind) {
  if (currentTileLayer) map.removeLayer(currentTileLayer);
  const pane = map.getPane('tilePane');
  if (pane) pane.classList.toggle('dark-osm', kind === 'osmDark');
  if (kind === 'offline') {
    currentTileLayer = new OfflineGrid();
    document.getElementById('mode-sub').textContent = 'OFFLINE GHOST GRID · 0 CLEARNET CALLS · 0 EXTERNAL TILES';
  } else if (kind === 'topo') {
    currentTileLayer = L.tileLayer('https://{s}.tile.opentopomap.org/{z}/{x}/{y}.png', { maxZoom: 17, attribution: '&copy; OpenTopoMap' });
    document.getElementById('mode-sub').textContent = 'BUNDLED LEAFLET · OPENTOPOMAP RF TERRAIN · PRIVATE PEERS ONLY';
  } else if (kind === 'sat') {
    currentTileLayer = L.tileLayer('https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}', { maxZoom: 18, attribution: '&copy; Esri' });
    document.getElementById('mode-sub').textContent = 'BUNDLED LEAFLET · ESRI SATELLITE · PRIVATE PEERS ONLY';
  } else {
    currentTileLayer = L.tileLayer('https://tile.openstreetmap.org/{z}/{x}/{y}.png', { maxZoom: 19, attribution: '&copy; OpenStreetMap' });
    document.getElementById('mode-sub').textContent = 'BUNDLED LEAFLET · DARK OSM · PRIVATE PEERS ONLY';
  }
  currentTileLayer.addTo(map);
}
setBasemap('osmDark');

let nodes = [];
let savedLocations = [];
let selectedId = null;
let activeKind = 'all';
let linkMode = false;
let linkA = null;
let linkB = null;
let moveNode = null;
let addingCustomPin = false;

map.on('click', async (ev) => {
  const lat = Number(ev.latlng.lat.toFixed(5));
  const lon = Number(ev.latlng.lng.toFixed(5));
  if (moveNode) {
    const n = moveNode;
    moveNode = null;
    const pinId = n.hash || n.id;
    const rfKm = n.rf_km != null ? n.rf_km : (n.kind === 'lora' ? 15 : 0);
    const kindParam = n.kind === 'lora' ? 'spark' : (n.kind === 'npu' ? 'ai' : n.kind);
    const qs = `id=${encodeURIComponent(pinId)}&label=${encodeURIComponent(n.name)}&kind=${encodeURIComponent(kindParam)}&lat=${lat}&lon=${lon}&rf_km=${rfKm}&region=${encodeURIComponent(n.region || 'Pinned')}&notes=${encodeURIComponent(n.role || '')}`;
    await fetch('/api/locations/save?' + qs + '&_t=' + Date.now()).catch(() => {});
    document.getElementById('link-bar').classList.remove('open');
    await refreshMesh();
    onNodeClick(n.id);
    return;
  }
  if (addingCustomPin) {
    addingCustomPin = false;
    document.getElementById('btn-add-pin').classList.remove('is-active');
    const name = prompt('LoRa / Ghost node name (e.g. Starwalker GW 01):', 'LoRa-Node-' + (savedLocations.length + 1));
    if (!name) { document.getElementById('link-bar').classList.remove('open'); return; }
    const rfStr = prompt('868 MHz RF coverage ring radius in km (0 to hide):', '15');
    const rfKm = Math.max(0, Number(rfStr || 15) || 0);
    const slug = name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || ('lora-' + Date.now());
    const qs = `id=${encodeURIComponent(slug)}&label=${encodeURIComponent(name)}&kind=spark&lat=${lat}&lon=${lon}&rf_km=${rfKm}&region=Private%20LoRa&notes=Heltec%20868MHz%20LoRa`;
    await fetch('/api/locations/save?' + qs + '&_t=' + Date.now()).catch(() => {});
    document.getElementById('link-bar').classList.remove('open');
    await refreshMesh();
  }
});

function startMoveOnMap(id) {
  const n = nodes.find(x => x.id === id);
  if (!n) return;
  addingCustomPin = false;
  moveNode = n;
  const bar = document.getElementById('link-bar');
  bar.classList.add('open');
  bar.innerHTML = `<strong style="color:#5eead4;">📍 MOVE / PIN NODE:</strong> Click anywhere on the map to place <strong>${n.name}</strong> (saved privately to <code>~/.config/bifrost/node_locations.json</code>).`;
}

function startAddPinOnMap() {
  moveNode = null;
  addingCustomPin = !addingCustomPin;
  document.getElementById('btn-add-pin').classList.toggle('is-active', addingCustomPin);
  const bar = document.getElementById('link-bar');
  if (addingCustomPin) {
    bar.classList.add('open');
    bar.innerHTML = '<strong style="color:#fcd34d;">＋ PIN NEW LORA NODE:</strong> Click anywhere on the map to drop a private 868 MHz LoRa node (saved locally, 0 cloud upload).';
  } else {
    bar.classList.remove('open');
  }
}

function exportGhostGeoJson() {
  const fc = {
    type: 'FeatureCollection',
    features: nodes.map(n => ({
      type: 'Feature',
      geometry: { type: 'Point', coordinates: [n.lon, n.lat, 20] },
      properties: {
        id: n.hash || n.id,
        name: n.name,
        protocol: 'rns',
        role: n.kind === 'relay' ? 'backbone' : (n.kind === 'lora' ? 'gateway' : 'client'),
        hardware: n.host || 'BIFROST Ghost Node',
        freqMhz: n.kind === 'lora' ? 868.0 : undefined,
        sf: n.kind === 'lora' ? 9 : undefined,
        notes: `${n.region} · ${n.role}`
      }
    }))
  };
  copyText(JSON.stringify(fc, null, 2));
  const bar = document.getElementById('link-bar');
  bar.classList.add('open');
  bar.innerHTML = `<strong style="color:#5eead4;">📤 COPIED ${fc.features.length} NODES AS GEOJSON:</strong> Paste into <code>mesh.whattio.me</code> → Import / Export to view privately in your browser.`;
}

function haversineKm(a, b) {
  const R = 6371, dLat = (b.lat-a.lat)*Math.PI/180, dLon = (b.lon-a.lon)*Math.PI/180;
  const s = Math.sin(dLat/2)**2 + Math.cos(a.lat*Math.PI/180)*Math.cos(b.lat*Math.PI/180)*Math.sin(dLon/2)**2;
  return 2 * R * Math.asin(Math.sqrt(s));
}
function bearingDeg(a, b) {
  const y = Math.sin((b.lon-a.lon)*Math.PI/180)*Math.cos(b.lat*Math.PI/180);
  const x = Math.cos(a.lat*Math.PI/180)*Math.sin(b.lat*Math.PI/180) - Math.sin(a.lat*Math.PI/180)*Math.cos(b.lat*Math.PI/180)*Math.cos((b.lon-a.lon)*Math.PI/180);
  return ((Math.atan2(y,x)*180/Math.PI)+360)%360;
}

function renderMap() {
  tunnelLayer.clearLayers();
  nodeLayer.clearLayers();
  linkLayer.clearLayers();
  const q = (document.getElementById('q').value || '').trim().toLowerCase();
  const visible = nodes.filter(n => {
    if (activeKind !== 'all' && n.kind !== activeKind) return false;
    if (q && !`${n.name} ${n.hash} ${n.host} ${n.region} ${n.role}`.toLowerCase().includes(q)) return false;
    return true;
  });
  const byId = Object.fromEntries(nodes.map(n => [n.id, n]));

  for (const [aId, bId] of TUNNELS) {
    const a = byId[aId], b = byId[bId];
    if (!a || !b) continue;
    const active = a.online || b.online;
    L.polyline([[a.lat, a.lon], [b.lat, b.lon]], {
      color: active ? '#14b8a6' : '#475569',
      weight: active ? 2.2 : 1.3,
      opacity: active ? 0.72 : 0.35,
      dashArray: active ? '6 5' : '3 5'
    }).addTo(tunnelLayer);
  }
  if (linkA && linkB) {
    L.polyline([[linkA.lat, linkA.lon], [linkB.lat, linkB.lon]], { color: '#f59e0b', weight: 3, opacity: 0.95 }).addTo(linkLayer);
  }

  for (const n of visible) {
    const color = n.kind === 'relay' ? '#14b8a6' : n.kind === 'lora' ? '#f59e0b' : n.kind === 'npu' ? '#a855f7' : '#38bdf8';
    const sel = n.id === selectedId || (linkA && linkA.id === n.id) || (linkB && linkB.id === n.id);
    if (n.rf_km && n.rf_km > 0) {
      L.circle([n.lat, n.lon], {
        radius: n.rf_km * 1000,
        color,
        weight: 1.2,
        dashArray: '5 4',
        fillColor: color,
        fillOpacity: 0.08,
        interactive: false
      }).addTo(tunnelLayer);
    }
    const m = L.circleMarker([n.lat, n.lon], {
      radius: n.kind === 'relay' ? 8 : 6.5,
      color: sel ? '#ffffff' : '#0b0f14',
      weight: sel ? 2.5 : 2,
      fillColor: n.online ? color : '#475569',
      fillOpacity: n.online ? 0.95 : 0.7
    }).addTo(nodeLayer);
    m.bindTooltip(n.name + (n.rf_km ? ` (${n.rf_km} km RF)` : ''), { permanent: false, direction: 'top', className: 'ghost-label' });
    m.on('click', () => onNodeClick(n.id));
  }
}

function renderList() {
  const q = (document.getElementById('q').value || '').trim().toLowerCase();
  const visible = nodes.filter(n => {
    if (activeKind !== 'all' && n.kind !== activeKind) return false;
    if (q && !`${n.name} ${n.hash} ${n.host} ${n.region} ${n.role}`.toLowerCase().includes(q)) return false;
    return true;
  });
  document.getElementById('k-total').textContent = String(nodes.length);
  document.getElementById('k-online').textContent = String(nodes.filter(n => n.online).length);
  document.getElementById('node-list').innerHTML = visible.map(n => {
    const bCls = n.kind === 'relay' ? 'b-relay' : n.kind === 'lora' ? 'b-lora' : n.kind === 'npu' ? 'b-npu' : 'b-vault';
    return `<div class="node-item ${n.id === selectedId ? 'is-selected' : ''}" onclick="onNodeClick('${n.id}')">
      <div class="node-row">
        <div class="node-name"><span class="status-dot ${n.online ? 'on' : 'off'}"></span>${n.name}</div>
        <span class="badge ${bCls}">${n.kind.toUpperCase()}</span>
      </div>
      <div class="node-sub">${n.region} · ${n.hash ? n.hash.slice(0,12) + '…' : n.host}${n.hops != null ? ' · ' + n.hops + ' hop(s)' : ''}</div>
    </div>`;
  }).join('');
}

function renderAll() { renderList(); renderMap(); }

function onNodeClick(id) {
  const n = nodes.find(x => x.id === id);
  if (!n) return;
  if (linkMode) {
    if (!linkA || (linkA && linkB)) { linkA = n; linkB = null; }
    else if (linkA.id !== n.id) { linkB = n; }
    renderLinkBar(); renderMap(); return;
  }
  selectedId = id;
  map.panTo([n.lat, n.lon]);
  renderAll();
  const ins = document.getElementById('inspector');
  ins.classList.add('open');
  document.getElementById('ins-name').textContent = n.name;
  document.getElementById('ins-status').textContent = n.online ? `● ONLINE OVER RETICULUM${n.hops != null ? ' (' + n.hops + ' hop)' : ''}` : '○ STANDBY / CONFIGURED';
  document.getElementById('ins-kv').innerHTML = `
    <div class="ins-k">Region</div><div class="ins-v">${n.region}</div>
    <div class="ins-k">Role</div><div class="ins-v">${n.role}</div>
    <div class="ins-k">Endpoint</div><div class="ins-v">${n.host}</div>
    <div class="ins-k">RNS Hash</div><div class="ins-v">${n.hash || 'Transport / Local Node'}</div>
    <div class="ins-k">Coords</div><div class="ins-v">${n.lat.toFixed(4)}, ${n.lon.toFixed(4)}</div>
  `;
  const acts = document.getElementById('ins-actions');
  acts.innerHTML = '';
  if (n.uri) acts.innerHTML += `<a class="btn btn-primary" style="text-decoration:none;" href="${n.uri}">OPEN IN BIFROST →</a>`;
  if (n.hash) acts.innerHTML += `<button type="button" class="btn" onclick="copyText('${n.uri || ('bifrost://' + n.hash + '/')}')">COPY URI</button>`;
  acts.innerHTML += `<button type="button" class="btn" onclick="startMoveOnMap('${n.id}')">📍 MOVE ON MAP</button>`;
}

function closeInspector() { selectedId = null; document.getElementById('inspector').classList.remove('open'); renderAll(); }
function copyText(txt) {
  const ta = document.createElement('textarea'); ta.value = txt; document.body.appendChild(ta); ta.select();
  try { document.execCommand('copy'); } catch {} ta.remove();
}
function toggleLinkMode() {
  linkMode = !linkMode; linkA = null; linkB = null;
  document.getElementById('btn-link').classList.toggle('is-active', linkMode);
  renderLinkBar(); renderMap();
}
function renderLinkBar() {
  const bar = document.getElementById('link-bar');
  if (!linkMode) { bar.classList.remove('open'); return; }
  bar.classList.add('open');
  if (!linkA) bar.innerHTML = '<strong style="color:#fcd34d;">A→B LINK CHECK:</strong> Click any first Ghost node on the map or sidebar.';
  else if (!linkB) bar.innerHTML = `<strong style="color:#fcd34d;">Node A:</strong> ${linkA.name} — now click Node B.`;
  else {
    const km = haversineKm(linkA, linkB), brg = bearingDeg(linkA, linkB);
    const fspl868 = 32.44 + 20 * Math.log10(Math.max(km, 0.05)) + 20 * Math.log10(868);
    bar.innerHTML = `<div style="font-weight:800;color:#fcd34d;margin-bottom:4px;">A→B LINK ANALYSIS</div>
      <div style="font-family:var(--font-mono);font-size:11px;">${linkA.name} → ${linkB.name}<br>
      Distance: <strong>${km.toFixed(1)} km</strong> · Bearing: <strong>${brg.toFixed(0)}°</strong><br>
      868 MHz FSPL: <strong>${fspl868.toFixed(1)} dB</strong> · Transport: <strong>${km > 150 ? 'Reticulum FastTcp Backbone' : 'LoRa SF9 / LAN'}</strong></div>`;
  }
}
function setKind(k, btn) {
  activeKind = k; document.querySelectorAll('.pill').forEach(p => p.classList.remove('is-active'));
  btn.classList.add('is-active'); renderAll();
}
function focusRegion(r) {
  document.querySelectorAll('.tab-btn').forEach(b => b.classList.toggle('is-active', b.dataset.region === r));
  if (r === 'dubai') {
    map.setView([25.205, 55.285], 12);
    document.getElementById('hud-title').textContent = 'DUBAI GHOST ENCLAVE';
    document.getElementById('hud-desc').textContent = 'Ventuno-TWO (:14295), guatemala (0-port Pi), db-spark-04 MIMIR, and IronNode LoRa Gateway.';
  } else if (r === 'skane') {
    map.setView([55.62, 13.08], 10);
    document.getElementById('hud-title').textContent = 'SKÅNE & BJÄRRED CORRIDOR';
    document.getElementById('hud-desc').textContent = 'Bjärred Sweden Relay, AI-ONE MIMIR, and Vellinge Lab 11 (isolated Starlink public RF lab).';
  } else if (r === 'global') {
    map.setView([30, 20], 2);
    document.getElementById('hud-title').textContent = 'GLOBAL SOVEREIGN OVERVIEW';
    document.getElementById('hud-desc').textContent = 'Private Ghost relays only — switch basemap to Offline Grid for zero clearnet tile calls.';
  } else {
    map.setView([41.5, 34.0], 4);
    document.getElementById('hud-title').textContent = 'DUBAI ↔ SWEDEN GHOST CORRIDOR';
    document.getElementById('hud-desc').textContent = 'Encrypted X25519 + Ed25519 Reticulum backbone across Ventuno-TWO (:14295) ↔ Bjärred Relay.';
  }
}

async function refreshMesh() {
  try {
    const r = await fetch('/api/peers?_t=' + Date.now());
    const d = await r.json();
    const livePeers = d.peers || [];
    const liveRelays = d.relays || [];
    savedLocations = d.node_locations || [];
    const locById = new Map(savedLocations.map(l => [(l.id || '').toLowerCase(), l]));
    document.getElementById('relay-status').textContent = `${liveRelays.length} Relay(s) · ${livePeers.length} Peer(s) · ${savedLocations.length} Pin(s)`;
    document.getElementById('k-ifac').textContent = d.ifac_fingerprint ? 'ON' : 'OFF';

    const cloned = BASE_NODES.map(n => {
      const ov = locById.get((n.hash || '').toLowerCase()) || locById.get((n.id || '').toLowerCase());
      return {
        ...n,
        name: (ov && ov.label) ? ov.label : n.name,
        lat: ov ? ov.lat : n.lat,
        lon: ov ? ov.lon : n.lon,
        region: (ov && ov.region) ? ov.region : n.region,
        rf_km: ov ? ov.rf_km : (n.kind === 'lora' ? 12 : 0),
        online: false,
        hops: null
      };
    });
    for (const n of cloned) {
      if (n.kind === 'relay' && liveRelays.some(rl => n.host.includes(rl) || rl.includes('14295'))) {
        n.online = true; n.hops = 0;
      }
      if (n.hash) {
        const hit = livePeers.find(p => p.hash === n.hash);
        if (hit) { n.online = true; n.hops = hit.hops; }
      }
    }
    let extraIdx = 0;
    for (const p of livePeers) {
      if (!cloned.some(n => n.hash === p.hash)) {
        const ov = locById.get((p.hash || '').toLowerCase());
        const ang = (extraIdx++ * 0.9);
        const lowAlias = (p.alias || '').toLowerCase();
        const inferredKind = lowAlias.includes('lora') || lowAlias.includes('esp32') ? 'lora' : (lowAlias.includes('npu') || lowAlias.includes('llm') ? 'npu' : 'vault');
        cloned.push({
          id: 'dyn-' + p.hash, name: (ov && ov.label) ? ov.label : (p.alias || ('Peer ' + p.hash.slice(0, 8))),
          kind: ov ? (ov.kind === 'spark' ? 'lora' : (ov.kind === 'ai' ? 'npu' : ov.kind)) : inferredKind,
          lat: ov ? ov.lat : (55.65 + 0.04 * Math.sin(ang)), lon: ov ? ov.lon : (13.02 + 0.05 * Math.cos(ang)),
          region: (ov && ov.region) ? ov.region : 'Unpinned (Click Move)', host: 'Reticulum Mesh', hash: p.hash,
          rf_km: ov ? ov.rf_km : (inferredKind === 'lora' ? 15 : 0),
          role: (ov && ov.notes) ? ov.notes : 'Live Discovered Reticulum Node', uri: `bifrost://${p.hash}/`,
          online: Boolean(p.active), hops: p.hops
        });
      }
    }
    // Also plot any purely custom private pinned nodes (e.g. your 4 LoRa nodes / relays)
    for (const loc of savedLocations) {
      const k = (loc.id || '').toLowerCase();
      if (!cloned.some(n => (n.hash || '').toLowerCase() === k || (n.id || '').toLowerCase() === k)) {
        const mappedKind = loc.kind === 'spark' ? 'lora' : (loc.kind === 'ai' ? 'npu' : (loc.kind === 'relay' ? 'relay' : 'vault'));
        cloned.push({
          id: 'pin-' + loc.id, name: loc.label || loc.id, kind: mappedKind,
          lat: loc.lat, lon: loc.lon, region: loc.region || 'Private Pin',
          host: loc.id, hash: /^[0-9a-f]{32}$/i.test(loc.id) ? loc.id : '',
          rf_km: loc.rf_km || 0, role: loc.notes || 'Private Pinned Node',
          uri: /^[0-9a-f]{32}$/i.test(loc.id) ? `bifrost://${loc.id}/` : '',
          online: true, hops: 0
        });
      }
    }
    nodes = cloned;
  } catch {
    nodes = BASE_NODES.map(n => ({ ...n, online: false, hops: null }));
  }
  renderAll();
}
refreshMesh();
setInterval(refreshMesh, 6000);
</script>
</body>
</html>
"####;
