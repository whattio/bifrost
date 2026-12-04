//! Offline Private Ghost Relay Map (`bifrost://home/ghost-map`)
//! 100% Zero-IP, Zero-Clearnet, Zero-CDN — modeled on `whattio/bifrost-mesh-map`.

pub const GHOST_MAP_HTML: &str = r####"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <meta name="color-scheme" content="dark" />
  <title>BIFROST // Private Ghost Relay Map (Offline Zero-IP)</title>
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
      --text-dim: #64768a;
      --rns: #14b8a6;
      --mc: #f59e0b;
      --mt: #38bdf8;
      --ok: #22c55e;
      --warn: #f59e0b;
      --danger: #ef4444;
      --font-sans: -apple-system, BlinkMacSystemFont, "Inter", "Segoe UI", Roboto, sans-serif;
      --font-mono: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    }
    *, *::before, *::after { box-sizing: border-box; }
    html, body {
      margin: 0;
      padding: 0;
      height: 100%;
      background: var(--bg);
      color: var(--text);
      font-family: var(--font-sans);
      font-size: 13px;
      line-height: 1.45;
      overflow: hidden;
    }
    body {
      padding-top: 34px;
      display: flex;
      flex-direction: column;
    }
    .topbar {
      height: 52px;
      flex: 0 0 auto;
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 12px;
      padding: 0 14px;
      background: var(--surface);
      border-bottom: 1px solid var(--border);
    }
    .brand { display: flex; align-items: center; gap: 10px; min-width: 0; }
    .brand-bars { display: inline-flex; align-items: flex-end; gap: 3px; height: 22px; }
    .brand-bars i { display: block; width: 4px; border-radius: 2px; font-style: normal; }
    .bar-rns { height: 22px; background: var(--rns); }
    .bar-mc { height: 15px; background: var(--mc); }
    .bar-mt { height: 18px; background: var(--mt); }
    .brand-title { font-size: 14px; font-weight: 800; letter-spacing: 0.02em; color: #fff; }
    .brand-sub { font-size: 10.5px; color: var(--text-muted); font-family: var(--font-mono); }
    .ghost-pill {
      display: inline-flex; align-items: center; gap: 6px;
      padding: 3px 9px; border-radius: 999px;
      background: rgba(20, 184, 166, 0.14);
      border: 1px solid rgba(20, 184, 166, 0.45);
      color: #5eead4; font-family: var(--font-mono); font-size: 10.5px; font-weight: 700;
      white-space: nowrap;
    }
    .ghost-pill .dot { width: 7px; height: 7px; border-radius: 50%; background: var(--ok); box-shadow: 0 0 8px var(--ok); }
    .region-tabs { display: flex; gap: 6px; flex-wrap: wrap; }
    .tab-btn, .btn {
      appearance: none; -webkit-appearance: none;
      border: 1px solid var(--border-strong);
      background: var(--surface-2);
      color: var(--text);
      padding: 6px 11px;
      border-radius: 8px;
      font-size: 11.5px;
      font-weight: 700;
      cursor: pointer;
      transition: all 0.15s ease;
      font-family: inherit;
      white-space: nowrap;
    }
    .tab-btn:hover, .btn:hover { border-color: var(--rns); color: #fff; }
    .tab-btn.is-active { background: rgba(20, 184, 166, 0.18); border-color: var(--rns); color: #5eead4; }
    .btn-primary { background: linear-gradient(135deg, #0d9488, #14b8a6); border-color: #14b8a6; color: #04100e; }
    .btn-primary:hover { filter: brightness(1.1); color: #020807; }
    .btn.is-active { background: rgba(245, 158, 11, 0.18); border-color: var(--mc); color: #fcd34d; }
    .topbar-actions { display: flex; align-items: center; gap: 8px; }

    .workspace {
      flex: 1 1 auto;
      min-height: 0;
      display: grid;
      grid-template-columns: 310px 1fr;
    }
    .sidebar {
      background: var(--surface);
      border-right: 1px solid var(--border);
      display: flex;
      flex-direction: column;
      min-height: 0;
      overflow: hidden;
    }
    .side-sec { padding: 12px; border-bottom: 1px solid var(--border); }
    .sec-title {
      font-size: 10.5px; font-weight: 800; letter-spacing: 0.08em;
      text-transform: uppercase; color: var(--text-muted); margin-bottom: 8px;
      display: flex; justify-content: space-between; align-items: center;
    }
    .search-box {
      width: 100%;
      appearance: none; -webkit-appearance: none;
      background: var(--bg);
      border: 1px solid var(--border-strong);
      color: var(--text);
      padding: 7px 10px;
      border-radius: 8px;
      font-size: 12px;
      outline: none;
    }
    .search-box:focus { border-color: var(--rns); }
    .filter-pills { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 8px; }
    .pill {
      appearance: none; -webkit-appearance: none;
      background: var(--surface-2);
      border: 1px solid var(--border);
      color: var(--text-muted);
      padding: 4px 8px;
      border-radius: 999px;
      font-size: 11px;
      font-weight: 700;
      cursor: pointer;
    }
    .pill.is-active { background: rgba(20, 184, 166, 0.16); border-color: var(--rns); color: #5eead4; }
    .kpis { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; margin-top: 8px; }
    .kpi { background: var(--bg); border: 1px solid var(--border); border-radius: 8px; padding: 6px 8px; }
    .kpi-v { font-size: 15px; font-weight: 800; font-family: var(--font-mono); color: #fff; }
    .kpi-l { font-size: 9.5px; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; }
    .node-list { flex: 1 1 auto; overflow-y: auto; padding: 8px 10px; display: flex; flex-direction: column; gap: 6px; }
    .node-item {
      background: var(--surface-2);
      border: 1px solid var(--border);
      border-radius: 10px;
      padding: 8px 10px;
      cursor: pointer;
      transition: all 0.12s ease;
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

    .map-stage {
      position: relative;
      background: radial-gradient(circle at 50% 40%, #101926 0%, #070b10 100%);
      overflow: hidden;
      user-select: none;
    }
    svg#map-svg { width: 100%; height: 100%; display: block; cursor: grab; }
    svg#map-svg:active { cursor: grabbing; }

    .hud-overlay {
      position: absolute; top: 12px; left: 12px;
      display: flex; flex-direction: column; gap: 8px;
      pointer-events: none;
      max-width: 340px;
    }
    .hud-card {
      pointer-events: auto;
      background: rgba(17, 24, 33, 0.92);
      border: 1px solid var(--border-strong);
      border-radius: 10px;
      padding: 9px 12px;
      font-size: 11px;
    }
    .zoom-controls {
      position: absolute; bottom: 16px; left: 12px;
      display: flex; flex-direction: column; gap: 4px;
    }
    .zoom-btn {
      width: 32px; height: 32px; border-radius: 8px;
      border: 1px solid var(--border-strong); background: rgba(17, 24, 33, 0.92);
      color: #fff; font-size: 16px; font-weight: 800; cursor: pointer;
    }
    .zoom-btn:hover { border-color: var(--rns); color: #5eead4; }

    .inspector {
      position: absolute; top: 12px; right: 12px; width: 320px;
      max-height: calc(100% - 24px); overflow-y: auto;
      background: rgba(17, 24, 33, 0.95);
      border: 1px solid var(--border-strong);
      border-radius: 12px;
      padding: 13px;
      box-shadow: 0 16px 40px rgba(0,0,0,0.55);
      display: none;
    }
    .inspector.open { display: block; }
    .ins-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 8px; margin-bottom: 8px; }
    .ins-title { font-size: 14px; font-weight: 800; color: #fff; }
    .ins-kv { display: grid; grid-template-columns: 92px 1fr; gap: 5px 8px; font-size: 11px; margin: 10px 0; }
    .ins-k { color: var(--text-muted); font-family: var(--font-mono); }
    .ins-v { color: #e6edf3; font-family: var(--font-mono); word-break: break-all; }
    .ins-actions { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 10px; }
    .link-bar {
      position: absolute; bottom: 16px; right: 12px;
      background: rgba(17, 24, 33, 0.95);
      border: 1px solid rgba(245, 158, 11, 0.55);
      border-radius: 10px;
      padding: 10px 13px;
      font-size: 11.5px;
      max-width: 420px;
      display: none;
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
        <div class="brand-sub">OFFLINE VECTOR CARTOGRAPHY · LIVE RETICULUM PEERS · 0 CLEARNET CALLS</div>
      </div>
      <span class="ghost-pill"><span class="dot"></span>GHOST MODE · 0 EXTERNAL TILES</span>
    </div>

    <nav class="region-tabs">
      <button type="button" class="tab-btn is-active" data-region="corridor" onclick="focusRegion('corridor')">Dubai ↔ Sweden</button>
      <button type="button" class="tab-btn" data-region="dubai" onclick="focusRegion('dubai')">Dubai Enclave</button>
      <button type="button" class="tab-btn" data-region="skane" onclick="focusRegion('skane')">Skåne &amp; Bjärred</button>
      <button type="button" class="tab-btn" data-region="global" onclick="focusRegion('global')">Global</button>
    </nav>

    <div class="topbar-actions">
      <button type="button" id="btn-link" class="btn" onclick="toggleLinkMode()">A→B Link Check</button>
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

    <section class="map-stage" id="map-stage">
      <svg id="map-svg" viewBox="0 0 1200 700" preserveAspectRatio="xMidYMid slice">
        <g id="viewport">
          <g id="graticule"></g>
          <g id="landmasses"></g>
          <g id="links-layer"></g>
          <g id="nodes-layer"></g>
        </g>
      </svg>

      <div class="hud-overlay">
        <div class="hud-card" id="region-hud">
          <div style="font-weight:800;color:#5eead4;margin-bottom:3px;" id="hud-title">DUBAI ↔ SWEDEN GHOST CORRIDOR</div>
          <div style="color:var(--text-muted);" id="hud-desc">Encrypted X25519 + Ed25519 Reticulum backbone across Ventuno-TWO (:14295) ↔ Bjärred Relay. Zero clearnet tile requests.</div>
        </div>
      </div>

      <div class="zoom-controls">
        <button type="button" class="zoom-btn" onclick="zoomBy(1.35)" title="Zoom In">+</button>
        <button type="button" class="zoom-btn" onclick="zoomBy(0.74)" title="Zoom Out">−</button>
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

<script>
// Known Private Ghost Topology + Auto-Discovered Reticulum Peers
const BASE_NODES = [
  { id:'ventuno-relay', name:'Ventuno-TWO Relay (:14295)', kind:'relay', lat:25.197, lon:55.274, region:'Dubai', host:'192.168.0.223:14295', hash:'888e11a5fd6b8c3033c229f8e01f76b8', role:'Blind Reticulum Transport Relay (Dubai ↔ Sweden)', uri:'' },
  { id:'forge', name:'IronPass Forge', kind:'vault', lat:25.205, lon:55.292, region:'Dubai', host:'Ventuno-TWO (127.0.0.1:7492)', hash:'646f21f37516483534ee65dd42f7d08f', role:'Sovereign DPP Studio & Ed25519 Ledger (Lock 2)', uri:'bifrost://646f21f37516483534ee65dd42f7d08f/' },
  { id:'asgaard', name:'Asgaard Enterprise', kind:'vault', lat:25.188, lon:55.260, region:'Dubai', host:'Ventuno-TWO (127.0.0.1:7495)', hash:'bf8ac1797077050ed362a74d55e121bb', role:'Sovereign Agentic AI OS Workspace (Lock 2)', uri:'bifrost://bf8ac1797077050ed362a74d55e121bb/' },
  { id:'npu-llm', name:'Ventuno Q · Qwen3-4B NPU', kind:'npu', lat:25.212, lon:55.255, region:'Dubai', host:'Ventuno-TWO (40 TOPS Hexagon NPU)', hash:'7c59bece4ec5f6e0dd1a063eca029b30', role:'Local Sovereign AI Inference Node', uri:'bifrost://7c59bece4ec5f6e0dd1a063eca029b30/' },
  { id:'huginn-dell', name:'Huginn Chat · Dell Ghost', kind:'vault', lat:25.176, lon:55.280, region:'Dubai', host:'Dell Ghost Workstation', hash:'9229b16d5c1b1a3435d842e9a595e1f2', role:'Ed25519 P2P Sovereign Team Chat', uri:'bifrost://9229b16d5c1b1a3435d842e9a595e1f2/' },
  { id:'guatemala', name:'guatemala · Sessrumnir Vault', kind:'vault', lat:25.242, lon:55.340, region:'Dubai', host:'192.168.70.12 (0-Port Ghost Pi)', hash:'7b940270ec9ce7685a533112fd603723', role:'Sessrumnir 3D Twins + Microsite + DPPs', uri:'bifrost://7b940270ec9ce7685a533112fd603723/sess/' },
  { id:'db-spark-04', name:'db-spark-04 · MIMIR 128GB', kind:'npu', lat:25.230, lon:55.310, region:'Dubai', host:'192.168.0.244 (DGX Spark + NUT UPS)', hash:'', role:'128 GB Super-LLM Compute + UPS Telemetry', uri:'' },
  { id:'ironnode-gw', name:'IronNode-01 · LoRa Gateway', kind:'lora', lat:25.165, lon:55.245, region:'Dubai', host:'Heltec V4 (IS_GATEWAY=1)', hash:'', role:'Out-of-Band Sub-GHz RF Core (C2 / Telemetry)', uri:'' },
  { id:'bjarred-relay', name:'Bjärred Relay · Sweden', kind:'relay', lat:55.722, lon:13.028, region:'Skåne', host:'192.168.50.197 (Sweden Backbone)', hash:'', role:'Nordic Reticulum Relay ↔ Dubai :14295', uri:'' },
  { id:'ai-one', name:'AI-ONE · MIMIR Compute', kind:'npu', lat:55.704, lon:13.191, region:'Skåne', host:'Lund / Skåne (32 GB VRAM)', hash:'', role:'Production Sovereign Compute Server', uri:'' },
  { id:'vellinge-lab11', name:'Vellinge Lab 11 · Public RF', kind:'lora', lat:55.471, lon:13.020, region:'Skåne', host:'Starlink Isolated Router + Heltec V3/V4', hash:'', role:'Public EU868 868 MHz LoRa Research (Isolated)', uri:'' }
];

const TUNNELS = [
  ['ventuno-relay', 'bjarred-relay', 'Reticulum FastTcp Backbone (:14295)'],
  ['ventuno-relay', 'guatemala', 'Airlock Tunnel (:14242)'],
  ['ventuno-relay', 'forge', 'Loopback RNS'],
  ['ventuno-relay', 'asgaard', 'Loopback RNS'],
  ['ventuno-relay', 'npu-llm', 'Loopback RNS'],
  ['ventuno-relay', 'huginn-dell', 'FastTcp LAN'],
  ['ventuno-relay', 'db-spark-04', 'LAN Enclave'],
  ['ventuno-relay', 'ironnode-gw', 'USB / UDP 14299 Bridge'],
  ['bjarred-relay', 'ai-one', 'Sweden Enclave'],
  ['bjarred-relay', 'vellinge-lab11', 'RF Reference (Isolated)']
];

// Simplified offline continent/coastline polygons [lon, lat] for crisp dark vector cartography
const LAND_POLYGONS = [
  // Scandinavia + Europe
  [[-9,36],[-9,43],[-2,43],[2,51],[8,54],[8,58],[5,61],[11,65],[18,69],[28,71],[32,69],[28,60],[21,60],[18,55],[14,54],[12,56],[10,58],[11,55],[13,55],[19,54],[24,57],[28,60],[40,65],[50,68],[60,68],[60,42],[40,42],[30,46],[28,41],[24,38],[18,40],[14,45],[10,44],[5,43],[0,39],[-5,36]],
  // UK & Ireland
  [[-6,50],[-5,58],[-2,58],[1,53],[1,51]], [[-10,52],[-9,55],[-6,54],[-7,52]],
  // Arabian Peninsula + Middle East + North Africa
  [[32,31],[36,37],[45,38],[50,30],[56,26],[59,22],[54,17],[45,12],[43,13],[39,21],[34,28],[32,31]],
  [[-17,15],[-13,28],[-6,36],[10,37],[11,33],[25,32],[32,31],[35,25],[43,12],[51,12],[49,5],[40,-5],[35,-25],[20,-35],[15,-25],[12,-5],[9,4],[0,5],[-10,5],[-17,15]],
  // Asia (simplified)
  [[50,42],[60,68],[100,72],[140,68],[170,66],[160,55],[140,45],[130,35],[122,30],[115,22],[105,10],[100,2],[104,1],[100,14],[90,22],[80,8],[72,20],[66,25],[56,26],[50,30]],
  // Australia
  [[114,-22],[130,-12],[142,-11],[153,-26],[149,-38],[138,-35],[115,-34]],
  // North & South America
  [[-168,65],[-130,70],[-95,70],[-60,55],[-55,47],[-75,35],[-81,25],[-90,29],[-97,20],[-84,10],[-78,8],[-92,15],[-110,24],[-124,42],[-135,58],[-160,60]],
  [[-78,8],[-62,10],[-50,0],[-35,-6],[-40,-22],[-58,-38],[-68,-54],[-75,-46],[-71,-30],[-80,-5]]
];

let nodes = [];
let selectedId = null;
let activeKind = 'all';
let linkMode = false;
let linkA = null;
let linkB = null;
let livePeers = [];
let liveRelays = [];
let view = { cx: 34, cy: 40, scale: 8.5 }; // degrees -> SVG transform

function proj(lon, lat) {
  // Simple equirectangular-ish projection centered at (view.cx, view.cy)
  const x = 600 + (lon - view.cx) * view.scale;
  const y = 350 - (lat - view.cy) * (view.scale * 1.32);
  return [x, y];
}

function drawBaseMap() {
  const grat = document.getElementById('graticule');
  let gHtml = '';
  for (let lon = -180; lon <= 180; lon += 15) {
    const [x1, y1] = proj(lon, 85);
    const [x2, y2] = proj(lon, -65);
    gHtml += `<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" stroke="rgba(36,49,64,0.45)" stroke-width="1"/>`;
  }
  for (let lat = -60; lat <= 75; lat += 15) {
    const [x1, y1] = proj(-180, lat);
    const [x2, y2] = proj(180, lat);
    gHtml += `<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" stroke="rgba(36,49,64,0.45)" stroke-width="1"/>`;
  }
  grat.innerHTML = gHtml;

  const land = document.getElementById('landmasses');
  land.innerHTML = LAND_POLYGONS.map(poly => {
    const pts = poly.map(([lon, lat]) => proj(lon, lat).join(',')).join(' ');
    return `<polygon points="${pts}" fill="#141e2b" stroke="#26384d" stroke-width="1.2" stroke-linejoin="round"/>`;
  }).join('');
}

function haversineKm(a, b) {
  const R = 6371;
  const dLat = (b.lat - a.lat) * Math.PI / 180;
  const dLon = (b.lon - a.lon) * Math.PI / 180;
  const s = Math.sin(dLat/2)**2 + Math.cos(a.lat*Math.PI/180)*Math.cos(b.lat*Math.PI/180)*Math.sin(dLon/2)**2;
  return 2 * R * Math.asin(Math.sqrt(s));
}

function bearingDeg(a, b) {
  const y = Math.sin((b.lon-a.lon)*Math.PI/180) * Math.cos(b.lat*Math.PI/180);
  const x = Math.cos(a.lat*Math.PI/180)*Math.sin(b.lat*Math.PI/180) - Math.sin(a.lat*Math.PI/180)*Math.cos(b.lat*Math.PI/180)*Math.cos((b.lon-a.lon)*Math.PI/180);
  return ((Math.atan2(y, x)*180/Math.PI) + 360) % 360;
}

function renderMap() {
  drawBaseMap();
  const q = (document.getElementById('q').value || '').trim().toLowerCase();
  const visible = nodes.filter(n => {
    if (activeKind !== 'all' && n.kind !== activeKind) return false;
    if (q && !`${n.name} ${n.hash} ${n.host} ${n.region} ${n.role}`.toLowerCase().includes(q)) return false;
    return true;
  });
  const byId = Object.fromEntries(nodes.map(n => [n.id, n]));

  // Draw tunnels
  const linksEl = document.getElementById('links-layer');
  let lHtml = '';
  for (const [aId, bId, label] of TUNNELS) {
    const a = byId[aId], b = byId[bId];
    if (!a || !b) continue;
    const [x1, y1] = proj(a.lon, a.lat);
    const [x2, y2] = proj(b.lon, b.lat);
    const active = a.online || b.online;
    lHtml += `<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" stroke="${active ? 'rgba(20,184,166,0.55)' : 'rgba(100,118,138,0.28)'}" stroke-width="${active ? 1.8 : 1.1}" stroke-dasharray="${active ? '6 4' : '3 4'}"><title>${label}</title></line>`;
  }
  if (linkA && linkB) {
    const [x1, y1] = proj(linkA.lon, linkA.lat);
    const [x2, y2] = proj(linkB.lon, linkB.lat);
    lHtml += `<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" stroke="#f59e0b" stroke-width="2.5"/>`;
  }
  linksEl.innerHTML = lHtml;

  // Draw nodes
  const nodesEl = document.getElementById('nodes-layer');
  nodesEl.innerHTML = visible.map(n => {
    const [x, y] = proj(n.lon, n.lat);
    const color = n.kind === 'relay' ? '#14b8a6' : n.kind === 'lora' ? '#f59e0b' : n.kind === 'npu' ? '#a855f7' : '#38bdf8';
    const sel = n.id === selectedId || (linkA && linkA.id === n.id) || (linkB && linkB.id === n.id);
    const r = n.kind === 'relay' ? 8 : 6;
    return `<g transform="translate(${x},${y})" style="cursor:pointer" onclick="onNodeClick('${n.id}')">
      ${n.online ? `<circle r="${r + 6}" fill="${color}" fill-opacity="0.16"/>` : ''}
      ${sel ? `<circle r="${r + 9}" fill="none" stroke="#fff" stroke-width="1.6" stroke-dasharray="3 2"/>` : ''}
      <circle r="${r}" fill="${n.online ? color : '#334155'}" stroke="#0b0f14" stroke-width="2"/>
      <text x="${r + 6}" y="4" fill="${n.online ? '#e6edf3' : '#93a4b8'}" font-size="11" font-weight="700" font-family="ui-monospace, monospace">${n.name}</text>
    </g>`;
  }).join('');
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

function renderAll() {
  renderList();
  renderMap();
}

function onNodeClick(id) {
  const n = nodes.find(x => x.id === id);
  if (!n) return;
  if (linkMode) {
    if (!linkA || (linkA && linkB)) { linkA = n; linkB = null; }
    else if (linkA.id !== n.id) { linkB = n; }
    renderLinkBar();
    renderMap();
    return;
  }
  selectedId = id;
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
    <div class="ins-k">Coords</div><div class="ins-v">${n.lat.toFixed(3)}, ${n.lon.toFixed(3)}</div>
  `;
  const acts = document.getElementById('ins-actions');
  acts.innerHTML = '';
  if (n.uri) {
    acts.innerHTML += `<a class="btn btn-primary" style="text-decoration:none;" href="${n.uri}">OPEN IN BIFROST →</a>`;
  }
  if (n.hash) {
    acts.innerHTML += `<button type="button" class="btn" onclick="copyText('${n.uri || ('bifrost://' + n.hash + '/')}')">COPY URI</button>`;
  }
}

function closeInspector() {
  selectedId = null;
  document.getElementById('inspector').classList.remove('open');
  renderAll();
}

function copyText(txt) {
  const ta = document.createElement('textarea');
  ta.value = txt; document.body.appendChild(ta); ta.select();
  try { document.execCommand('copy'); } catch {}
  ta.remove();
}

function toggleLinkMode() {
  linkMode = !linkMode;
  linkA = null; linkB = null;
  document.getElementById('btn-link').classList.toggle('is-active', linkMode);
  renderLinkBar();
  renderMap();
}

function renderLinkBar() {
  const bar = document.getElementById('link-bar');
  if (!linkMode) { bar.classList.remove('open'); return; }
  bar.classList.add('open');
  if (!linkA) {
    bar.innerHTML = '<strong style="color:#fcd34d;">A→B LINK CHECK:</strong> Click any first Ghost node on the map or sidebar.';
  } else if (!linkB) {
    bar.innerHTML = `<strong style="color:#fcd34d;">Node A:</strong> ${linkA.name} — now click Node B.`;
  } else {
    const km = haversineKm(linkA, linkB);
    const brg = bearingDeg(linkA, linkB);
    const fspl868 = 32.44 + 20 * Math.log10(Math.max(km, 0.05)) + 20 * Math.log10(868);
    bar.innerHTML = `<div style="font-weight:800;color:#fcd34d;margin-bottom:4px;">A→B LINK ANALYSIS</div>
      <div style="font-family:var(--font-mono);font-size:11px;">
        ${linkA.name} → ${linkB.name}<br>
        Distance: <strong>${km.toFixed(1)} km</strong> · Bearing: <strong>${brg.toFixed(0)}°</strong><br>
        868 MHz FSPL: <strong>${fspl868.toFixed(1)} dB</strong> · Transport: <strong>${km > 150 ? 'Reticulum FastTcp Backbone' : 'LoRa SF9 / LAN'}</strong>
      </div>`;
  }
}

function setKind(k, btn) {
  activeKind = k;
  document.querySelectorAll('.pill').forEach(p => p.classList.remove('is-active'));
  btn.classList.add('is-active');
  renderAll();
}

function focusRegion(r) {
  document.querySelectorAll('.tab-btn').forEach(b => b.classList.toggle('is-active', b.dataset.region === r));
  if (r === 'dubai') {
    view = { cx: 55.29, cy: 25.20, scale: 620 };
    document.getElementById('hud-title').textContent = 'DUBAI GHOST ENCLAVE';
    document.getElementById('hud-desc').textContent = 'Ventuno-TWO (:14295), guatemala (0-port Pi), db-spark-04 MIMIR, and IronNode LoRa Gateway. 0 open server ports.';
  } else if (r === 'skane') {
    view = { cx: 13.08, cy: 55.63, scale: 360 };
    document.getElementById('hud-title').textContent = 'SKÅNE & BJÄRRED CORRIDOR';
    document.getElementById('hud-desc').textContent = 'Bjärred Sweden Relay, AI-ONE MIMIR, and Vellinge Lab 11 (isolated Starlink public RF lab).';
  } else if (r === 'global') {
    view = { cx: 15, cy: 22, scale: 3.1 };
    document.getElementById('hud-title').textContent = 'GLOBAL SOVEREIGN OVERVIEW';
    document.getElementById('hud-desc').textContent = '100% offline vector cartography — zero external map tiles or DNS.';
  } else {
    view = { cx: 34, cy: 41, scale: 12 };
    document.getElementById('hud-title').textContent = 'DUBAI ↔ SWEDEN GHOST CORRIDOR';
    document.getElementById('hud-desc').textContent = 'Encrypted X25519 + Ed25519 Reticulum backbone across Ventuno-TWO (:14295) ↔ Bjärred Relay. Zero clearnet tile requests.';
  }
  renderMap();
}

function zoomBy(factor) {
  view.scale = Math.max(2.2, Math.min(1800, view.scale * factor));
  renderMap();
}

// Pan & Wheel Zoom
(function initPanZoom() {
  const svg = document.getElementById('map-svg');
  let dragging = false, sx = 0, sy = 0, scx = 0, scy = 0;
  svg.addEventListener('mousedown', e => {
    if (e.target.closest('g[onclick]')) return;
    dragging = true; sx = e.clientX; sy = e.clientY; scx = view.cx; scy = view.cy;
  });
  window.addEventListener('mousemove', e => {
    if (!dragging) return;
    const rect = svg.getBoundingClientRect();
    const dx = (e.clientX - sx) * (1200 / rect.width);
    const dy = (e.clientY - sy) * (700 / rect.height);
    view.cx = scx - dx / view.scale;
    view.cy = scy + dy / (view.scale * 1.32);
    renderMap();
  });
  window.addEventListener('mouseup', () => { dragging = false; });
  svg.addEventListener('wheel', e => {
    e.preventDefault();
    zoomBy(e.deltaY < 0 ? 1.18 : 0.85);
  }, { passive: false });
})();

async function refreshMesh() {
  try {
    const r = await fetch('/api/peers?_t=' + Date.now());
    const d = await r.json();
    livePeers = d.peers || [];
    liveRelays = d.relays || [];
    document.getElementById('relay-status').textContent = `${liveRelays.length} Relay(s) · ${livePeers.length} Peer(s)`;
    document.getElementById('k-ifac').textContent = d.ifac_active ? 'ON' : 'OFF';

    const cloned = BASE_NODES.map(n => ({ ...n, online: false, hops: null }));
    for (const n of cloned) {
      if (n.kind === 'relay' && liveRelays.some(rl => n.host.includes(rl) || rl.includes('14295'))) {
        n.online = true; n.hops = 0;
      }
      if (n.hash) {
        const hit = livePeers.find(p => p.hash === n.hash);
        if (hit) { n.online = true; n.hops = hit.hops; }
      }
    }
    // Append any dynamically discovered Reticulum peers not in BASE_NODES
    let extraIdx = 0;
    for (const p of livePeers) {
      if (!cloned.some(n => n.hash === p.hash)) {
        const ang = (extraIdx++ * 0.9);
        cloned.push({
          id: 'dyn-' + p.hash,
          name: p.alias || ('Peer ' + p.hash.slice(0, 8)),
          kind: (p.alias || '').toLowerCase().includes('npu') ? 'npu' : 'vault',
          lat: 25.21 + 0.045 * Math.sin(ang),
          lon: 55.28 + 0.055 * Math.cos(ang),
          region: 'Auto-Discovered',
          host: 'Reticulum Mesh',
          hash: p.hash,
          role: 'Live Discovered Reticulum Vault',
          uri: `bifrost://${p.hash}/`,
          online: true,
          hops: p.hops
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
