//! Built-in Sovereign Start Page (Google-Style Single-Omnibox Ventuno Q AI),
//! IronPass JSON-Only DPP Viewer & Floating HUD.
//! Served strictly from Rust memory on `citadel://home/` and `ironpass://` (0 network, 0 HTTP sockets).

pub const HOME_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>BIFROST — The Reticulum Ghost Browser</title>
<link rel="icon" type="image/png" href="bifrost://home/icons/bifrost.png" />
<style>
  :root {
    --bg: #050907;
    --surface: rgba(11, 20, 15, 0.90);
    --surface2: rgba(15, 28, 21, 0.94);
    --surface-hover: rgba(24, 42, 32, 0.96);
    --lime: #84cc16;
    --emerald: #10b981;
    --holo: #38bdf8;
    --amber: #f59e0b;
    --violet: #a78bfa;
    --danger: #f87171;
    --text: #f3faf6;
    --muted: #8ea99a;
    --border: rgba(148, 198, 168, 0.18);
    --border-strong: rgba(132, 204, 22, 0.45);
  }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  html, body { height: 100%; }
  body {
    min-height: 100vh;
    background:
      radial-gradient(ellipse 68% 42% at 50% 18%, rgba(132, 204, 22, 0.09), transparent 65%),
      radial-gradient(ellipse 50% 36% at 85% 90%, rgba(56, 189, 248, 0.07), transparent 60%),
      var(--bg);
    color: var(--text);
    font-family: system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif;
    display: flex;
    flex-direction: column;
    overflow-x: hidden;
  }
  .mono { font-family: ui-monospace, 'JetBrains Mono', SFMono-Regular, Menlo, monospace; }

  /* Calm Single-Row Surface Top Bar */
  .topbar {
    width: 100%;
    padding: 14px 22px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: nowrap;
    z-index: 10;
  }
  .top-left, .top-right { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }

  .status-chip {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 6px 12px;
    border-radius: 999px;
    font-size: 11.5px;
    font-weight: 700;
    letter-spacing: 0.02em;
    background: rgba(12, 22, 16, 0.90);
    border: 1px solid var(--border);
    color: var(--muted);
    transition: all 0.16s ease;
  }
  button.status-chip { cursor: pointer; font-family: inherit; }
  button.status-chip:hover { background: var(--surface-hover); border-color: rgba(56, 189, 248, 0.55); color: #fff; }
  .status-chip.online {
    border-color: rgba(132, 204, 22, 0.45);
    background: rgba(132, 204, 22, 0.12);
    color: #d9f99d;
  }
  .status-chip.mesh {
    border-color: rgba(56, 189, 248, 0.48);
    background: rgba(56, 189, 248, 0.12);
    color: #bae6fd;
  }
  .status-chip.waiting {
    border-color: rgba(245, 158, 11, 0.45);
    background: rgba(245, 158, 11, 0.11);
    color: #fde68a;
  }
  .status-chip.offline {
    border-color: rgba(245, 158, 11, 0.36);
    background: rgba(24, 18, 10, 0.88);
    color: #fcd34d;
  }
  .dot {
    width: 7px; height: 7px; border-radius: 50%;
    background: var(--amber);
    box-shadow: 0 0 8px var(--amber);
    flex-shrink: 0;
  }
  .status-chip.online .dot {
    background: var(--lime);
    box-shadow: 0 0 9px var(--lime);
  }
  .status-chip.mesh .dot {
    background: var(--holo);
    box-shadow: 0 0 9px var(--holo);
  }
  .status-chip .chev { opacity: 0.65; font-size: 10px; margin-left: 2px; }

  .top-btn {
    display: inline-flex; align-items: center; gap: 6px;
    background: rgba(12, 22, 16, 0.88);
    color: #d4e8dc;
    border: 1px solid var(--border);
    border-radius: 999px;
    padding: 6px 13px;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.15s ease;
    text-decoration: none;
  }
  .top-btn:hover { background: var(--surface-hover); border-color: rgba(132,204,22,0.45); color: #fff; }
  .top-btn.active { border-color: rgba(167,139,250,0.6); background: rgba(167,139,250,0.16); color: #ddd6fe; }
  .top-badge {
    display: inline-flex; align-items: center; justify-content: center;
    min-width: 18px; height: 18px; padding: 0 5px;
    border-radius: 999px; font-size: 10px; font-weight: 800;
    background: rgba(56, 189, 248, 0.16); color: #7dd3fc;
    border: 1px solid rgba(56, 189, 248, 0.35);
  }

  /* Situation-Aware Guide Card (Plain-English Contextual Assistant) */
  .situation-card {
    width: 100%;
    max-width: 740px;
    margin-bottom: 18px;
    background: linear-gradient(155deg, rgba(13, 25, 19, 0.96), rgba(7, 15, 12, 0.96));
    border: 1px solid rgba(245, 158, 11, 0.38);
    border-radius: 16px;
    padding: 15px 18px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    box-shadow: 0 12px 34px rgba(0, 0, 0, 0.42);
    transition: all 0.2s ease;
  }
  .situation-card.tone-info { border-color: rgba(56, 189, 248, 0.42); }
  .situation-card.tone-warn { border-color: rgba(245, 158, 11, 0.44); }
  .situation-card.tone-ok { border-color: rgba(132, 204, 22, 0.44); }
  .situation-card.hidden { display: none; }
  .stage.chat-active .situation-card { display: none; }
  .sit-head {
    display: flex; align-items: flex-start; justify-content: space-between; gap: 10px;
  }
  .sit-eyebrow {
    font-size: 10px; font-weight: 800; letter-spacing: 0.09em;
    color: #fcd34d; margin-bottom: 3px;
  }
  .situation-card.tone-info .sit-eyebrow { color: #7dd3fc; }
  .situation-card.tone-ok .sit-eyebrow { color: #bef264; }
  .sit-title { font-size: 15.5px; font-weight: 800; color: #ffffff; line-height: 1.3; }
  .sit-body { font-size: 13px; color: #c7ddd0; line-height: 1.5; }
  .sit-relays {
    display: flex; flex-direction: column; gap: 5px;
    padding: 9px 11px; border-radius: 10px;
    background: rgba(3, 9, 6, 0.88); border: 1px solid rgba(148, 198, 168, 0.14);
  }
  .sit-relay-row {
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    font-size: 11.5px; color: #dbece2; flex-wrap: wrap;
  }
  .sit-relay-left { display: inline-flex; align-items: center; gap: 7px; min-width: 0; }
  .sit-dot { width: 7px; height: 7px; border-radius: 50%; flex-shrink: 0; }
  .sit-dot.ok { background: #84cc16; box-shadow: 0 0 7px #84cc16; }
  .sit-dot.fail { background: #f59e0b; }
  .sit-scope {
    font-size: 9.5px; font-weight: 800; padding: 1px 6px; border-radius: 5px;
    background: rgba(56, 189, 248, 0.12); color: #7dd3fc; border: 1px solid rgba(56, 189, 248, 0.28);
  }
  .sit-relay-reason { font-size: 11px; color: #95b0a0; }
  .sit-actions { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; margin-top: 2px; }
  .sit-btn {
    display: inline-flex; align-items: center; gap: 6px;
    padding: 7px 13px; border-radius: 999px; font-size: 12px; font-weight: 700;
    cursor: pointer; border: 1px solid var(--border);
    background: rgba(14, 27, 20, 0.94); color: #e2f5ea;
    text-decoration: none; transition: all 0.15s ease;
  }
  .sit-btn:hover { background: var(--surface-hover); border-color: rgba(132, 204, 22, 0.55); color: #fff; }
  .sit-btn.primary {
    background: linear-gradient(135deg, #84cc16, #10b981);
    color: #031108; border-color: transparent; font-weight: 800;
  }
  .sit-btn.primary:hover { opacity: 0.94; color: #031108; }
  .sit-btn.holo { border-color: rgba(56, 189, 248, 0.42); color: #bae6fd; background: rgba(56, 189, 248, 0.10); }
  .sit-btn.amber { border-color: rgba(245, 158, 11, 0.42); color: #fde68a; background: rgba(245, 158, 11, 0.10); }
  .sit-min-btn {
    background: transparent; border: 1px solid rgba(148, 198, 168, 0.22);
    color: #8ea99a; border-radius: 999px; padding: 3px 9px; font-size: 11px;
    cursor: pointer; flex-shrink: 0;
  }
  .sit-min-btn:hover { color: #fff; border-color: rgba(148, 198, 168, 0.5); }

  /* Dock Online/Offline Indicators & Divider */
  .dock-sep {
    width: 1px; height: 36px; margin: 0 4px;
    background: rgba(148, 198, 168, 0.18); flex-shrink: 0;
  }
  .dock-item { position: relative; }
  .dock-item.mesh-offline { opacity: 0.52; }
  .dock-item.mesh-offline:hover { opacity: 0.92; }
  .dock-pip {
    position: absolute; top: 6px; right: 14px;
    width: 7px; height: 7px; border-radius: 50%;
    border: 1.5px solid #07100c;
  }
  .dock-pip.live { background: #84cc16; box-shadow: 0 0 7px #84cc16; }
  .dock-pip.local { background: #38bdf8; }

  /* Deep Inspector Tabs */
  .insp-tabs {
    display: flex; gap: 6px; flex-wrap: wrap;
    border-bottom: 1px solid var(--border); padding-bottom: 10px;
  }
  .insp-tab {
    background: rgba(10, 20, 15, 0.9);
    border: 1px solid var(--border);
    color: #9ab5a5;
    border-radius: 999px;
    padding: 6px 12px;
    font-size: 11.5px;
    font-weight: 700;
    cursor: pointer;
    transition: all 0.15s ease;
  }
  .insp-tab:hover { color: #fff; border-color: rgba(56, 189, 248, 0.45); }
  .insp-tab.active {
    background: rgba(56, 189, 248, 0.16);
    border-color: rgba(56, 189, 248, 0.65);
    color: #e0f2fe;
  }
  .insp-pane { display: none; flex-direction: column; gap: 12px; }
  .insp-pane.active { display: flex; }
  .guide-step {
    background: rgba(11, 22, 16, 0.92);
    border: 1px solid rgba(148, 198, 168, 0.18);
    border-radius: 12px;
    padding: 13px 15px;
    display: flex; flex-direction: column; gap: 5px;
  }
  .guide-step-num { font-size: 10px; font-weight: 800; letter-spacing: 0.08em; color: #7dd3fc; }
  .guide-step-title { font-size: 14px; font-weight: 800; color: #fff; }
  .guide-step-body { font-size: 12.5px; color: #c4dcd0; line-height: 1.5; }
  .kv-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; }
  .kv-box {
    background: rgba(3, 9, 6, 0.88);
    border: 1px solid rgba(148, 198, 168, 0.16);
    border-radius: 10px; padding: 9px 11px;
  }
  .kv-lbl { font-size: 10px; color: #7e9b8b; margin-bottom: 3px; }
  .kv-val { font-size: 13px; font-weight: 800; color: #eaf7f0; }

  /* Guidance Bubble inside Chat (replaces harsh CLI errors) */
  .msg.guide .bubble {
    background: linear-gradient(155deg, rgba(13, 25, 19, 0.96), rgba(8, 16, 13, 0.96));
    border: 1px solid rgba(245, 158, 11, 0.42);
    color: #e2f2e9;
    width: 100%;
  }
  .guide-tech-details {
    margin-top: 10px;
    background: rgba(2, 8, 5, 0.85);
    border: 1px solid rgba(148, 198, 168, 0.16);
    border-radius: 9px;
    padding: 8px 11px;
    font-size: 11px;
    color: #94a3b8;
  }
  .guide-tech-details summary { cursor: pointer; color: #7dd3fc; font-weight: 700; }

  /* Compact Bookmarks Strip (Always 1 click away — Microsite, Ghost Demo, Asgaard, DPP) */
  .quickbar {
    width: 100%;
    padding: 0 22px 10px;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    flex-wrap: wrap;
    z-index: 10;
  }
  .qlink {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 5px 11px;
    border-radius: 999px;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.03em;
    text-decoration: none;
    color: #d4e8dc;
    background: rgba(11, 22, 16, 0.88);
    border: 1px solid rgba(148, 198, 168, 0.22);
    cursor: pointer;
    transition: all 0.14s ease;
  }
  .qlink:hover {
    background: rgba(132, 204, 22, 0.16);
    border-color: rgba(132, 204, 22, 0.52);
    color: #ecfccb;
    transform: translateY(-1px);
  }
  .qlink.holo { border-color: rgba(56, 189, 248, 0.34); color: #bae6fd; }
  .qlink.holo:hover { background: rgba(56, 189, 248, 0.16); border-color: rgba(56, 189, 248, 0.62); color: #fff; }
  .qlink.amber { border-color: rgba(245, 158, 11, 0.34); color: #fde68a; }
  .qlink.amber:hover { background: rgba(245, 158, 11, 0.16); border-color: rgba(245, 158, 11, 0.62); color: #fff; }

  /* Center Chrome Stage (Pure Focus — Left App Dock + Right Bots & Nodes Rail) */
  body.chat-mode {
    height: 100vh;
    max-height: 100vh;
    overflow: hidden;
  }
  .stage {
    --agent-color: #84cc16;
    --agent-glow: rgba(132, 204, 22, 0.22);
    --agent-soft: rgba(132, 204, 22, 0.14);
    flex: 1;
    width: 100%;
    max-width: 920px;
    margin: 0 auto;
    padding: 0 88px 24px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    transition: all 0.22s ease;
  }
  .stage.chat-active {
    justify-content: flex-start;
    padding-top: 2px;
    padding-bottom: 14px;
    min-height: 0;
    overflow: hidden;
  }
  .composer-dock {
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    flex-shrink: 0;
  }
  .stage.chat-active .hero-brand { order: 1; flex-shrink: 0; margin-bottom: 6px; }
  .stage.chat-active .chat-thread {
    order: 2;
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    margin-top: 4px;
    margin-bottom: 10px;
    padding: 4px 6px 14px 2px;
  }
  .stage.chat-active .composer-dock {
    order: 3;
    align-items: stretch;
    gap: 8px;
    padding-top: 10px;
    border-top: 1px solid rgba(148, 198, 168, 0.12);
  }
  .stage.chat-active .composer-dock .prompts-row { order: 1; }
  .stage.chat-active .composer-dock .omnibox-wrap { order: 2; }
  .hero-actions {
    display: none;
    align-items: center;
    gap: 8px;
  }
  .stage.chat-active .hero-actions { display: inline-flex; }
  .active-agent-pill {
    display: inline-flex; align-items: center; gap: 6px;
    padding: 4px 10px 4px 5px; border-radius: 999px;
    background: rgba(11, 22, 16, 0.92);
    border: 1px solid var(--agent-glow, rgba(132, 204, 22, 0.42));
    color: #e2f5ea; font-size: 11px; font-weight: 700; cursor: pointer;
  }
  .active-agent-pill img { width: 18px; height: 18px; border-radius: 50%; object-fit: cover; }

  /* LEFT EDGE: Ubuntu / macOS Auto-Hide App Launcher Dock */
  .left-dock-zone {
    position: fixed;
    left: 0;
    top: 50%;
    transform: translateY(-50%);
    z-index: 45;
    padding: 20px 14px 20px 10px;
    display: flex;
    align-items: center;
  }
  .left-dock-handle {
    position: absolute;
    left: 3px;
    top: 50%;
    transform: translateY(-50%);
    width: 5px;
    height: 76px;
    border-radius: 999px;
    background: rgba(132, 204, 22, 0.48);
    box-shadow: 0 0 12px rgba(132, 204, 22, 0.35);
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.2s ease;
  }
  .left-dock {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 9px 7px;
    border-radius: 20px;
    background: rgba(7, 15, 11, 0.96);
    border: 1px solid rgba(148, 198, 168, 0.22);
    box-shadow: 0 14px 40px rgba(0, 0, 0, 0.62), inset 0 1px 0 rgba(255, 255, 255, 0.05);
    transition: transform 0.22s ease, opacity 0.22s ease;
  }
  /* Auto-hide in chat mode (or when explicitly unpinned) — slides cleanly out on left-edge hover! */
  body.chat-mode:not(.left-dock-pinned) .left-dock,
  body.left-dock-autohide:not(.left-dock-pinned) .left-dock {
    transform: translateX(-76px);
    opacity: 0.06;
  }
  body.chat-mode:not(.left-dock-pinned) .left-dock-handle,
  body.left-dock-autohide:not(.left-dock-pinned) .left-dock-handle {
    opacity: 0.85;
  }
  .left-dock-zone:hover .left-dock,
  .left-dock-zone:focus-within .left-dock {
    transform: translateX(0) !important;
    opacity: 1 !important;
  }
  .left-dock-zone:hover .left-dock-handle { opacity: 0 !important; }
  .ld-item {
    position: relative;
    width: 42px;
    height: 42px;
    border-radius: 13px;
    display: grid;
    place-items: center;
    font-size: 18px;
    background: rgba(13, 25, 19, 0.94);
    border: 1px solid rgba(148, 198, 168, 0.2);
    color: #d7ece0;
    text-decoration: none;
    cursor: pointer;
    transition: transform 0.15s ease, border-color 0.15s ease, background 0.15s ease, box-shadow 0.15s ease;
  }
  .ld-item img { width: 32px; height: 32px; border-radius: 9px; display: block; object-fit: cover; }
  .ld-item:hover {
    transform: translateX(3px) scale(1.06);
    background: rgba(132, 204, 22, 0.16);
    border-color: rgba(132, 204, 22, 0.62);
    box-shadow: 0 6px 18px rgba(0, 0, 0, 0.45), 0 0 14px rgba(132, 204, 22, 0.22);
    color: #fff;
  }
  .ld-item.mesh-offline { opacity: 0.48; }
  .ld-item.mesh-offline:hover { opacity: 0.96; }
  .ld-pip {
    position: absolute;
    top: 3px;
    right: 3px;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    border: 1.5px solid #070f0b;
  }
  .ld-pip.live { background: #84cc16; box-shadow: 0 0 7px #84cc16; }
  .ld-pip.local { background: #38bdf8; }
  .ld-tip {
    position: absolute;
    left: 52px;
    top: 50%;
    transform: translateY(-50%) translateX(-4px);
    padding: 5px 10px;
    border-radius: 8px;
    background: rgba(6, 14, 10, 0.98);
    border: 1px solid rgba(148, 198, 168, 0.28);
    color: #eefaf3;
    font-size: 11.5px;
    font-weight: 700;
    white-space: nowrap;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.6);
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.14s ease, transform 0.14s ease;
    z-index: 60;
  }
  .ld-item:hover .ld-tip { opacity: 1; transform: translateY(-50%) translateX(0); }
  .ld-sep {
    width: 26px;
    height: 1px;
    background: rgba(148, 198, 168, 0.2);
    margin: 2px 0;
  }
  .ld-pin {
    width: 34px;
    height: 22px;
    border-radius: 999px;
    border: 1px solid rgba(148, 198, 168, 0.2);
    background: rgba(10, 20, 15, 0.9);
    color: #7ea18d;
    font-size: 10px;
    cursor: pointer;
    display: grid;
    place-items: center;
    margin-top: 2px;
  }
  .ld-pin:hover, body.left-dock-pinned .ld-pin {
    color: #bef264;
    border-color: rgba(132, 204, 22, 0.5);
    background: rgba(132, 204, 22, 0.12);
  }

  /* RIGHT EDGE: Asgaard-Style Circular Bots + Live Mesh Nodes Rail & Flip-Out Card */
  .right-rail-wrap {
    position: fixed;
    right: 12px;
    top: 50%;
    transform: translateY(-50%);
    z-index: 45;
    display: flex;
    flex-direction: column;
    align-items: center;
  }
  .right-rail {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 7px;
    padding: 10px 7px;
    border-radius: 26px;
    background: rgba(7, 15, 11, 0.96);
    border: 1px solid rgba(148, 198, 168, 0.22);
    box-shadow: 0 14px 42px rgba(0, 0, 0, 0.65), inset 0 1px 0 rgba(255, 255, 255, 0.05);
    max-height: calc(100vh - 130px);
  }
  .rail-sec-lbl {
    font-size: 8.5px;
    font-weight: 800;
    letter-spacing: 0.1em;
    color: #739382;
    text-transform: uppercase;
    user-select: none;
  }
  .rail-group {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 7px;
  }
  .rail-nodes-scroll {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 7px;
    max-height: 40vh;
    overflow-y: auto;
    padding: 2px;
    scrollbar-width: none;
  }
  .rail-nodes-scroll::-webkit-scrollbar { display: none; }
  .rail-div {
    width: 28px;
    height: 1px;
    background: rgba(148, 198, 168, 0.22);
    margin: 2px 0;
  }
  .rail-orb {
    position: relative;
    width: 38px;
    height: 38px;
    border-radius: 50%;
    padding: 2px;
    background: rgba(6, 13, 10, 0.96);
    border: 1.5px solid rgba(148, 198, 168, 0.26);
    display: grid;
    place-items: center;
    cursor: pointer;
    color: #e2f5ea;
    transition: transform 0.16s ease, border-color 0.16s ease, box-shadow 0.16s ease;
    flex-shrink: 0;
  }
  .rail-orb img {
    width: 100%;
    height: 100%;
    border-radius: 50%;
    object-fit: cover;
    display: block;
    filter: saturate(0.85) brightness(0.9);
    transition: filter 0.16s ease;
  }
  .rail-orb:hover,
  .rail-orb.focused {
    transform: scale(1.1);
    border-color: var(--orb-col, #38bdf8);
    box-shadow: 0 0 18px var(--orb-glow, rgba(56, 189, 248, 0.42));
  }
  .rail-orb:hover img,
  .rail-orb.active img,
  .rail-orb.focused img {
    filter: saturate(1.12) brightness(1.06);
  }
  .rail-orb.active {
    border-color: var(--orb-col, #84cc16);
    border-width: 2px;
    box-shadow: 0 0 18px var(--orb-glow, rgba(132, 204, 22, 0.45));
  }
  .rail-orb-pip {
    position: absolute;
    bottom: 0;
    right: 0;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    border: 1.5px solid #060d0a;
    background: #84cc16;
    box-shadow: 0 0 6px #84cc16;
  }
  .rail-orb-pip.waiting { background: #f59e0b; box-shadow: none; }

  /* Asgaard-Style Flip-Out Card (opens smoothly to the left of the Right Rail) */
  .rail-flyout {
    position: fixed;
    right: 74px;
    top: 50%;
    width: 312px;
    background: rgba(7, 15, 12, 0.98);
    border: 1.5px solid rgba(56, 189, 248, 0.55);
    border-radius: 16px;
    padding: 15px 16px;
    box-shadow: 0 22px 58px rgba(0, 0, 0, 0.78), 0 0 28px rgba(56, 189, 248, 0.18);
    z-index: 55;
    display: none;
    flex-direction: column;
    gap: 10px;
    animation: flyInRight 0.16s ease-out;
  }
  .rail-flyout.open { display: flex; }
  @keyframes flyInRight {
    from { opacity: 0; transform: translateX(8px); }
    to { opacity: 1; transform: translateX(0); }
  }
  .fly-head { display: flex; align-items: center; gap: 11px; }
  .fly-avatar {
    width: 42px; height: 42px; border-radius: 50%; flex-shrink: 0;
    background: rgba(4, 11, 8, 0.96);
    border: 1.5px solid var(--fly-col, #38bdf8);
    display: grid; place-items: center; overflow: hidden;
    box-shadow: 0 0 16px var(--fly-glow, rgba(56, 189, 248, 0.28));
  }
  .fly-avatar img { width: 100%; height: 100%; object-fit: cover; border-radius: 50%; }
  .fly-title { font-size: 14.5px; font-weight: 800; color: #ffffff; line-height: 1.2; }
  .fly-sub { font-size: 11.5px; font-weight: 700; color: var(--fly-col, #7dd3fc); margin-top: 2px; }
  .fly-desc { font-size: 12.5px; color: #c7ddd0; line-height: 1.48; }
  .fly-stats {
    display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 6px;
  }
  .fly-stat {
    background: rgba(2, 8, 5, 0.9);
    border: 1px solid rgba(148, 198, 168, 0.14);
    border-radius: 8px; padding: 6px 7px; text-align: center;
  }
  .fly-stat-lbl { font-size: 9px; color: #759685; letter-spacing: 0.05em; }
  .fly-stat-val { font-size: 11.5px; font-weight: 800; color: #e2f5ea; margin-top: 2px; }
  .fly-addr-row {
    display: flex; align-items: center; justify-content: space-between; gap: 6px;
    font-size: 10.5px; color: #bae6fd;
    background: rgba(2, 8, 5, 0.92);
    border: 1px solid rgba(56, 189, 248, 0.24);
    border-radius: 8px; padding: 6px 8px;
  }
  .fly-copy-btn {
    background: rgba(56, 189, 248, 0.14); border: 1px solid rgba(56, 189, 248, 0.35);
    color: #bae6fd; border-radius: 6px; padding: 2px 7px; font-size: 10px; font-weight: 700;
    cursor: pointer; flex-shrink: 0;
  }
  .fly-copy-btn:hover { background: rgba(56, 189, 248, 0.28); color: #fff; }
  .fly-foot-link {
    display: flex; align-items: center; justify-content: space-between;
    font-size: 11px; color: #8ea99a; padding-top: 4px;
    border-top: 1px solid rgba(148, 198, 168, 0.14);
  }
  .fly-foot-link a, .fly-foot-link button {
    color: #7dd3fc; text-decoration: none; background: none; border: none;
    font-size: 11px; font-weight: 700; cursor: pointer; padding: 0;
  }
  .fly-foot-link a:hover, .fly-foot-link button:hover { color: #fff; text-decoration: underline; }
  .fly-meta {
    font-size: 10.5px; color: #8ea99a;
    background: rgba(2, 8, 5, 0.9);
    border: 1px solid rgba(148, 198, 168, 0.16);
    border-radius: 8px; padding: 6px 9px;
    word-break: break-all;
  }
  .fly-actions { display: flex; flex-direction: column; gap: 6px; }
  .fly-cta {
    width: 100%;
    display: inline-flex; align-items: center; justify-content: center; gap: 7px;
    padding: 9px 13px; border-radius: 10px;
    font-size: 12px; font-weight: 800; cursor: pointer;
    background: rgba(56, 189, 248, 0.14);
    border: 1px solid var(--fly-col, rgba(56, 189, 248, 0.55));
    color: #f0f9ff; text-decoration: none;
    transition: all 0.15s ease;
  }
  .fly-cta:hover { background: rgba(56, 189, 248, 0.26); color: #fff; }
  .fly-cta.primary {
    background: linear-gradient(135deg, #84cc16, #10b981);
    border-color: transparent; color: #031108;
  }
  .fly-cta.primary:hover { opacity: 0.94; color: #031108; }
  .fly-row-btns { display: flex; gap: 6px; flex-wrap: wrap; }
  .fly-row-btns .btn-sm { flex: 1; text-align: center; }

  .minimal-footer-wrap {
    width: 100%;
    padding: 4px 20px 14px;
    display: flex;
    justify-content: center;
    z-index: 10;
    margin-top: auto;
  }
  body.chat-mode .minimal-footer-wrap { display: none; }

  /* Ghost Special Force Council Strip */
  @keyframes orbitSpin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }
  .council-strip {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 14px;
    margin-bottom: 18px;
    flex-wrap: wrap;
    transition: all 0.22s ease;
  }
  .stage.chat-active .council-strip {
    gap: 6px;
    margin-bottom: 0;
    width: 100%;
    justify-content: flex-start;
  }
  .bot-medallion {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 8px 12px 7px;
    border-radius: 15px;
    background: rgba(8, 17, 13, 0.56);
    border: 1px solid rgba(148, 198, 168, 0.12);
    color: #93b0a0;
    cursor: pointer;
    opacity: 0.68;
    transition: transform 0.2s ease, opacity 0.2s ease, border-color 0.22s ease, background 0.22s ease, box-shadow 0.22s ease;
  }
  .stage.chat-active .bot-medallion {
    flex-direction: row;
    padding: 4px 10px 4px 5px;
    border-radius: 999px;
    gap: 7px;
  }
  .bot-medallion:hover {
    opacity: 0.96;
    transform: translateY(-2px);
    border-color: var(--m-color, rgba(132, 204, 22, 0.48));
    color: #fff;
  }
  .bot-medallion.active {
    opacity: 1;
    transform: translateY(-2px);
    background: radial-gradient(circle at 50% 30%, var(--m-soft, rgba(132, 204, 22, 0.16)), rgba(6, 15, 11, 0.92));
    border-color: var(--m-color, #84cc16);
    box-shadow: 0 10px 28px rgba(0, 0, 0, 0.52), 0 0 22px var(--m-glow, rgba(132, 204, 22, 0.24));
    color: #fff;
  }
  .bot-orb {
    position: relative;
    width: 50px;
    height: 50px;
    border-radius: 50%;
    padding: 2px;
    background: rgba(4, 11, 8, 0.96);
    border: 1.5px solid rgba(148, 198, 168, 0.24);
    transition: all 0.2s ease;
  }
  .stage.chat-active .bot-orb { width: 24px; height: 24px; padding: 1px; }
  .bot-medallion.active .bot-orb {
    border-color: var(--m-color, #84cc16);
    box-shadow: 0 0 16px var(--m-glow, rgba(132, 204, 22, 0.35));
  }
  .bot-medallion.active .bot-orb::after {
    content: '';
    position: absolute;
    inset: -5px;
    border-radius: 50%;
    border: 1px dashed var(--m-color, #84cc16);
    opacity: 0.58;
    animation: orbitSpin 12s linear infinite;
    pointer-events: none;
  }
  .stage.chat-active .bot-medallion.active .bot-orb::after { display: none; }
  .bot-orb img {
    width: 100%;
    height: 100%;
    border-radius: 50%;
    object-fit: cover;
    display: block;
    filter: saturate(0.8) brightness(0.88);
    transition: filter 0.2s ease;
  }
  .bot-medallion:hover .bot-orb img,
  .bot-medallion.active .bot-orb img { filter: saturate(1.1) brightness(1.04); }
  .bot-name { font-size: 11px; font-weight: 800; letter-spacing: 0.08em; line-height: 1; }
  .bot-role { font-size: 9.5px; color: #759685; letter-spacing: 0.03em; line-height: 1; }
  .bot-medallion.active .bot-role { color: #d1fae5; }
  .stage.chat-active .bot-role { display: none; }

  .msg-agent-head {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 8px;
    padding-bottom: 7px;
    border-bottom: 1px solid rgba(148, 198, 168, 0.14);
  }
  .msg-agent-head img {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    object-fit: cover;
    border: 1px solid rgba(132, 204, 22, 0.55);
  }
  .msg-agent-callsign { font-size: 11.5px; font-weight: 800; letter-spacing: 0.08em; }
  .msg-agent-tag {
    margin-left: auto;
    font-size: 9.5px;
    padding: 2px 7px;
    border-radius: 999px;
    background: rgba(16, 185, 129, 0.12);
    border: 1px solid rgba(16, 185, 129, 0.3);
    color: #6ee7b7;
  }

  /* Wordmark */
  .hero-brand {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    margin-bottom: 28px;
    text-align: center;
    transition: all 0.22s ease;
  }
  .stage.chat-active .hero-brand {
    flex-direction: row;
    margin-bottom: 14px;
    width: 100%;
    justify-content: space-between;
  }
  .brand-lockup { display: flex; align-items: center; gap: 14px; }
  .sigil {
    width: 54px; height: 54px; border-radius: 16px;
    display: grid; place-items: center;
    font-size: 30px; font-weight: 900; color: var(--lime);
    background: linear-gradient(145deg, rgba(132,204,22,0.20), rgba(16,185,129,0.08));
    border: 1.5px solid rgba(132,204,22,0.52);
    box-shadow: 0 0 36px rgba(132,204,22,0.22);
    transition: all 0.2s ease;
  }
  .stage.chat-active .sigil { width: 32px; height: 32px; border-radius: 9px; font-size: 18px; }
  .wordmark {
    font-size: 46px;
    font-weight: 800;
    letter-spacing: 0.16em;
    color: #f4fbf7;
    line-height: 1;
    transition: all 0.2s ease;
  }
  .stage.chat-active .wordmark { font-size: 19px; letter-spacing: 0.14em; }
  .tagline {
    font-size: 12px;
    letter-spacing: 0.16em;
    color: var(--muted);
    font-weight: 600;
  }
  .stage.chat-active .tagline { display: none; }
  .new-chat-btn {
    display: none;
    background: rgba(132,204,22,0.14);
    color: var(--lime);
    border: 1px solid rgba(132,204,22,0.45);
    border-radius: 999px;
    padding: 6px 13px;
    font-size: 11.5px;
    font-weight: 800;
    cursor: pointer;
  }
  .new-chat-btn:hover { background: rgba(132,204,22,0.26); color: #fff; }
  .stage.chat-active .new-chat-btn { display: inline-flex; align-items: center; gap: 6px; }

  /* Google-Style Rounded Omnibox */
  .omnibox-wrap { width: 100%; max-width: 740px; }
  .stage.chat-active .omnibox-wrap { max-width: 100%; }
  .omnibox {
    display: flex;
    align-items: center;
    gap: 10px;
    background: rgba(11, 20, 15, 0.94);
    border: 1.5px solid rgba(148, 198, 168, 0.28);
    border-radius: 999px;
    padding: 7px 9px 7px 18px;
    box-shadow: 0 12px 38px rgba(0, 0, 0, 0.45), 0 0 0 1px rgba(132,204,22,0.05);
    transition: border-color 0.18s ease, box-shadow 0.18s ease, background 0.18s ease;
  }
  .omnibox:focus-within {
    background: rgba(13, 25, 18, 0.98);
    border-color: var(--agent-color, #84cc16);
    box-shadow: 0 14px 44px rgba(0, 0, 0, 0.55), 0 0 28px var(--agent-glow, rgba(132, 204, 22, 0.22));
  }
  .omnibox.mode-uri:focus-within {
    border-color: rgba(56, 189, 248, 0.72);
    box-shadow: 0 14px 44px rgba(0, 0, 0, 0.55), 0 0 28px rgba(56, 189, 248, 0.18);
  }
  .omni-icon {
    font-size: 18px;
    color: var(--agent-color, #84cc16);
    user-select: none;
    flex-shrink: 0;
    width: 22px;
    text-align: center;
  }
  .omnibox.mode-uri .omni-icon { color: var(--holo); }
  .omnibox input {
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    color: #fff;
    font-size: 15.5px;
    padding: 9px 4px;
    min-width: 0;
  }
  .omnibox input::placeholder { color: #6f8b7b; }
  .omni-submit {
    border: none;
    border-radius: 999px;
    padding: 10px 18px;
    font-size: 12.5px;
    font-weight: 800;
    letter-spacing: 0.04em;
    cursor: pointer;
    background: linear-gradient(135deg, var(--agent-color, #84cc16), #10b981);
    color: #031108;
    flex-shrink: 0;
    transition: transform 0.12s ease, opacity 0.15s ease, background 0.2s ease;
  }
  .omni-submit:hover { transform: translateY(-1px); opacity: 0.95; }
  .omni-submit:disabled { opacity: 0.45; cursor: not-allowed; transform: none; }
  .omnibox.mode-uri .omni-submit {
    background: linear-gradient(135deg, #38bdf8, #0ea5e9);
    color: #02121c;
  }

  .omni-hint {
    margin-top: 10px;
    text-align: center;
    font-size: 11.5px;
    color: #6b8777;
  }
  .stage.chat-active .omni-hint { display: none; }

  /* Suggested starter prompt pills & live Zero-IP Ghost Tool pills */
  .prompts-row {
    margin-top: 16px;
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 8px;
    max-width: 740px;
  }
  .stage.chat-active .prompts-row {
    margin-top: 0;
    max-width: 100%;
    justify-content: flex-start;
    gap: 6px;
  }
  .stage.chat-active .prompts-row .prompt-chip {
    padding: 4px 10px;
    font-size: 11px;
  }
  .stage.chat-active .prompt-chip:not(.tool-chip) { display: none; }
  .prompt-chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    background: rgba(12, 23, 17, 0.78);
    border: 1px solid var(--border);
    color: #b7d2c2;
    border-radius: 999px;
    padding: 7px 14px;
    font-size: 12px;
    cursor: pointer;
    transition: all 0.15s ease;
  }
  .prompt-chip:hover {
    background: rgba(132, 204, 22, 0.13);
    border-color: var(--agent-color, #84cc16);
    color: #fff;
  }
  .prompt-chip.tool-chip {
    border-color: var(--agent-glow, rgba(132, 204, 22, 0.38));
    background: linear-gradient(135deg, var(--agent-soft, rgba(132, 204, 22, 0.14)), rgba(8, 17, 13, 0.88));
    color: #ecfdf5;
    font-weight: 700;
  }
  .prompt-chip.tool-chip .t-dot {
    width: 6px; height: 6px; border-radius: 50%;
    background: var(--agent-color, #84cc16);
    box-shadow: 0 0 8px var(--agent-color, #84cc16);
  }
  .tool-card-title { font-size: 10.5px; font-weight: 800; letter-spacing: 0.1em; color: var(--agent-color, #84cc16); margin-bottom: 6px; }
  .tool-metrics { display: grid; grid-template-columns: repeat(auto-fit, minmax(120px, 1fr)); gap: 7px; margin: 10px 0; }
  .tool-metric {
    background: rgba(3, 9, 6, 0.88);
    border: 1px solid rgba(148, 198, 168, 0.16);
    border-radius: 10px;
    padding: 7px 10px;
  }
  .tool-metric-lbl { font-size: 9px; letter-spacing: 0.08em; color: #759685; margin-bottom: 2px; }
  .tool-metric-val { font-size: 12.5px; font-weight: 800; color: #e2f5ea; word-break: break-word; }
  .tool-metric-val.lime { color: #bef264; }
  .tool-metric-val.cyan { color: #7dd3fc; }
  .tool-metric-val.amber { color: #fcd34d; }
  .tool-snap-wrap {
    margin: 10px 0;
    border-radius: 12px;
    overflow: hidden;
    border: 1px solid var(--agent-glow, rgba(132, 204, 22, 0.42));
    background: #020604;
    position: relative;
  }
  .tool-snap-wrap img { display: block; width: 100%; max-height: 360px; object-fit: contain; }
  .tool-list { display: flex; flex-direction: column; gap: 6px; margin: 8px 0; }
  .tool-row {
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
    padding: 7px 10px; border-radius: 9px;
    background: rgba(4, 11, 8, 0.88); border: 1px solid rgba(148, 198, 168, 0.16);
    font-size: 11.5px; color: #d1fae5; text-decoration: none;
  }
  .tool-row:hover { border-color: var(--agent-color, #84cc16); color: #fff; }
  .tool-actions { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 10px; }

  /* Bottom Glass Ghost Dock & Cryptographic Footer */
  .bottom-dock-wrap {
    width: 100%;
    padding: 8px 20px 14px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    z-index: 10;
    margin-top: auto;
  }
  body.chat-mode .bottom-dock-wrap { padding-top: 4px; padding-bottom: 10px; }
  .ghost-dock {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-wrap: wrap;
    gap: 6px;
    padding: 8px 12px;
    border-radius: 20px;
    background: rgba(7, 16, 12, 0.94);
    border: 1px solid rgba(148, 198, 168, 0.22);
    box-shadow: 0 14px 36px rgba(0, 0, 0, 0.52), inset 0 1px 0 rgba(255, 255, 255, 0.05);
  }
  .dock-item {
    min-width: 78px;
    padding: 7px 10px 6px;
    border-radius: 13px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 5px;
    cursor: pointer;
    background: transparent;
    border: 1px solid transparent;
    color: #cfe4d7;
    text-decoration: none;
    transition: transform 0.16s ease, background 0.16s ease, border-color 0.16s ease, color 0.16s ease;
  }
  .dock-item:hover {
    transform: translateY(-4px);
    background: rgba(132, 204, 22, 0.13);
    border-color: rgba(132, 204, 22, 0.42);
    color: #fff;
  }
  .dock-icon {
    width: 40px; height: 40px; border-radius: 12px;
    display: grid; place-items: center;
    font-size: 18px;
    background: rgba(14, 27, 20, 0.96);
    border: 1px solid rgba(148, 198, 168, 0.22);
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.35);
    overflow: hidden;
  }
  .dock-item:hover .dock-icon { border-color: rgba(132, 204, 22, 0.58); box-shadow: 0 6px 18px rgba(132, 204, 22, 0.18); }
  .dock-label { font-size: 10.5px; font-weight: 700; text-align: center; line-height: 1.15; letter-spacing: 0.02em; }
  .crypto-footer {
    max-width: 820px;
    text-align: center;
    font-size: 10.5px;
    line-height: 1.45;
    color: #7ca390;
    letter-spacing: 0.02em;
    padding: 4px 14px;
    border-radius: 999px;
    background: rgba(10, 22, 16, 0.62);
    border: 1px solid rgba(16, 185, 129, 0.22);
  }
  .crypto-footer strong { color: #a7f3d0; font-weight: 700; }

  /* Sovereign AI Conversation Thread */
  .chat-thread {
    display: none;
    width: 100%;
    margin-top: 18px;
    flex-direction: column;
    gap: 14px;
    padding-bottom: 24px;
  }
  .stage.chat-active .chat-thread { display: flex; }

  .msg {
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-width: 100%;
  }
  .msg.user { align-items: flex-end; }
  .msg.assistant { align-items: flex-start; }

  .bubble {
    padding: 13px 17px;
    border-radius: 16px;
    font-size: 14.5px;
    line-height: 1.6;
    max-width: 92%;
    word-break: break-word;
  }
  .msg.user .bubble {
    background: rgba(132, 204, 22, 0.16);
    border: 1px solid rgba(132, 204, 22, 0.42);
    color: #f4fee8;
    border-bottom-right-radius: 5px;
  }
  .msg.assistant .bubble {
    background: var(--surface);
    border: 1px solid var(--border);
    color: #ecf7f0;
    border-bottom-left-radius: 5px;
    width: 100%;
  }
  .msg.error .bubble {
    background: rgba(127, 29, 29, 0.25);
    border: 1px solid rgba(248, 113, 113, 0.45);
    color: #fecaca;
  }
  .bubble p { margin-bottom: 8px; }
  .bubble p:last-child { margin-bottom: 0; }
  .bubble ul { margin: 6px 0 8px 20px; }
  .bubble li { margin-bottom: 4px; }
  .bubble code {
    font-family: ui-monospace, 'JetBrains Mono', SFMono-Regular, Menlo, monospace;
    font-size: 12.5px;
    background: rgba(2, 8, 5, 0.85);
    border: 1px solid rgba(148, 198, 168, 0.2);
    border-radius: 5px;
    padding: 1px 5px;
    color: #bae6fd;
  }
  .bubble pre {
    background: rgba(2, 7, 4, 0.94);
    border: 1px solid rgba(56, 189, 248, 0.28);
    border-radius: 10px;
    padding: 12px;
    margin: 8px 0;
    overflow-x: auto;
  }
  .bubble pre code { background: none; border: none; padding: 0; color: #d1fae5; }

  .think-box {
    margin-bottom: 10px;
    background: rgba(2, 8, 5, 0.72);
    border: 1px solid rgba(167, 139, 250, 0.30);
    border-radius: 10px;
    padding: 8px 12px;
    font-size: 12px;
    color: #c4b5fd;
  }
  .think-box summary { cursor: pointer; font-weight: 700; user-select: none; }
  .think-box pre {
    margin-top: 8px;
    white-space: pre-wrap;
    background: transparent;
    border: none;
    padding: 0;
    color: #ddd6fe;
    font-size: 11.5px;
  }

  .provenance {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    font-size: 10.5px;
    color: #7ea18d;
    padding-left: 4px;
  }
  .provenance span {
    background: rgba(10, 20, 14, 0.85);
    border: 1px solid rgba(148, 198, 168, 0.16);
    border-radius: 999px;
    padding: 2px 8px;
  }
  .provenance span.hi { color: #bef264; border-color: rgba(132, 204, 22, 0.32); }

  .typing {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    color: #a7f3d0;
    font-size: 12.5px;
  }
  .pulse {
    width: 8px; height: 8px; border-radius: 50%;
    background: var(--lime);
    animation: pulseAnim 1.1s infinite ease-in-out;
  }
  @keyframes pulseAnim {
    0%, 100% { opacity: 0.3; transform: scale(0.85); }
    50% { opacity: 1; transform: scale(1.2); }
  }

  /* Collapsible Nodes & Wire Drawer */
  .drawer-backdrop {
    position: fixed; inset: 0;
    background: rgba(2, 6, 4, 0.78);
    display: none;
    justify-content: flex-end;
    z-index: 100;
  }
  .drawer-backdrop.open { display: flex; }
  .drawer {
    width: min(560px, 94vw);
    height: 100%;
    background: #060d09;
    border-left: 1px solid rgba(132, 204, 22, 0.35);
    padding: 20px 22px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 16px;
    box-shadow: -12px 0 42px rgba(0, 0, 0, 0.65);
  }
  .drawer-head {
    display: flex; justify-content: space-between; align-items: center;
    border-bottom: 1px solid var(--border); padding-bottom: 12px;
  }
  .drawer h2 { font-size: 16px; font-weight: 800; letter-spacing: 0.08em; }
  .peer-card {
    background: var(--surface2);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 13px 14px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .peer-card h3 { font-size: 14px; font-weight: 800; color: #fff; }
  .ironman-hud {
    position: relative;
    background: radial-gradient(circle at 50% 0%, rgba(56, 189, 248, 0.12), rgba(3, 10, 7, 0.96) 72%);
    border: 1px solid rgba(56, 189, 248, 0.42);
    border-radius: 12px;
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .ironman-hud-head {
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
    border-bottom: 1px solid rgba(56, 189, 248, 0.22); padding-bottom: 8px;
  }
  .hud-grid {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 7px;
  }
  .hud-tile {
    background: rgba(2, 8, 5, 0.92);
    border: 1px solid rgba(148, 198, 168, 0.22);
    border-radius: 10px;
    padding: 8px 4px 7px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    text-align: center;
    cursor: pointer;
    transition: border-color .15s ease, transform .15s ease, background .15s ease;
  }
  .hud-tile:hover { border-color: rgba(56, 189, 248, 0.72); transform: translateY(-1px); }
  .hud-tile.active { background: rgba(56, 189, 248, 0.14); border-color: #38bdf8; }
  .hud-tile svg { width: 28px; height: 28px; display: block; }
  .hud-lbl { font-size: 8.5px; font-weight: 800; letter-spacing: 0.06em; color: #cbd5e1; }
  .hud-cnt { font-size: 11px; font-weight: 800; color: #7dd3fc; }
  .tron-svg-wrap {
    background: #020705;
    border: 1px solid rgba(56, 189, 248, 0.28);
    border-radius: 10px;
    overflow: hidden;
  }
  .tron-node { cursor: pointer; }
  .tron-node:hover rect, .tron-node:hover circle, .tron-node:hover polygon { stroke-width: 2.2; }
  .cat-pill {
    display: inline-flex; align-items: center; gap: 4px;
    font-size: 9.5px; font-weight: 800; letter-spacing: 0.06em;
    padding: 2px 7px; border-radius: 6px; border: 1px solid;
  }
  .hash-box {
    background: rgba(2, 7, 4, 0.92);
    border: 1px solid rgba(56, 189, 248, 0.25);
    border-radius: 7px;
    padding: 5px 8px;
    font-size: 11px;
    color: #bae6fd;
    word-break: break-all;
  }
  .stats-row { display: flex; justify-content: space-between; font-size: 11px; color: var(--muted); }
  .card-actions { display: flex; flex-wrap: wrap; gap: 7px; }
  .btn-sm {
    background: rgba(132, 204, 22, 0.15);
    color: var(--lime);
    border: 1px solid rgba(132, 204, 22, 0.45);
    border-radius: 7px;
    padding: 6px 11px;
    font-size: 11px;
    font-weight: 800;
    cursor: pointer;
  }
  .btn-sm:hover { background: rgba(132, 204, 22, 0.28); color: #fff; }
  .btn-sm.holo { background: rgba(56,189,248,0.13); color: #bae6fd; border-color: rgba(56,189,248,0.42); }
  .btn-sm.amber { background: rgba(245,158,11,0.13); color: #fcd34d; border-color: rgba(245,158,11,0.42); }
  .probe-box {
    display: flex; flex-direction: column; gap: 8px;
    border-top: 1px solid var(--border); padding-top: 14px;
  }
  .probe-box input {
    background: rgba(2, 8, 5, 0.92);
    border: 1px solid var(--border);
    color: #fff;
    border-radius: 8px;
    padding: 8px 10px;
    font-size: 11.5px;
    outline: none;
  }
  .probe-out {
    background: rgba(1, 6, 3, 0.96);
    border: 1px solid rgba(167, 139, 250, 0.30);
    border-radius: 9px;
    padding: 10px;
    font-size: 11px;
    color: #e0f2fe;
    max-height: 200px;
    overflow: auto;
    white-space: pre-wrap;
    word-break: break-word;
  }
</style>
</head>
<body>
  <header class="topbar">
    <div class="top-left">
      <button type="button" class="status-chip waiting" id="npu-chip" onclick="openInspector('overview')" title="Click to inspect your Reticulum relays, nodes, and security details">
        <span class="dot"></span>
        <span id="npu-status-text">Checking your mesh...</span>
        <span class="chev">▾</span>
      </button>
      <button type="button" class="top-btn" id="usb-key-btn" onclick="openUsbVault()" style="display:none;border-color:rgba(245,158,11,0.5);color:#fcd34d;" title="IronPass USB Key &amp; Encrypted Drive">
        🔑 USB Key
      </button>
    </div>
    <div class="top-right">
      <button type="button" class="top-btn" onclick="openQrScanner()" title="Scan a QR code (Pair Device, Hybrid #ip= tag, or Ghost URI)">
        📷 Scan QR
      </button>
      <button type="button" class="top-btn" id="contacts-btn" onclick="openContacts()" title="Pair another BIFROST device or manage saved Ghost servers">
        ⚡ Pair
      </button>
      <button type="button" class="top-btn" id="nodes-btn" onclick="openInspector('overview')" title="Open Deep Technical Inspector (Relays, Nodes, Security, Guide)">
        🧭 Deep View <span class="top-badge mono" id="nodes-count-badge">0</span>
      </button>
    </div>
  </header>

  <!-- LEFT EDGE: Ubuntu / macOS Auto-Hide App Launcher Dock -->
  <div class="left-dock-zone" id="left-dock-zone" aria-label="BIFROST App Launcher">
    <div class="left-dock-handle" aria-hidden="true"></div>
    <nav class="left-dock" id="shortcuts">
      <!-- Dynamically hydrated from bookmarks.json + local offline tools -->
    </nav>
  </div>

  <!-- RIGHT EDGE: Asgaard-Style Circular Bots & Live Mesh Nodes Rail -->
  <aside class="right-rail-wrap" id="right-rail-wrap" aria-label="BIFROST Bots and Live Nodes">
    <div class="right-rail">
      <div class="rail-sec-lbl mono">BOTS</div>
      <div class="rail-group" id="rail-bots">
        <button type="button" class="rail-orb active" data-agent="bifrost" style="--orb-col:#84cc16;--orb-glow:rgba(132,204,22,0.45);" onmouseenter="openBotFlyout('bifrost', this)" onmouseleave="scheduleCloseFlyout()" onclick="selectAgent('bifrost', true); closeFlyout();">
          <img src="bifrost://home/icons/bifrost.png" alt="BIFROST" />
        </button>
        <button type="button" class="rail-orb" data-agent="s3c" style="--orb-col:#22c55e;--orb-glow:rgba(34,197,94,0.45);" onmouseenter="openBotFlyout('s3c', this)" onmouseleave="scheduleCloseFlyout()" onclick="tagBotInOmnibox('s3c')">
          <img src="bifrost://home/icons/bot-s3c.png" alt="@S3-C" />
        </button>
        <button type="button" class="rail-orb" data-agent="andvari" style="--orb-col:#f59e0b;--orb-glow:rgba(245,158,11,0.45);" onmouseenter="openBotFlyout('andvari', this)" onmouseleave="scheduleCloseFlyout()" onclick="tagBotInOmnibox('andvari')">
          <img src="bifrost://home/icons/bot-andvari.png" alt="Andvari" />
        </button>
        <button type="button" class="rail-orb" data-agent="brokk" style="--orb-col:#38bdf8;--orb-glow:rgba(56,189,248,0.45);" onmouseenter="openBotFlyout('brokk', this)" onmouseleave="scheduleCloseFlyout()" onclick="tagBotInOmnibox('brokk')">
          <img src="bifrost://home/icons/bot-brokk.png" alt="Brokk" />
        </button>
      </div>
      <div class="rail-div" aria-hidden="true"></div>
      <div class="rail-sec-lbl mono" id="rail-nodes-lbl">NODES</div>
      <div class="rail-nodes-scroll" id="rail-nodes"></div>
    </div>
  </aside>

  <!-- Asgaard-Style Flip-Out Detail Card for Right Rail Bots & Nodes -->
  <div class="rail-flyout" id="rail-flyout" onmouseenter="cancelCloseFlyout()" onmouseleave="scheduleCloseFlyout()"></div>

  <main class="stage" id="stage">
    <div class="hero-brand">
      <div class="brand-lockup">
        <img src="bifrost://home/icons/bifrost.png" alt="BIFROST" style="width:58px;height:58px;border-radius:15px;box-shadow:0 0 28px rgba(56,189,248,0.26);border:1px solid rgba(132,204,22,0.42);" />
        <div class="wordmark mono">BIFROST</div>
      </div>
      <div class="tagline">Private Zero-IP Workspace · Powered by Reticulum</div>
      <div class="hero-actions">
        <button type="button" class="active-agent-pill mono" id="active-agent-pill" onclick="openBotFlyout(activeAgent, document.querySelector('#rail-bots .rail-orb.active'), true)" title="Active local AI agent (switch on the right rail)">
          <img id="active-agent-img" src="bifrost://home/icons/bifrost.png" alt="BIFROST" />
          <span id="active-agent-lbl">BIFROST</span>
        </button>
        <button type="button" class="new-chat-btn mono" onclick="resetChat()">✦ NEW CHAT</button>
      </div>
    </div>

    <!-- Situation-Aware Contextual Guide Card (auto-adapts to real relay/mesh/AI state; hides when fully ready) -->
    <section class="situation-card tone-info" id="situation-card" aria-live="polite">
      <div class="sit-head">
        <div>
          <div class="sit-eyebrow mono" id="sit-eyebrow">CHECKING CONNECTION</div>
          <div class="sit-title" id="sit-title">Looking for your Ghost Mesh...</div>
        </div>
        <button type="button" class="sit-min-btn" id="sit-min-btn" onclick="toggleSituationCompact()" title="Collapse or expand guidance">Minimize</button>
      </div>
      <div id="sit-expandable" style="display:flex;flex-direction:column;gap:10px;">
        <div class="sit-body" id="sit-body">Testing your saved Reticulum relays to see what's reachable from this network.</div>
        <div class="sit-relays" id="sit-relays" style="display:none;"></div>
        <div class="sit-actions" id="sit-actions"></div>
      </div>
    </section>

    <section class="chat-thread" id="chat-thread" aria-live="polite"></section>

    <div class="composer-dock" id="composer-dock">
      <div class="omnibox-wrap">
        <form class="omnibox" id="omnibox-form" onsubmit="handleOmnibox(event)">
          <span class="omni-icon" id="omni-icon">✦</span>
          <input
            id="omni-input"
            autocomplete="off"
            autofocus
            placeholder="Ask BIFROST — or paste a bifrost://, ironpass://, or pair link..."
            oninput="updateOmniboxMode()"
          />
          <button type="submit" class="omni-submit mono" id="omni-submit">BIFROST ↵</button>
        </form>
        <div class="omni-hint" id="omni-hint">
          Ask BIFROST local AI, type a saved server name, or paste any <code>bifrost://</code> or <code>#ip=</code> link.
        </div>
      </div>

      <div class="prompts-row" id="prompts-row"></div>
    </div>
  </main>

  <footer class="minimal-footer-wrap" id="bottom-dock-wrap">
    <button type="button" class="crypto-footer" onclick="openInspector('security')" style="cursor:pointer;" title="Click to inspect full encryption, IFAC, Lock 2 Device ID &amp; build details">
      🔒 <strong>End-to-End Encrypted</strong> · Zero DNS · Zero Open Ports · <span style="color:#7dd3fc;">Inspect Security →</span>
    </button>
  </footer>

  <!-- Unified Progressive-Disclosure Deep View / Technical Inspector Drawer -->
  <div class="drawer-backdrop" id="drawer-backdrop" onclick="if(event.target===this) closeDrawer()">
    <aside class="drawer">
      <div class="drawer-head">
        <div>
          <h2 class="mono">🧭 BIFROST DEEP VIEW</h2>
          <div style="font-size:11.5px;color:var(--muted);margin-top:2px;">Relays, live mesh topology, locks &amp; quick guide</div>
        </div>
        <button type="button" class="top-btn mono" onclick="closeDrawer()">✕ CLOSE</button>
      </div>

      <div class="insp-tabs" role="tablist">
        <button type="button" class="insp-tab active" data-tab="overview" onclick="switchInspectorTab('overview')">Overview &amp; Relays</button>
        <button type="button" class="insp-tab" data-tab="nodes" id="insp-tab-nodes" onclick="switchInspectorTab('nodes')">Nodes (0)</button>
        <button type="button" class="insp-tab" data-tab="security" onclick="switchInspectorTab('security')">Security &amp; Locks</button>
        <button type="button" class="insp-tab" data-tab="guide" onclick="switchInspectorTab('guide')">How It Works</button>
      </div>

      <!-- TAB 1: OVERVIEW & RELAYS -->
      <div class="insp-pane active" id="insp-pane-overview">
        <div class="peer-card" id="offline-mode-card" style="border-color:rgba(56,189,248,0.38);">
          <div style="display:flex;justify-content:space-between;align-items:center;gap:10px;flex-wrap:wrap;">
            <div>
              <div class="mono" style="font-size:11px;font-weight:800;color:#bae6fd;">🛡️ OFFLINE / AIR-GAP MODE</div>
              <div style="font-size:11.5px;color:var(--muted);margin-top:2px;" id="offline-mode-desc">Online — direct relays &amp; Port-443 Travel Bridges active.</div>
            </div>
            <button type="button" class="btn-sm holo mono" id="offline-mode-btn" onclick="toggleOfflineMode()">✈ GO OFFLINE</button>
          </div>
        </div>

        <div class="kv-grid">
          <div class="kv-box">
            <div class="kv-lbl">Mesh Relays</div>
            <div class="kv-val mono" id="ov-relays">Checking...</div>
          </div>
          <div class="kv-box">
            <div class="kv-lbl">Live Ghost Nodes</div>
            <div class="kv-val mono" id="ov-nodes">0 online</div>
          </div>
          <div class="kv-box">
            <div class="kv-lbl">Local Sovereign AI</div>
            <div class="kv-val mono" id="ov-ai">Not linked</div>
          </div>
          <div class="kv-box">
            <div class="kv-lbl">Hardware USB Key</div>
            <div class="kv-val mono" id="ov-usb">Not inserted</div>
          </div>
        </div>

        <div class="peer-card" style="border-color:rgba(56,189,248,0.38);">
          <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;">
            <div class="mono" style="font-size:11px;font-weight:800;color:#7dd3fc;">🌐 RETICULUM RELAYS</div>
            <button type="button" class="btn-sm holo mono" id="probe-relays-btn" onclick="reprobeRelays()">↻ RE-TEST RELAYS</button>
          </div>
          <div style="font-size:11.5px;color:var(--muted);">Relays connect your device to your private mesh. Saved in <code>~/.config/bifrost/peers.json</code>.</div>
          <div id="relays-list" style="display:flex;flex-direction:column;gap:6px;font-size:11.5px;color:var(--muted);">Checking saved relays...</div>
          <form onsubmit="event.preventDefault(); addRelayPeer();" style="display:flex;gap:6px;margin-top:4px;">
            <input id="relay-addr-input" class="mono" placeholder="Add relay host:port (e.g. 203.0.113.10:14290)" style="flex:1;background:rgba(2,8,5,0.92);border:1px solid var(--border);color:#fff;border-radius:8px;padding:7px 9px;font-size:11px;outline:none;" />
            <button type="submit" class="btn-sm mono">＋ CONNECT</button>
          </form>
          <div id="relay-msg" class="mono" style="font-size:10.5px;color:var(--muted);"></div>
        </div>

        <div class="peer-card" id="brains-fleet-card" style="border-color:rgba(192,132,252,0.42);">
          <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;">
            <div class="mono" style="font-size:11px;font-weight:800;color:#d8b4fe;">🧠 AI BRAIN FLEET (ALPHA · BRAVO · CHARLIE · DELTA)</div>
            <button type="button" class="btn-sm holo mono" id="brain-auto-btn" onclick="preferBrain('auto')">⚡ AUTO-ROUTE</button>
          </div>
          <div style="font-size:11.5px;color:var(--muted);line-height:1.45;">
            Auto-routes to your local Home Suitcase brain first and fails over seamlessly across Ventuno Q / MIMIR brains on the mesh.
          </div>
          <div id="brains-fleet-list" style="display:flex;flex-direction:column;gap:6px;font-size:11.5px;color:var(--muted);">Scanning for Ventuno Q / MIMIR brains...</div>
        </div>

        <div class="peer-card" id="knowledge-vault-card" style="border-color:rgba(16,185,129,0.42);">
          <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;">
            <div class="mono" style="font-size:11px;font-weight:800;color:#6ee7b7;">📚 BOT KNOWLEDGE VAULT (BROKK · @S3-C · ANDVARI)</div>
            <button type="button" class="btn-sm holo mono" onclick="reloadKnowledgeVault()">↻ RELOAD</button>
          </div>
          <div style="font-size:11.5px;color:var(--muted);line-height:1.45;">
            Drop Ventuno Q manuals, pinouts, or code examples into <code id="kv-root-path">~/.config/bifrost/knowledge/</code> (or add one below). Bots read these offline in &lt;5 ms and cite exact sources.
          </div>
          <div id="knowledge-vault-list" style="display:flex;flex-direction:column;gap:5px;font-size:11.5px;color:var(--muted);">Loading local knowledge vault...</div>
          <details id="add-knowledge-details" style="margin-top:4px;">
            <summary class="mono" style="font-size:11px;font-weight:700;color:#6ee7b7;cursor:pointer;">＋ Add Manual or Code Example</summary>
            <form onsubmit="event.preventDefault(); saveKnowledgeDoc();" style="display:flex;flex-direction:column;gap:7px;margin-top:8px;">
              <div style="display:grid;grid-template-columns:130px 1fr;gap:6px;">
                <select id="kv-scope" class="mono" style="background:#020805;color:#e0f2fe;border:1px solid var(--border);border-radius:8px;padding:7px 9px;font-size:11px;outline:none;color-scheme:dark;">
                  <option value="brokk">BROKK (Hardware)</option>
                  <option value="s3c">@S3-C (Security)</option>
                  <option value="andvari">ANDVARI (DPP)</option>
                  <option value="shared">SHARED (All Bots)</option>
                </select>
                <input id="kv-filename" placeholder="Filename (e.g. ventuno_gpio_notes.md)" style="background:rgba(2,8,5,0.92);border:1px solid var(--border);color:#fff;border-radius:8px;padding:7px 9px;font-size:11.5px;outline:none;" />
              </div>
              <textarea id="kv-content" rows="4" placeholder="Paste datasheet notes, pinout table, or working C++/Python/Rust code snippet..." style="background:rgba(2,8,5,0.92);border:1px solid var(--border);color:#fff;border-radius:8px;padding:8px 9px;font-size:11.5px;font-family:var(--mono);outline:none;resize:vertical;"></textarea>
              <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;">
                <span id="kv-save-status" class="mono" style="font-size:10.5px;color:var(--muted);"></span>
                <button type="submit" class="btn-sm mono" style="border-color:rgba(16,185,129,0.55);color:#6ee7b7;">💾 SAVE TO VAULT</button>
              </div>
            </form>
          </details>
        </div>

        <div class="peer-card" id="travel-bridge-card" style="border-color:rgba(132,204,22,0.42);">
          <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;">
            <div class="mono" style="font-size:11px;font-weight:800;color:var(--lime);">✈️ TRAVEL BRIDGE (PORT 443 · PLANES &amp; HOTELS)</div>
          </div>
          <div style="font-size:11.5px;color:var(--muted);line-height:1.45;">
            Automatically bridges your Reticulum relay over standard Port 443 when direct ports (like <code>14290</code>) are blocked on flight or hotel Wi-Fi. Still 0 open server ports &amp; end-to-end encrypted.
          </div>
          <div id="bridges-list" style="display:flex;flex-direction:column;gap:7px;font-size:11.5px;color:var(--muted);">No travel bridges configured yet.</div>
          <details id="add-bridge-details" style="margin-top:4px;">
            <summary class="mono" style="font-size:11px;font-weight:700;color:#7dd3fc;cursor:pointer;">＋ Add Travel Bridge (SSH or Cloudflare TCP)</summary>
            <form onsubmit="event.preventDefault(); saveTravelBridge();" style="display:flex;flex-direction:column;gap:7px;margin-top:8px;">
              <div style="display:grid;grid-template-columns:1fr 1fr;gap:6px;">
                <select id="br-kind" class="mono" onchange="updateBridgeTargetPlaceholder()" style="background:#020805;color:#e0f2fe;border:1px solid var(--border);border-radius:8px;padding:7px 9px;font-size:11px;outline:none;color-scheme:dark;">
                  <option value="ssh">SSH Tunnel (~/.ssh/config)</option>
                  <option value="cloudflared">Cloudflare Access TCP</option>
                </select>
                <input id="br-label" placeholder="Label (e.g. Dubai Lab)" style="background:rgba(2,8,5,0.92);border:1px solid var(--border);color:#fff;border-radius:8px;padding:7px 9px;font-size:11.5px;outline:none;" />
              </div>
              <div style="display:grid;grid-template-columns:1.6fr 0.8fr;gap:6px;">
                <input id="br-target" class="mono" placeholder="SSH host alias (e.g. my-relay-host)" style="background:rgba(2,8,5,0.92);border:1px solid var(--border);color:#bae6fd;border-radius:8px;padding:7px 9px;font-size:11px;outline:none;" />
                <input id="br-port" class="mono" type="number" min="1024" max="65535" value="14295" placeholder="Port" style="background:rgba(2,8,5,0.92);border:1px solid var(--border);color:#fff;border-radius:8px;padding:7px 9px;font-size:11px;outline:none;" />
              </div>
              <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;flex-wrap:wrap;">
                <label style="display:inline-flex;align-items:center;gap:6px;font-size:11.5px;color:#cfe4d7;cursor:pointer;">
                  <input id="br-auto" type="checkbox" checked /> Auto-connect when offline
                </label>
                <button type="submit" class="btn-sm mono">💾 SAVE &amp; CONNECT</button>
              </div>
              <div id="br-msg" class="mono" style="font-size:10.5px;color:var(--muted);"></div>
            </form>
          </details>
        </div>

        <div class="peer-card" style="border-color:rgba(16,185,129,0.35);">
          <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;">
            <div class="mono" style="font-size:11px;font-weight:800;color:#6ee7b7;">💾 LOCAL ENCRYPTED ASSET CACHE</div>
            <button type="button" class="btn-sm amber mono" onclick="clearEncCache()">🧹 CLEAR</button>
          </div>
          <div id="enc-cache-info" class="mono" style="font-size:11px;color:var(--muted);">0 files · 0.0 MB (static JS/CSS/3D models only)</div>
        </div>

        <div class="peer-card" style="border-color:rgba(245,158,11,0.35);">
          <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;">
            <div class="mono" style="font-size:11px;font-weight:800;color:#fcd34d;">🔑 IRONPASS USB KEY &amp; VAULT</div>
            <div style="display:flex;gap:6px;">
              <button type="button" class="btn-sm amber mono" onclick="closeDrawer(); openUsbVault();">OPEN DRAWER</button>
              <a class="btn-sm mono" style="text-decoration:none;" href="bifrost://home/usb-vault">FULL VAULT →</a>
            </div>
          </div>
          <div style="font-size:11.5px;color:var(--muted);">Works 100% offline. Encrypt files with AES-256-GCM onto your USB drive or unlock your hardware identity in RAM.</div>
        </div>
      </div>

      <!-- TAB 2: LIVE NODES & TOPOLOGY -->
      <div class="insp-pane" id="insp-pane-nodes">
        <div class="mono" style="font-size:11px; color:var(--muted);" id="listen-info">Scanning Reticulum announces...</div>
        <div class="ironman-hud" id="mesh-ironman-hud">
          <div class="ironman-hud-head">
            <div style="display:flex;align-items:center;gap:8px;">
              <svg width="26" height="26" viewBox="0 0 32 32" fill="none" aria-hidden="true">
                <circle cx="16" cy="16" r="13" stroke="#38bdf8" stroke-width="1.5" stroke-dasharray="4 3"/>
                <circle cx="16" cy="16" r="8" stroke="#84cc16" stroke-width="1.5"/>
                <polygon points="16,10 21,19 11,19" stroke="#e0f2fe" stroke-width="1.4" fill="rgba(56,189,248,0.2)"/>
                <circle cx="16" cy="16" r="2" fill="#bef264"/>
              </svg>
              <div>
                <div class="mono" style="font-size:10.5px;font-weight:800;color:#e0f2fe;letter-spacing:0.08em;">STARK // RETICULUM MESH HUD</div>
                <div class="mono" style="font-size:9.5px;color:#759685;">0-PORT CRYPTOGRAPHIC TOPOLOGY (CLICK NODE TO FILTER)</div>
              </div>
            </div>
            <div style="display:flex;align-items:center;gap:5px;flex-wrap:wrap;">
              <div style="display:inline-flex;background:rgba(2,8,5,0.9);border:1px solid rgba(56,189,248,0.3);border-radius:999px;padding:2px;gap:2px;">
                <button type="button" class="mono" id="hud-mode-topo" onclick="setHudMode('topo')" style="font-size:9.5px;font-weight:800;color:#020805;background:#38bdf8;border:none;padding:2px 8px;border-radius:999px;cursor:pointer;">⬡ TOPOLOGY</button>
                <button type="button" class="mono" id="hud-mode-geo" onclick="setHudMode('geo')" style="font-size:9.5px;font-weight:800;color:#7dd3fc;background:transparent;border:none;padding:2px 8px;border-radius:999px;cursor:pointer;">🌐 GEO MAP</button>
              </div>
              <a href="bifrost://home/ghost-map" class="mono" style="text-decoration:none;font-size:9.5px;font-weight:800;color:#5eead4;background:rgba(20,184,166,0.14);border:1px solid rgba(20,184,166,0.42);padding:2px 7px;border-radius:999px;">⛶ FULL MAP</a>
              <button type="button" class="mono" id="hud-core-links" onclick="setMeshFilter('all')" style="font-size:10px;font-weight:800;color:#bef264;background:rgba(132,204,22,0.14);border:1px solid rgba(132,204,22,0.4);padding:2px 8px;border-radius:999px;cursor:pointer;">0 LIVE · ALL</button>
            </div>
          </div>
          <div class="tron-svg-wrap" id="hud-topo-wrap">
            <svg viewBox="0 0 500 184" width="100%" style="display:block;height:auto;" aria-label="Reticulum Ironman TRON Mesh Topology">
              <g stroke="rgba(56,189,248,0.08)" stroke-width="1">
                <line x1="0" y1="46" x2="500" y2="46"/><line x1="0" y1="92" x2="500" y2="92"/><line x1="0" y1="138" x2="500" y2="138"/>
                <line x1="100" y1="0" x2="100" y2="184"/><line x1="200" y1="0" x2="200" y2="184"/><line x1="300" y1="0" x2="300" y2="184"/><line x1="400" y1="0" x2="400" y2="184"/>
              </g>
              <path d="M8 20V8h12M492 20V8h-12M8 164v12h12M492 164v12h-12" stroke="#38bdf8" stroke-width="1.5" fill="none" opacity="0.65"/>
              <polyline points="222,70 155,40 120,40" stroke="#38bdf8" stroke-width="1.6" fill="none" opacity="0.75"/>
              <polyline points="278,70 345,40 380,40" stroke="#c084fc" stroke-width="1.6" fill="none" opacity="0.75"/>
              <polyline points="222,94 155,134 120,134" stroke="#10b981" stroke-width="1.6" fill="none" opacity="0.75"/>
              <polyline points="278,94 345,134 380,134" stroke="#f59e0b" stroke-width="1.6" fill="none" opacity="0.75"/>
              <line x1="250" y1="112" x2="250" y2="146" stroke="#7dd3fc" stroke-width="1.6" stroke-dasharray="4 3" opacity="0.8"/>
              <g class="tron-node" onclick="setMeshFilter('all')">
                <circle cx="250" cy="82" r="32" stroke="#38bdf8" stroke-width="1.2" stroke-dasharray="5 3" fill="rgba(56,189,248,0.06)"/>
                <circle cx="250" cy="82" r="24" stroke="#84cc16" stroke-width="1.6" fill="rgba(2,12,8,0.92)"/>
                <polygon points="250,67 263,90 237,90" stroke="#e0f2fe" stroke-width="1.3" fill="rgba(56,189,248,0.18)"/>
                <text x="250" y="102" text-anchor="middle" fill="#bef264" font-family="monospace" font-size="7.5" font-weight="800">RNS CORE</text>
              </g>
              <g class="tron-node" onclick="setMeshFilter('spark')">
                <rect x="16" y="18" width="104" height="44" rx="7" stroke="#38bdf8" stroke-width="1.4" fill="rgba(4,16,24,0.92)"/>
                <rect x="24" y="29" width="16" height="16" rx="3" stroke="#38bdf8" stroke-width="1.3" fill="rgba(56,189,248,0.16)"/>
                <circle cx="32" cy="37" r="3" fill="#bef264"/>
                <text x="46" y="34" fill="#e0f2fe" font-family="monospace" font-size="9" font-weight="800">SPARKS</text>
                <text x="46" y="45" fill="#7dd3fc" font-family="monospace" font-size="7.5">ESP32 / LoRa</text>
                <text id="svg-cnt-sparks" x="112" y="35" text-anchor="end" fill="#38bdf8" font-family="monospace" font-size="11" font-weight="800">0</text>
              </g>
              <g class="tron-node" onclick="setMeshFilter('ai')">
                <rect x="380" y="18" width="104" height="44" rx="7" stroke="#c084fc" stroke-width="1.4" fill="rgba(16,8,28,0.92)"/>
                <polygon points="396,27 404,32 404,42 396,47 388,42 388,32" stroke="#c084fc" stroke-width="1.3" fill="rgba(168,85,247,0.2)"/>
                <circle cx="396" cy="37" r="2.5" fill="#bef264"/>
                <text x="410" y="34" fill="#f3e8ff" font-family="monospace" font-size="9" font-weight="800">AI BRAIN</text>
                <text x="410" y="45" fill="#d8b4fc" font-family="monospace" font-size="7.5">40 TOPS NPU</text>
                <text id="svg-cnt-ai" x="476" y="35" text-anchor="end" fill="#c084fc" font-family="monospace" font-size="11" font-weight="800">0</text>
              </g>
              <g class="tron-node" onclick="setMeshFilter('site')">
                <rect x="16" y="112" width="104" height="44" rx="7" stroke="#10b981" stroke-width="1.4" fill="rgba(4,20,14,0.92)"/>
                <circle cx="32" cy="134" r="8" stroke="#10b981" stroke-width="1.3" fill="rgba(16,185,129,0.16)"/>
                <ellipse cx="32" cy="134" rx="3.5" ry="8" stroke="#6ee7b7" stroke-width="1" fill="none"/>
                <text x="46" y="130" fill="#ecfdf5" font-family="monospace" font-size="9" font-weight="800">SITES</text>
                <text x="46" y="141" fill="#6ee7b7" font-family="monospace" font-size="7.5">0-Port Web</text>
                <text id="svg-cnt-web" x="112" y="131" text-anchor="end" fill="#10b981" font-family="monospace" font-size="11" font-weight="800">0</text>
              </g>
              <g class="tron-node" onclick="setMeshFilter('app')">
                <rect x="380" y="112" width="104" height="44" rx="7" stroke="#f59e0b" stroke-width="1.4" fill="rgba(22,14,4,0.92)"/>
                <rect x="389" y="126" width="6" height="6" rx="1" fill="#fcd34d"/>
                <rect x="397" y="126" width="6" height="6" rx="1" fill="#fcd34d"/>
                <rect x="389" y="134" width="6" height="6" rx="1" fill="#fcd34d"/>
                <rect x="397" y="134" width="6" height="6" rx="1" fill="#38bdf8"/>
                <text x="410" y="130" fill="#fef3c7" font-family="monospace" font-size="9" font-weight="800">APPS</text>
                <text x="410" y="141" fill="#fcd34d" font-family="monospace" font-size="7.5">Forge/Huginn</text>
                <text id="svg-cnt-apps" x="476" y="131" text-anchor="end" fill="#f59e0b" font-family="monospace" font-size="11" font-weight="800">0</text>
              </g>
              <g class="tron-node" onclick="setMeshFilter('asgaard')">
                <rect x="176" y="144" width="148" height="32" rx="7" stroke="#7dd3fc" stroke-width="1.4" fill="rgba(4,16,26,0.94)"/>
                <rect x="186" y="152" width="16" height="11" rx="2" stroke="#7dd3fc" stroke-width="1.2" fill="rgba(125,211,252,0.14)"/>
                <text x="208" y="159" fill="#e0f2fe" font-family="monospace" font-size="8.5" font-weight="800">ASGAARD &amp; NODES</text>
                <text x="208" y="169" fill="#7dd3fc" font-family="monospace" font-size="7">Hosts / Relays</text>
                <text id="svg-cnt-comp" x="315" y="163" text-anchor="end" fill="#bae6fd" font-family="monospace" font-size="11" font-weight="800">0</text>
              </g>
            </svg>
          </div>
          <!-- OFFLINE TACTICAL GEO MAP (0 external tiles, private ~/.config/bifrost/node_locations.json) -->
          <div id="hud-geo-wrap" style="display:none;flex-direction:column;gap:7px;margin-top:6px;">
            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;flex-wrap:wrap;">
              <div style="display:flex;gap:4px;flex-wrap:wrap;">
                <button type="button" class="btn-sm holo mono" id="geo-z-corridor" onclick="setGeoZoom('corridor')" style="padding:3px 7px;font-size:9.5px;">EU ↔ MENA</button>
                <button type="button" class="btn-sm holo mono" id="geo-z-nordic" onclick="setGeoZoom('nordic')" style="padding:3px 7px;font-size:9.5px;">SKÅNE / NORDIC</button>
                <button type="button" class="btn-sm holo mono" id="geo-z-gulf" onclick="setGeoZoom('gulf')" style="padding:3px 7px;font-size:9.5px;">GULF</button>
                <button type="button" class="btn-sm holo mono" id="geo-z-world" onclick="setGeoZoom('world')" style="padding:3px 7px;font-size:9.5px;">WORLD</button>
              </div>
              <div style="display:flex;gap:4px;">
                <button type="button" class="btn-sm mono" onclick="openPinEditor('', '', 'spark')" style="padding:3px 7px;font-size:9.5px;">＋ PIN NODE</button>
                <button type="button" class="btn-sm amber mono" onclick="exportPrivateGeoJson()" style="padding:3px 7px;font-size:9.5px;" title="Copy private GeoJSON for mesh.whattio.me">📤 GEOJSON</button>
              </div>
            </div>
            <div class="tron-svg-wrap" style="position:relative;overflow:hidden;border-radius:10px;border:1px solid rgba(56,189,248,0.32);background:radial-gradient(circle at 50% 45%, #071923 0%, #030a0f 100%);">
              <svg id="hud-geo-svg" viewBox="0 0 500 220" width="100%" style="display:block;height:auto;" aria-label="Offline Tactical Reticulum Geographic Mesh Map"></svg>
            </div>
            <div id="hud-geo-footer" class="mono" style="display:flex;justify-content:space-between;align-items:center;gap:8px;font-size:9.5px;color:#759685;flex-wrap:wrap;">
              <span>0 EXTERNAL TILES · PRIVATE LOCAL PINS (~/.config/bifrost/node_locations.json)</span>
              <span id="hud-geo-summary" style="color:#7dd3fc;">0 pinned</span>
            </div>
          </div>

          <!-- INLINE PRIVATE NODE PIN EDITOR -->
          <div id="node-pin-editor" style="display:none;margin-top:8px;padding:10px;border-radius:10px;background:rgba(3,12,18,0.96);border:1px solid rgba(56,189,248,0.48);">
            <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:7px;">
              <span class="mono" style="font-size:10.5px;font-weight:800;color:#7dd3fc;">📍 PRIVATE NODE LOCATION (LOCAL CHMOD 600 ONLY)</span>
              <button type="button" onclick="closePinEditor()" style="background:none;border:none;color:#94a3b8;cursor:pointer;font-size:13px;">✕</button>
            </div>
            <div style="display:flex;gap:4px;flex-wrap:wrap;margin-bottom:7px;">
              <button type="button" class="btn-sm holo mono" onclick="applyPinPreset('Skåne Coast',55.720,13.020)" style="padding:2px 6px;font-size:9.5px;">Skåne Coast</button>
              <button type="button" class="btn-sm holo mono" onclick="applyPinPreset('Skåne South',55.471,13.020)" style="padding:2px 6px;font-size:9.5px;">Skåne South</button>
              <button type="button" class="btn-sm holo mono" onclick="applyPinPreset('Malmö',55.605,13.003)" style="padding:2px 6px;font-size:9.5px;">Malmö</button>
              <button type="button" class="btn-sm holo mono" onclick="applyPinPreset('Copenhagen',55.676,12.568)" style="padding:2px 6px;font-size:9.5px;">Copenhagen</button>
              <button type="button" class="btn-sm holo mono" onclick="applyPinPreset('Gulf Hub',25.089,55.149)" style="padding:2px 6px;font-size:9.5px;">Gulf Hub</button>
              <button type="button" class="btn-sm holo mono" onclick="applyPinPreset('Field Kit',55.713,13.218)" style="padding:2px 6px;font-size:9.5px;">Field Kit</button>
            </div>
            <div style="display:grid;grid-template-columns:1fr 1fr;gap:6px;">
              <input id="pin-id" class="mono" placeholder="Node hash / ID (e.g. lora-gw-01)" style="background:#02080c;border:1px solid var(--border);color:#fff;border-radius:6px;padding:6px 8px;font-size:11px;outline:none;" />
              <input id="pin-label" class="mono" placeholder="Display label (e.g. Starwalker GW)" style="background:#02080c;border:1px solid var(--border);color:#fff;border-radius:6px;padding:6px 8px;font-size:11px;outline:none;" />
              <input id="pin-lat" type="number" step="0.0001" class="mono" placeholder="Latitude (e.g. 55.7200)" style="background:#02080c;border:1px solid var(--border);color:#bef264;border-radius:6px;padding:6px 8px;font-size:11px;outline:none;" />
              <input id="pin-lon" type="number" step="0.0001" class="mono" placeholder="Longitude (e.g. 13.0200)" style="background:#02080c;border:1px solid var(--border);color:#bef264;border-radius:6px;padding:6px 8px;font-size:11px;outline:none;" />
              <select id="pin-kind" class="mono" style="background:#02080c;border:1px solid var(--border);color:#e0f2fe;border-radius:6px;padding:6px 8px;font-size:11px;outline:none;">
                <option value="spark">SPARK / LoRa Radio</option>
                <option value="ai">AI BRAIN (Ventuno Q NPU)</option>
                <option value="relay">RETICULUM RELAY</option>
                <option value="site">0-PORT SITE / VAULT</option>
                <option value="app">GHOST APP / HOST</option>
                <option value="workstation">WORKSTATION (YOU)</option>
              </select>
              <input id="pin-rf" type="number" step="1" min="0" max="250" class="mono" placeholder="LoRa RF Ring km (e.g. 15)" style="background:#02080c;border:1px solid var(--border);color:#38bdf8;border-radius:6px;padding:6px 8px;font-size:11px;outline:none;" />
              <input id="pin-region" class="mono" placeholder="Region (e.g. Skåne / Gulf)" style="background:#02080c;border:1px solid var(--border);color:#fff;border-radius:6px;padding:6px 8px;font-size:11px;outline:none;" />
              <input id="pin-notes" class="mono" placeholder="Notes (e.g. Heltec V4 +28dBm)" style="background:#02080c;border:1px solid var(--border);color:#fff;border-radius:6px;padding:6px 8px;font-size:11px;outline:none;" />
            </div>
            <div style="display:flex;justify-content:space-between;align-items:center;gap:6px;margin-top:8px;">
              <div id="pin-msg" class="mono" style="font-size:10px;color:#7dd3fc;"></div>
              <div style="display:flex;gap:5px;">
                <button type="button" class="btn-sm mono" id="pin-del-btn" onclick="deletePrivatePin()" style="border-color:rgba(248,113,113,0.45);color:#fca5a5;">REMOVE</button>
                <button type="button" class="btn-sm mono" onclick="savePrivatePin()">✓ SAVE PIN</button>
              </div>
            </div>
          </div>
          <div class="hud-grid">
            <div class="hud-tile active" id="tile-all" onclick="setMeshFilter('all')" style="border-color:rgba(132,204,22,0.45);">
              <div class="hud-lbl mono" style="color:#bef264;">ALL NODES</div>
              <div class="hud-cnt mono" id="hud-count-all" style="color:#bef264;">0</div>
            </div>
            <div class="hud-tile" id="tile-spark" onclick="setMeshFilter('spark')" style="border-color:rgba(56,189,248,0.38);">
              <div class="hud-lbl mono">SPARKS</div>
              <div class="hud-cnt mono" id="hud-count-sparks" style="color:#38bdf8;">0</div>
            </div>
            <div class="hud-tile" id="tile-ai" onclick="setMeshFilter('ai')" style="border-color:rgba(168,85,247,0.42);">
              <div class="hud-lbl mono">AI BRAIN</div>
              <div class="hud-cnt mono" id="hud-count-ai" style="color:#d8b4fe;">0</div>
            </div>
            <div class="hud-tile" id="tile-site" onclick="setMeshFilter('site')" style="border-color:rgba(16,185,129,0.42);">
              <div class="hud-lbl mono">SITES</div>
              <div class="hud-cnt mono" id="hud-count-web" style="color:#6ee7b7;">0</div>
            </div>
            <div class="hud-tile" id="tile-app" onclick="setMeshFilter('app')" style="border-color:rgba(245,158,11,0.42);">
              <div class="hud-lbl mono">APPS/ASG</div>
              <div class="hud-cnt mono" id="hud-count-apps" style="color:#fcd34d;">0</div>
            </div>
          </div>
        </div>

        <div id="peers-list" style="display:flex; flex-direction:column; gap:10px;"></div>

        <div class="peer-card" style="border-color:rgba(56,189,248,0.36);">
          <div class="mono" style="font-size:11px;font-weight:800;color:#38bdf8;">🔌 LOCAL LAN ESP32-S3 HARDWARE (UDP 14299)</div>
          <div id="lan-esp32-list" class="mono" style="font-size:11px;color:var(--muted);">Listening passively for SINDRI / BifrostNode.h beacons on LAN...</div>
        </div>

        <details class="peer-card" style="border-color:rgba(245,158,11,0.28);">
          <summary class="mono" style="font-size:11px;font-weight:800;color:var(--amber);cursor:pointer;">⚡ Developer Tool: Raw JSON-over-Reticulum Probe</summary>
          <div class="probe-box" style="border-top:none;padding-top:10px;">
            <input id="dpp-target" class="mono" value="7b940270ec9ce7685a533112fd603723" placeholder="128-bit destination hash" />
            <input id="dpp-path" class="mono" value="/dpp/drone-01" placeholder="Path (e.g. /dpp/drone-01)" />
            <button type="button" class="btn-sm amber mono" onclick="probeJson()">FETCH PURE JSON</button>
            <pre class="probe-out mono" id="dpp-out">Ready.</pre>
          </div>
        </details>
      </div>

      <!-- TAB 3: SECURITY, LOCKS & BUILD -->
      <div class="insp-pane" id="insp-pane-security">
        <div class="peer-card" style="border-color:rgba(16,185,129,0.42);">
          <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;">
            <div class="mono" style="font-size:11px;font-weight:800;color:#6ee7b7;">🛡️ ZERO-PORT ISOLATION</div>
            <span class="status-chip online mono" style="padding:3px 9px;font-size:10px;">0 HTTP PORTS · 0 DNS</span>
          </div>
          <div style="font-size:12px;color:#cfe4d7;line-height:1.5;">
            All traffic runs in-process over <strong>512-bit Curve25519</strong> (ephemeral X25519 ECDH + Ed25519 identity) with <strong>AES-256-CBC + HMAC-SHA256</strong>. Standard <code>http://</code> and <code>https://</code> egress is blocked.
          </div>
        </div>

        <div class="peer-card" style="border-color:rgba(245,158,11,0.38);">
          <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;">
            <div class="mono" style="font-size:11px;font-weight:800;color:#fcd34d;">🔐 LOCK 1 · NETWORK KEY (IFAC)</div>
            <span class="status-chip waiting mono" id="ifac-chip" style="padding:3px 9px;font-size:10px;">IFAC: OFF</span>
          </div>
          <div style="font-size:12px;color:var(--muted);line-height:1.45;">
            Optional shared network key that masks Reticulum packets on shared relays. Both your browser and your vaults must use the same IFAC setting.
          </div>
        </div>

        <div class="peer-card" style="border-color:rgba(56,189,248,0.42);">
          <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;">
            <div class="mono" style="font-size:11px;font-weight:800;color:#bae6fd;">🔑 LOCK 2 · THIS DEVICE'S ACCESS ID</div>
            <button type="button" class="btn-sm holo mono" id="sec-copy-cid-btn" onclick="copyMyClientId()">📋 COPY ID</button>
          </div>
          <input id="sec-client-id" class="hash-box mono" readonly value="loading..." onclick="this.select(); copyMyClientId();" style="width:100%;cursor:pointer;outline:none;" />
          <div style="font-size:12px;color:var(--muted);line-height:1.45;">
            Your persistent Ed25519 hardware badge. Give this 32-hex ID to a vault operator once to whitelist this computer in <code>allowed_clients.txt</code>.
          </div>
        </div>

        <div class="peer-card" style="border-color:rgba(167,139,250,0.35);">
          <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;">
            <div>
              <div class="mono" style="font-size:11px;font-weight:800;color:#ddd6fe;">🧠 AI REASONING TRACE</div>
              <div style="font-size:11.5px;color:var(--muted);margin-top:2px;">Show step-by-step thinking tokens from Ventuno Q / MIMIR models.</div>
            </div>
            <button type="button" class="top-btn mono" id="think-toggle" onclick="toggleThinking()">🧠 THINK: OFF</button>
          </div>
        </div>

        <div class="peer-card" style="border-color:rgba(132,204,22,0.34);">
          <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;">
            <div class="mono" style="font-size:11px;font-weight:800;color:#bef264;">🔑 LOCAL AI API KEY</div>
            <span class="status-chip waiting mono" id="llm-key-chip" style="padding:3px 9px;font-size:10px;">NOT SET</span>
          </div>
          <div style="font-size:11.5px;color:var(--muted);">Saved locally with <code>chmod 600</code> in <code>~/.config/bifrost/llm_api_key</code> and applied immediately (no restart).</div>
          <form onsubmit="event.preventDefault(); saveLlmKeyFromSecurity();" style="display:flex;gap:6px;">
            <input id="sec-llm-key-input" type="password" class="mono" placeholder="Paste Ventuno Q / MIMIR API key..." style="flex:1;background:rgba(2,8,5,0.92);border:1px solid var(--border);color:#fff;border-radius:8px;padding:7px 9px;font-size:11px;outline:none;" />
            <button type="submit" class="btn-sm mono">💾 SAVE</button>
          </form>
          <div id="sec-llm-key-msg" class="mono" style="font-size:10.5px;color:var(--muted);"></div>
        </div>

        <div class="peer-card" style="border-color:rgba(148,198,168,0.22);">
          <div class="mono" style="font-size:11px;font-weight:800;color:#bae6fd;">⚙️ BUILD &amp; RUNTIME</div>
          <div class="hash-box mono" style="color:#94a3b8;">{{BIFROST_BUILD_TAG}}</div>
          <div class="mono" id="sec-llm-info" style="font-size:11px;color:var(--muted);">Local AI model: —</div>
        </div>
      </div>

      <!-- TAB 4: HOW IT WORKS (PLAIN-ENGLISH GUIDE) -->
      <div class="insp-pane" id="insp-pane-guide">
        <div style="font-size:12.5px;color:#cfe4d7;line-height:1.55;">
          BIFROST is a private browser for your own servers, sensors, and local AI — with <strong>no cloud, no public IPs, and no open ports</strong>. Here is the entire system in 4 pieces:
        </div>
        <div class="guide-step">
          <div class="guide-step-num mono">01 · THE BRIDGE</div>
          <div class="guide-step-title">Relays connect you to your private mesh</div>
          <div class="guide-step-body">A relay is simply a bridge address (like <code>192.168.0.223:14295</code> on your lab Wi-Fi, or a remote address when traveling). If your current Wi-Fi blocks that port (common on flights), BIFROST switches cleanly to Offline Mode.</div>
        </div>
        <div class="guide-step">
          <div class="guide-step-num mono">02 · ZERO-IP SERVERS</div>
          <div class="guide-step-title">Ghost Apps use cryptographic addresses, not websites</div>
          <div class="guide-step-body">Instead of <code>.com</code> domains and open web ports, each Ghost App (Huginn, Forge, Sessrumnir, Ventuno Q AI) has a 128-bit cryptographic address (<code>bifrost://...</code>). Only devices on your mesh can find or talk to it.</div>
        </div>
        <div class="guide-step">
          <div class="guide-step-num mono">03 · TWO SIMPLE LOCKS</div>
          <div class="guide-step-title">Device ID (Lock 2) &amp; Network Key (Lock 1)</div>
          <div class="guide-step-body">Every computer running BIFROST gets a permanent <strong>Device ID</strong> (found in <strong>Security &amp; Locks</strong> or <strong>Pair</strong>). Adding it once to your server lets this Mac in forever — no passwords to type.</div>
        </div>
        <div class="guide-step">
          <div class="guide-step-num mono">04 · ALWAYS WORKS OFF-GRID</div>
          <div class="guide-step-title">Tools that work even with zero connection</div>
          <div class="guide-step-body">Even at 35,000 feet with no relay reachable, your <strong>USB Vault</strong> (AES-256-GCM encrypted files), <strong>Ghost Map</strong>, and <strong>QR Tags</strong> run 100% locally on your Mac.</div>
        </div>
        <div style="display:flex;gap:8px;flex-wrap:wrap;margin-top:4px;">
          <button type="button" class="btn-sm holo mono" onclick="closeDrawer(); openZen();">ᛉ READ THE ZEN OF BIFROST</button>
          <button type="button" class="btn-sm mono" onclick="closeDrawer(); openContacts();">⚡ PAIR ANOTHER DEVICE</button>
        </div>
      </div>
    </aside>
  </div>

  <!-- Slide-over 1-QR Pair Device & Saved Ghost Servers Drawer -->
  <!-- Slide-over IronPass IPK1 USB Key & Encrypted Drive Drawer -->
  <div class="drawer-backdrop" id="usb-backdrop" onclick="if(event.target===this) closeUsbVault()">
    <aside class="drawer">
      <div class="drawer-head">
        <h2 class="mono" style="font-size:15px;">🔑 IRONPASS USB KEY &amp; DRIVE</h2>
        <div style="display:flex;gap:6px;align-items:center;">
          <a class="btn-sm mono" style="text-decoration:none;border-color:rgba(16,185,129,0.55);color:#6ee7b7;" href="bifrost://home/usb-vault">🖥️ FULL VAULT</a>
          <button type="button" class="top-btn mono" onclick="closeUsbVault()">✕ CLOSE</button>
        </div>
      </div>
      <div class="peer-card" style="border-color:rgba(245,158,11,0.45);">
        <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;">
          <div class="mono" style="font-size:11px;font-weight:800;color:#fcd34d;">🔌 DETECTED IPK1 USB STICKS</div>
          <button type="button" class="btn-sm mono" onclick="refreshUsbVault()">↻ SCAN USB</button>
        </div>
        <select id="usb-drive-select" class="mono" style="background:#020805;color:#fff;border:1px solid var(--border);border-radius:8px;padding:7px 9px;font-size:11.5px;outline:none;-webkit-appearance:none;appearance:none;color-scheme:dark;"></select>
        <div id="usb-unlock-box" style="display:flex;flex-direction:column;gap:8px;margin-top:4px;">
          <form onsubmit="event.preventDefault(); unlockUsbVault();" style="display:flex;gap:6px;">
            <input id="usb-pass-input" type="password" class="mono" placeholder="Enter USB vault passphrase..." style="flex:1;background:#020805;color:#fff;border:1px solid var(--border);border-radius:8px;padding:7px 10px;font-size:12px;outline:none;" />
            <button type="submit" class="btn-sm amber mono">🔓 UNLOCK IN RAM</button>
          </form>
          <div id="usb-msg" class="mono" style="font-size:10.5px;color:var(--muted);">Key is decrypted strictly in zeroized RAM and wiped on lock.</div>
        </div>
        <div id="usb-active-box" style="display:none;flex-direction:column;gap:8px;margin-top:4px;">
          <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;">
            <span class="status-chip online mono" id="usb-who-badge" style="font-size:10.5px;">WHO: —</span>
            <span class="status-chip mono" id="usb-what-badge" style="font-size:10.5px;border-color:rgba(56,189,248,0.5);color:#7dd3fc;">WHAT: —</span>
          </div>
          <div class="hash-box mono" id="usb-pubkey-box" style="font-size:10.5px;">—</div>
          <div>
            <button type="button" class="btn-sm amber mono" onclick="lockUsbVault()">🔒 LOCK &amp; WIPE RAM</button>
          </div>
        </div>
      </div>
      <div class="peer-card" id="usb-drive-card" style="display:none;border-color:rgba(16,185,129,0.42);">
        <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;">
          <div class="mono" style="font-size:11px;font-weight:800;color:#6ee7b7;">💾 ENCRYPTED DRIVE (AES-256-GCM · IPF1)</div>
          <div style="display:flex;gap:6px;align-items:center;">
            <select id="usb-upload-folder" class="mono" style="background:#020805;color:#bef264;border:1px solid var(--border);border-radius:7px;padding:4px 7px;font-size:10.5px;outline:none;-webkit-appearance:none;appearance:none;color-scheme:dark;">
              <option value="General">📁 General</option>
              <option value="Hardware_Twins">📁 Hardware_Twins</option>
              <option value="DPPs">📁 DPPs</option>
              <option value="Documents">📁 Documents</option>
              <option value="Media">📁 Media</option>
            </select>
            <label class="btn-sm mono" style="cursor:pointer;">
              ＋ ENCRYPT FILE
              <input id="usb-file-input" type="file" style="display:none;" onchange="uploadToUsbDrive(this.files[0]); this.value='';" />
            </label>
          </div>
        </div>
        <div style="display:flex;gap:6px;flex-wrap:wrap;margin-top:2px;">
          <input id="usb-search-input" class="mono" placeholder="🔍 Search encrypted USB files..." oninput="renderUsbFiles()" style="flex:1;min-width:150px;background:#020805;color:#fff;border:1px solid var(--border);border-radius:8px;padding:6px 9px;font-size:11px;outline:none;" />
          <select id="usb-sort-select" class="mono" onchange="renderUsbFiles()" style="background:#020805;color:#7dd3fc;border:1px solid var(--border);border-radius:8px;padding:6px 8px;font-size:11px;outline:none;-webkit-appearance:none;appearance:none;color-scheme:dark;">
            <option value="newest">Newest</option>
            <option value="name">Name A→Z</option>
            <option value="size">Largest</option>
            <option value="type">Type</option>
          </select>
        </div>
        <div id="usb-folder-tabs" style="display:flex;gap:5px;flex-wrap:wrap;"></div>
        <div id="usb-drive-msg" class="mono" style="font-size:10.5px;color:var(--muted);">Files &amp; folders are AES-256-GCM encrypted inside IPF1 containers.</div>
        <div id="usb-files-list" style="display:flex;flex-direction:column;gap:7px;"></div>
      </div>
      <div class="peer-card" id="usb-sess-card" style="display:none;border-color:rgba(56,189,248,0.42);">
        <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;">
          <div class="mono" style="font-size:11px;font-weight:800;color:#7dd3fc;">🏰 SESSRUMNIR RETICULUM SYNC</div>
          <button type="button" class="btn-sm mono" onclick="fetchSessFiles()">↻ FETCH VAULT FILES</button>
        </div>
        <div id="usb-sess-msg" class="mono" style="font-size:10.5px;color:var(--muted);">Pull files from Sessrumnir over Reticulum &amp; encrypt straight to your USB drive.</div>
        <div id="usb-sess-list" style="display:flex;flex-direction:column;gap:6px;max-height:240px;overflow-y:auto;"></div>
      </div>
    </aside>
  </div>

  <!-- In-page RAM-Only USB File Preview Modal (never navigates away from BIFROST) -->
  <div class="drawer-backdrop" id="usb-preview-modal" onclick="if(event.target===this) closeUsbPreview()" style="align-items:center;justify-content:center;padding:44px 20px 20px;">
    <div style="width:min(920px,94vw);max-height:88vh;background:#060d09;border:1px solid rgba(56,189,248,0.5);border-radius:14px;padding:16px;display:flex;flex-direction:column;gap:12px;box-shadow:0 20px 60px rgba(0,0,0,0.85);">
      <div style="display:flex;justify-content:space-between;align-items:center;gap:10px;">
        <div class="mono" id="usb-preview-title" style="font-size:13px;font-weight:800;color:#e0f2fe;">👁 RAM PREVIEW</div>
        <div style="display:flex;gap:8px;">
          <button type="button" class="btn-sm holo mono" id="usb-preview-save">⬇ SAVE</button>
          <button type="button" class="top-btn mono" onclick="closeUsbPreview()">✕ CLOSE PREVIEW</button>
        </div>
      </div>
      <div id="usb-preview-body" style="display:flex;align-items:center;justify-content:center;overflow:auto;max-height:76vh;background:#020705;border-radius:10px;padding:8px;"></div>
    </div>
  </div>

  <div class="drawer-backdrop" id="contacts-backdrop" onclick="if(event.target===this) closeContacts()">
    <aside class="drawer">
      <div class="drawer-head">
        <h2 class="mono">⚡ PAIR DEVICE &amp; SAVED NODES</h2>
        <button type="button" class="top-btn mono" onclick="closeContacts()">✕ CLOSE</button>
      </div>

      <div class="peer-card" style="border-color:rgba(132,204,22,0.52); background:linear-gradient(155deg, rgba(132,204,22,0.10), rgba(6,15,11,0.94)); align-items:center; text-align:center;">
        <div class="mono" style="font-size:11px;font-weight:800;color:var(--lime);letter-spacing:0.06em;">📤 ADD A NEW BIFROST (5-SECOND SETUP)</div>
        <div style="font-size:11.5px;color:#cfe4d7;line-height:1.45;">
          Scan with <strong>📷 SCAN QR</strong> on any new Mac or Linux BIFROST — or click <strong>Copy Pair Link</strong> &amp; paste it into the Omnibox.
        </div>
        <div id="pair-qr-box" style="background:#fff;padding:10px;border-radius:12px;display:inline-flex;align-items:center;justify-content:center;min-width:220px;min-height:220px;box-shadow:0 8px 24px rgba(0,0,0,0.45);">
          <span class="mono" style="color:#020805;font-size:11px;">Generating QR...</span>
        </div>
        <div id="pair-meta" class="mono" style="font-size:10.5px;color:#a7f3d0;">Loading relays, dock &amp; saved nodes...</div>
        <div style="display:flex;gap:8px;flex-wrap:wrap;justify-content:center;">
          <button type="button" class="btn-sm mono" id="copy-pair-btn" onclick="copyPairLink()">📋 COPY PAIR LINK</button>
          <button type="button" class="btn-sm holo mono" onclick="loadPairBundle()">↻ REFRESH QR</button>
        </div>
      </div>

      <div class="peer-card" style="border-color:rgba(56,189,248,0.42);">
        <div class="mono" style="font-size:11px;font-weight:800;color:#7dd3fc;">📥 JOIN AN EXISTING BIFROST REALM</div>
        <form onsubmit="event.preventDefault(); importPairLink();" style="display:flex;gap:6px;">
          <input id="pair-import-input" class="mono" placeholder="Paste bifrost-pair://... link here" style="flex:1;background:rgba(2,8,5,0.92);border:1px solid var(--border);color:#fff;border-radius:8px;padding:7px 9px;font-size:11px;outline:none;" />
          <button type="submit" class="btn-sm mono">⚡ JOIN</button>
        </form>
        <div id="pair-import-msg" class="mono" style="font-size:10.5px;color:var(--muted);">Imports relays, Ghost Dock apps &amp; saved nodes in one step.</div>
      </div>

      <div class="peer-card" style="border-color:rgba(148,198,168,0.28);">
        <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;">
          <div class="mono" style="font-size:11px;font-weight:800;color:#bae6fd;">🔑 THIS DEVICE ACCESS KEY (LOCK 2)</div>
          <button type="button" class="btn-sm holo mono" id="copy-cid-btn" onclick="copyMyClientId()">📋 COPY ID</button>
        </div>
        <input id="my-client-id" class="hash-box mono" readonly value="loading..." onclick="this.select(); copyMyClientId();" style="width:100%;cursor:pointer;outline:none;" title="Click to select & copy your 32-hex Ed25519 Client ID" />
        <div class="mono" style="font-size:10px;color:var(--muted);">Security badge only (for unlocking private Lock 2 vaults — not a website address).</div>
      </div>

      <div style="display:flex;justify-content:space-between;align-items:center;margin-top:4px;">
        <div class="mono" style="font-size:11px;font-weight:800;color:#d4e8dc;letter-spacing:0.06em;">★ SAVED GHOST SERVERS &amp; APPS</div>
        <span class="mono" style="font-size:10px;color:var(--muted);">Type petname in Omnibox (0 DNS)</span>
      </div>

      <div id="contacts-list" style="display:flex; flex-direction:column; gap:10px;"></div>

      <details id="manual-node-details" class="peer-card" style="border-color:rgba(148,198,168,0.22);">
        <summary class="mono" style="font-size:11px; font-weight:800; color:var(--muted); cursor:pointer;">＋ Advanced: Add Server Hash Manually</summary>
        <div style="display:flex;flex-direction:column;gap:8px;margin-top:10px;">
          <input id="cb-card" class="mono" placeholder="Paste bifrost-card://... or bifrost://<hash>/ to auto-fill" oninput="parseInviteCardInput()" style="background:rgba(2,8,5,0.92);border:1px solid var(--border);color:#fff;border-radius:8px;padding:7px 9px;font-size:11px;outline:none;" />
          <div style="display:grid; grid-template-columns:1fr 1.4fr; gap:7px;">
            <input id="cb-petname" class="mono" placeholder="short name (e.g. forge)" style="background:rgba(2,8,5,0.92);border:1px solid var(--border);color:#fff;border-radius:8px;padding:7px 9px;font-size:11.5px;outline:none;" />
            <input id="cb-label" placeholder="Friendly label" style="background:rgba(2,8,5,0.92);border:1px solid var(--border);color:#fff;border-radius:8px;padding:7px 9px;font-size:11.5px;outline:none;" />
          </div>
          <input id="cb-hash" class="mono" placeholder="32-hex 128-bit Reticulum server destination hash" style="background:rgba(2,8,5,0.92);border:1px solid var(--border);color:#bae6fd;border-radius:8px;padding:7px 9px;font-size:11px;outline:none;" />
          <input id="cb-notes" placeholder="Notes (optional)" style="background:rgba(2,8,5,0.92);border:1px solid var(--border);color:#fff;border-radius:8px;padding:7px 9px;font-size:11px;outline:none;" />
          <div style="display:flex; align-items:center; justify-content:space-between; gap:8px;">
            <span id="cb-msg" class="mono" style="font-size:10.5px; color:var(--muted);">Ready.</span>
            <button type="button" class="btn-sm mono" onclick="saveContact()">💾 SAVE NODE</button>
          </div>
        </div>
      </details>
    </aside>
  </div>

  <!-- Slide-over Offline Hybrid #ip= QR Scanner Drawer -->
  <div class="drawer-backdrop" id="qr-backdrop" onclick="if(event.target===this) closeQrScanner()">
    <aside class="drawer">
      <div class="drawer-head">
        <h2 class="mono">📷 IRONPASS HYBRID QR SCANNER</h2>
        <button type="button" class="top-btn mono" onclick="closeQrScanner()">✕ CLOSE</button>
      </div>
      <div class="mono" style="font-size:11px; color:var(--muted);">
        100% offline local QR decoding (0 cloud calls). Hold a printed <strong>Hybrid #ip=</strong>, <strong>ironpass://</strong>, or <strong>bifrost-card://</strong> tag to your camera, drop/paste a QR screenshot, or scan with a USB scanner.
      </div>
      <div class="peer-card" style="border-color:rgba(132,204,22,0.45); align-items:center;">
        <div style="position:relative; width:100%; max-width:380px; aspect-ratio:4/3; background:#020604; border:1px solid rgba(132,204,22,0.35); border-radius:10px; overflow:hidden; display:flex; align-items:center; justify-content:center;">
          <video id="qr-video" autoplay playsinline muted style="width:100%; height:100%; object-fit:cover; display:none;"></video>
          <div id="qr-placeholder" class="mono" style="font-size:11px; color:var(--muted); text-align:center; padding:16px;">Camera idle — click START CAMERA below or upload/paste a QR image.</div>
          <div style="position:absolute; inset:16%; border:2px dashed rgba(132,204,22,0.6); border-radius:10px; pointer-events:none;"></div>
        </div>
        <canvas id="qr-canvas" style="display:none;"></canvas>
        <div style="display:flex; flex-wrap:wrap; gap:8px; width:100%; justify-content:center;">
          <button type="button" class="btn-sm mono" id="qr-cam-btn" onclick="toggleQrCamera()">🎥 START CAMERA</button>
          <label class="btn-sm holo mono" style="display:inline-flex; align-items:center; gap:4px; cursor:pointer;">
            🖼️ UPLOAD QR IMAGE
            <input type="file" id="qr-file-input" accept="image/*" style="display:none;" onchange="decodeQrImageFile(event)" />
          </label>
        </div>
        <div id="qr-status" class="mono" style="font-size:11px; color:var(--lime); text-align:center; word-break:break-all;">Ready to scan.</div>
      </div>
      <div class="peer-card" style="border-color:rgba(56,189,248,0.38);">
        <div class="mono" style="font-size:11px; font-weight:800; color:#7dd3fc;">⌨️ USB QR SCANNER / PASTE HYBRID #ip= LINK</div>
        <form onsubmit="event.preventDefault(); submitQrManual();" style="display:flex; gap:6px;">
          <input id="qr-manual-input" class="mono" placeholder="Scan with USB reader or paste https://...#ip=..." style="flex:1; background:rgba(2,8,5,0.92); border:1px solid var(--border); color:#fff; border-radius:8px; padding:7px 9px; font-size:11px; outline:none;" />
          <button type="submit" class="btn-sm mono">GO →</button>
        </form>
      </div>
    </aside>
  </div>

  <!-- Slide-over The Zen of BIFROST Manifesto Drawer -->
  <div class="drawer-backdrop" id="zen-backdrop" onclick="if(event.target===this) closeZen()">
    <aside class="drawer">
      <div class="drawer-head">
        <h2 class="mono">ᛉ THE ZEN OF BIFROST</h2>
        <button type="button" class="top-btn mono" onclick="closeZen()">✕ CLOSE</button>
      </div>
      <div class="peer-card" style="border-color:rgba(132,204,22,0.5); background:linear-gradient(150deg, rgba(16,185,129,0.12), rgba(56,189,248,0.08));">
        <div class="mono" style="font-size:10.5px; font-weight:800; color:var(--lime); letter-spacing:0.1em;">THE MANTRA · NORTH STAR</div>
        <div style="font-size:14px; font-weight:800; color:#fff; line-height:1.45;">“What cannot be seen cannot be attacked.”</div>
        <div style="font-size:12px; color:#d4ebe0; line-height:1.6;">
          <strong>BIFROST</strong> is the 100% sovereign, zero-IP Ghost Realm — a new way of computing and running local agentic AI with <strong>no cloud, no DNS, no public IP addresses, and zero open server ports</strong>. Powered by heavy end-to-end encryption over <strong>Reticulum</strong>, BIFROST complements <strong>ASGAARD</strong> wherever absolute discretion, invisibility, and off-grid resilience matter most — starting on a palm-sized <strong>Ventuno Q (40 TOPS NPU)</strong> and scaling seamlessly to <strong>MIMIR</strong> local super-LLM servers (<strong>32 GB VRAM NVIDIA Ubuntu Linux</strong>, <strong>128 GB NVIDIA DGX Spark</strong> enclaves, and beyond) — on hardware you own.
        </div>
      </div>
      <div class="peer-card" style="border-color:rgba(56,189,248,0.35); gap:10px;">
        <div class="mono" style="font-size:10.5px; font-weight:800; color:#7dd3fc; letter-spacing:0.08em;">TEN PRINCIPLES OF THE GHOST REALM</div>
        <ol style="padding-left:18px; display:flex; flex-direction:column; gap:8px; font-size:12px; color:#d4e8dc; line-height:1.55;">
          <li><strong>Invisibility is the highest form of defense.</strong> Reachable means attackable. Eliminating public IPs, DNS, TLS CAs, and open ports removes the target before a scanner can knock.</li>
          <li><strong>Cross the bridge; leave the old world behind.</strong> Zero cookies, zero trackers, zero cloud decryption. End-to-end <strong>512-bit Curve25519 (X25519 + Ed25519)</strong>, <strong>AES-256-CBC + HMAC-SHA256</strong>, IFAC masking, and mutual Ed25519 hardware auth.</li>
          <li><strong>Zero trust in the wire — total freedom of transport.</strong> Fiber, Starlink, 5G, and Wi-Fi are untrusted pipes; out-of-band <strong>Sub-GHz LoRa</strong> carries emergency C2, telemetry, and offline DPPs when broadband goes dark.</li>
          <li><strong>Lean beats bloated. Every kilobyte is sacred.</strong> BIFROST is not a second legacy OS. Native Reticulum Ghost apps stay ultra-lean, zero-bloat, and fast across any link.</li>
          <li><strong>Your silicon, your mind.</strong> 100% local AI — starting on <strong>Ventuno Q (40 TOPS NPU)</strong> and scaling cleanly to <strong>MIMIR</strong> super-LLM servers (<strong>32 GB NVIDIA Ubuntu</strong> &amp; <strong>128 GB NVIDIA DGX Spark</strong>).</li>
          <li><strong>Two realms, one purpose — never a duplicate OS.</strong> <strong>ASGAARD</strong> powers broad enterprise/GPU-farm studios; <strong>BIFROST</strong> is the lean, off-grid Ghost Realm; <strong>CITADEL</strong> is the 0-port Linux fabric; <strong>IRONPASS</strong> is physical/cryptographic proof.</li>
          <li><strong>Identity belongs to hardware, not passwords.</strong> Persistent <strong>Ed25519 device keys</strong> and physical <strong>NTAG 424 DNA / Hybrid #ip=</strong> tags replace fragile Web2 logins.</li>
          <li><strong>Open wire, clean-room craft, honest engineering.</strong> Clean-room MIT Rust &amp; C++ over the public-domain Reticulum Wire Protocol (credit to inventor <strong>Mark Qvist</strong>) — strictly defensive and sovereign.</li>
          <li><strong>Ephemeral on the client, sovereign in the enclave.</strong> RAM-only incognito workstations + encrypted static cache; persistent truth stays inside your 0-port Linux enclaves.</li>
          <li><strong>Guided by curiosity, imagination, and craft.</strong> Exploring what computing becomes when privacy, autonomy, and local AI are the default laws of physics.</li>
        </ol>
      </div>
      <div class="peer-card" style="border-color:rgba(245,158,11,0.38);">
        <div class="mono" style="font-size:10.5px; font-weight:800; color:#fcd34d; letter-spacing:0.08em;">THE 4-QUESTION DECISION FILTER</div>
        <div class="mono" style="font-size:11px; color:#d4e8dc; line-height:1.6;">
          1. Works with 0 internet, 0 DNS, 0 cloud APIs?<br/>
          2. Lean &amp; native to Reticulum (400 B packets, zero Web2 bloat)?<br/>
          3. Preserves invisibility &amp; zero-IP discretion (0 open ports)?<br/>
          4. Scales across local silicon (Ventuno Q → MIMIR 32 GB GPU → MIMIR 128 GB DGX Spark)?
        </div>
      </div>
    </aside>
  </div>

<script src="/js/jsqr.js"></script>
<script>
const conversation = [];
let isBusy = false;
let enableThinking = false;
let llmHash = '7c59bece4ec5f6e0dd1a063eca029b30';
let llmModel = 'qwen3-4b-npu';
let savedContacts = [];
let latestPeers = [];
let latestNodeLocations = [];
let latestRelaysList = [];
let hudViewMode = 'topo';
let geoZoomKey = 'corridor';
let latestSituation = null;
let latestRelayHealth = [];
let latestBridges = [];
let latestBrains = [];
let latestOfflineMode = false;
let latestAppSkills = [];
let latestBookmarks = [];
let lastUserPrompt = '';
let situationCompact = false;
let activeInspectorTab = 'overview';
let myClientId = '';
let activeAgent = 'bifrost';

function enterChatMode() {
  const stage = document.getElementById('stage');
  if (stage) stage.classList.add('chat-active');
  document.body.classList.add('chat-mode');
}

function scrollChatToBottom() {
  const thread = document.getElementById('chat-thread');
  if (thread) {
    requestAnimationFrame(() => {
      thread.scrollTop = thread.scrollHeight;
    });
  }
}

function toggleLeftDockPin() {
  document.body.classList.toggle('left-dock-pinned');
  const pin = document.getElementById('ld-pin-btn');
  if (pin) {
    const pinned = document.body.classList.contains('left-dock-pinned');
    pin.textContent = pinned ? '📌' : '↔';
    pin.title = pinned ? 'Pinned open — click to auto-hide in chat' : 'Auto-hides in chat — click to pin open';
  }
}

const GHOST_AGENTS = {
  bifrost: {
    id: 'bifrost',
    callsign: 'BIFROST',
    role: 'Ghost Bridge AI',
    desc: 'Local Zero-IP assistant for Reticulum, Meshtastic, encryption, Travel Bridges, and your whatt.io Ghost Realm (distinct from Heimdal over in Asgaard).',
    icon: 'bifrost://home/icons/bifrost.png',
    color: '#84cc16',
    glow: 'rgba(132, 204, 22, 0.34)',
    soft: 'rgba(132, 204, 22, 0.16)',
    placeholder: 'Ask BIFROST — or enter bifrost://, ironpass://, @s3-c, @brokk...',
    tools: [
      { id: 'mesh_peers', label: '⚡ Mesh Status' },
      { id: 'camera_snap', label: '📷 0-Port Cam Snap' },
    ],
    prompts: [
      ['✦ Summarize live mesh', 'Summarize our live Reticulum mesh & relay status and explain how BIFROST complements Asgaard.'],
    ],
  },
  s3c: {
    id: 's3c',
    callsign: '@S3-C',
    role: 'Citadel Sentinel',
    desc: 'Zero-IP security specialist for 0-port Linux hardening, Curve25519 links, Lock 1 IFAC masking, Lock 2 Ed25519 allowlists, and defense-in-depth.',
    icon: 'bifrost://home/icons/bot-s3c.png',
    color: '#22c55e',
    glow: 'rgba(34, 197, 94, 0.34)',
    soft: 'rgba(34, 197, 94, 0.16)',
    placeholder: 'Ask @S3-C · Citadel Zero-IP Security Sentinel (0 open ports, IFAC, Lock 2)...',
    tools: [
      { id: 'citadel_shield', label: '⚡ Shield Audit' },
      { id: 'citadel_breakout', label: '🔥 eBPF Breakout Test' },
    ],
    prompts: [
      ['✦ Brief live threat posture', 'Using live telemetry from our 0-port Citadel node, summarize our firewall drops, Lock 1 IFAC, and Lock 2 Ed25519 posture.'],
    ],
  },
  andvari: {
    id: 'andvari',
    callsign: 'ANDVARI',
    role: 'IronPass Forger',
    desc: 'Specialist for EU ESPR / CIRPASS-2 Digital Product Passports, Hybrid #ip= tags, NTAG 424 DNA hardware identity, and GS1 EPCIS 2.0 ledgers.',
    icon: 'bifrost://home/icons/bot-andvari.png',
    color: '#f59e0b',
    glow: 'rgba(245, 158, 11, 0.34)',
    soft: 'rgba(245, 158, 11, 0.16)',
    placeholder: 'Ask Andvari · IronPass EU ESPR, Hybrid #ip= & GS1 EPCIS 2.0 Ledger Forger...',
    tools: [
      { id: 'forge_inventory', label: '⚡ Passport Vault' },
      { id: 'forge_identity', label: '⚡ Forge Identity' },
    ],
    prompts: [
      ['✦ Audit Hybrid #ip= tiers', 'Using our live IronPass Forge & Vault inventory, explain how Hybrid #ip= tags separate public EU ESPR passports from the signed IronPass Ledger.'],
    ],
  },
  brokk: {
    id: 'brokk',
    callsign: 'BROKK',
    role: 'Silicon & RF',
    desc: 'Edge hardware & RF engineer for Ventuno Q 40 TOPS NPUs, MIMIR GPU enclaves, ESP32-S3 Sparks, Reticulum, Meshtastic, and Sub-GHz LoRa.',
    icon: 'bifrost://home/icons/bot-brokk.png',
    color: '#38bdf8',
    glow: 'rgba(56, 189, 248, 0.34)',
    soft: 'rgba(56, 189, 248, 0.16)',
    placeholder: 'Ask Brokk · Ventuno Q NPU, MIMIR GPU enclaves & Sub-GHz LoRa hardware...',
    tools: [
      { id: 'silicon_telemetry', label: '⚡ Silicon & Thermal' },
      { id: 'mesh_map_mcp', label: '🗺️ RF Map (Ghost-MCP)' },
      { id: 'rns_ping', label: '⚡ RNS Link Ping' },
    ],
    prompts: [
      ['✦ Multi-Ventuno & MIMIR scaling', 'Using our live silicon telemetry, outline how to scale from Ventuno Q 40 TOPS NPUs to MIMIR 32GB/128GB nodes plus Sub-GHz LoRa failover.'],
    ],
  },
};

function renderStarterPrompts() {
  const row = document.getElementById('prompts-row');
  if (!row) return;
  const code = latestSituation && latestSituation.code;
  if (code === 'relays_unreachable' || code === 'setup_needed' || code === 'offline_manual') {
    row.innerHTML = `
      <button type="button" class="prompt-chip" onclick="openInspector('guide')">🧭 How BIFROST works</button>
      <a class="prompt-chip" style="text-decoration:none;" href="bifrost://home/usb-vault">🔑 Open Offline USB Vault</a>
      <a class="prompt-chip" style="text-decoration:none;" href="ironpass://local-demo/dpp/battery-01">📜 Try Local Sandbox DPP</a>
      <button type="button" class="prompt-chip" onclick="openInspector('security')">🔑 Copy Device ID</button>
    `;
    return;
  }
  const ag = GHOST_AGENTS[activeAgent] || GHOST_AGENTS.bifrost;
  const toolBtns = (ag.tools || []).map(t =>
    `<button type="button" class="prompt-chip tool-chip mono" onclick="runGhostTool('${t.id}', '${ag.id}')"><span class="t-dot"></span>${escHtml(t.label)}</button>`
  ).join('');
  const promptBtns = (ag.prompts || []).map(([label, prompt]) =>
    `<button type="button" class="prompt-chip" onclick="askPreset(${JSON.stringify(prompt).replace(/"/g, '&quot;')})">${escHtml(label)}</button>`
  ).join('');
  row.innerHTML = toolBtns + promptBtns;
}

async function runGhostTool(toolId, agentId = activeAgent) {
  if (isBusy) return;
  if (agentId && agentId !== activeAgent) selectAgent(agentId, false);
  const ag = GHOST_AGENTS[activeAgent] || GHOST_AGENTS.bifrost;
  const thread = document.getElementById('chat-thread');
  enterChatMode();

  isBusy = true;
  const btn = document.getElementById('omni-submit');
  if (btn) { btn.disabled = true; btn.textContent = 'MCP...'; }

  const pending = document.createElement('div');
  pending.className = 'msg assistant';
  pending.innerHTML = `<div class="bubble" style="border-color:${ag.glow};"><span class="typing mono"><img src="${ag.icon}" style="width:20px;height:20px;border-radius:50%;border:1px solid ${ag.color};" /><span class="pulse" style="background:${ag.color};"></span>${escHtml(ag.callsign)} executing Zero-IP Ghost Tool <code>${escHtml(toolId)}</code> over encrypted Reticulum...</span></div>`;
  thread.appendChild(pending);
  scrollChatToBottom();

  try {
    const r = await fetch(`/api/ghost-tool?tool=${encodeURIComponent(toolId)}&_t=${Date.now()}`);
    const d = await r.json();
    pending.remove();
    if (!d.ok) {
      appendMessage('error', d.error || `Ghost Tool '${toolId}' failed.`);
      return;
    }
    const wrap = document.createElement('div');
    wrap.className = 'msg assistant';
    const bubble = document.createElement('div');
    bubble.className = 'bubble';
    bubble.style.borderColor = ag.glow;

    let inner = `
      <div class="msg-agent-head">
        <img src="${ag.icon}" alt="${escHtml(ag.callsign)}" style="border-color:${ag.color};" />
        <span class="msg-agent-callsign mono" style="color:${ag.color};">${escHtml(ag.callsign)}</span>
        <span class="mono" style="font-size:10px;color:var(--muted);">· ${escHtml(ag.role)}</span>
        <span class="msg-agent-tag mono">LIVE MCP · RETICULUM TOOL</span>
      </div>
      <div class="tool-card-title mono">${escHtml(d.title || toolId)}</div>
      <p>${escHtml(d.summary || '')}</p>
    `;

    if (Array.isArray(d.metrics) && d.metrics.length) {
      inner += `<div class="tool-metrics">` + d.metrics.map(m =>
        `<div class="tool-metric"><div class="tool-metric-lbl mono">${escHtml(m.label)}</div><div class="tool-metric-val mono ${escHtml(m.tone || '')}">${escHtml(m.value)}</div></div>`
      ).join('') + `</div>`;
    }

    if (d.image_data_url) {
      inner += `<div class="tool-snap-wrap"><img src="${d.image_data_url}" alt="0-Port Reticulum Camera Snapshot" /></div>`;
    }

    if (Array.isArray(d.peers) && d.peers.length) {
      inner += `<div class="tool-list">` + d.peers.slice(0, 8).map(p =>
        `<a class="tool-row mono" href="${escHtml(p.uri)}"><span>${p.active ? '🟢' : '🟡'} ${escHtml(p.alias)}</span><span style="color:#7dd3fc;">${escHtml((p.hash || '').slice(0, 12))}… →</span></a>`
      ).join('') + `</div>`;
    }

    if (Array.isArray(d.passports) && d.passports.length) {
      inner += `<div class="tool-list">` + d.passports.slice(0, 10).map(p =>
        `<a class="tool-row mono" href="${escHtml(p.uri)}"><span>📜 ${escHtml(p.name || p.id)} <span style="color:#759685;">(${escHtml(p.source)})</span></span><span style="color:#fcd34d;">${escHtml(p.badge || 'DPP')} →</span></a>`
      ).join('') + `</div>`;
    }

    if (d.code_output) {
      inner += `<pre><code>${escHtml(d.code_output)}</code></pre>`;
    }

    inner += `<div class="tool-actions">`;
    if (d.open_uri) {
      inner += `<a class="btn-sm mono" style="text-decoration:none;" href="${escHtml(d.open_uri)}">${escHtml(d.open_label || 'OPEN →')}</a>`;
    }
    if (d.analysis_prompt) {
      const qAttr = JSON.stringify(d.analysis_prompt).replace(/"/g, '&quot;');
      inner += `<button type="button" class="btn-sm holo mono" onclick="askPreset(${qAttr})">🧠 ASK ${escHtml(ag.callsign)} TO BRIEF</button>`;
    }
    inner += `</div>`;

    bubble.innerHTML = inner;
    wrap.appendChild(bubble);

    const prov = document.createElement('div');
    prov.className = 'provenance mono';
    const shortHash = d.dest_hash ? `${d.dest_hash.slice(0, 8)}…${d.dest_hash.slice(-4)}` : 'in-process';
    prov.innerHTML = `
      <span class="hi">⚡ MCP Tool: ${escHtml(toolId)}</span>
      <span>${d.latency_ms || 0} ms</span>
      ${d.wire_bytes ? `<span>${d.wire_bytes} B encrypted</span>` : ''}
      <span>RNS ${escHtml(shortHash)}</span>
      <span>0 Cloud Calls</span>
    `;
    wrap.appendChild(prov);
    thread.appendChild(wrap);
    scrollChatToBottom();
  } catch (err) {
    pending.remove();
    appendMessage('error', `Ghost Tool error: ${err}`);
  } finally {
    isBusy = false;
    if (btn) btn.disabled = false;
    updateOmniboxMode();
  }
}

async function runDynamicMcpTool(hash, toolName, agentId = activeAgent) {
  if (isBusy) return;
  if (agentId && agentId !== activeAgent) selectAgent(agentId, false);
  const ag = GHOST_AGENTS[activeAgent] || GHOST_AGENTS.bifrost;
  const thread = document.getElementById('chat-thread');
  enterChatMode();

  isBusy = true;
  const btn = document.getElementById('omni-submit');
  if (btn) { btn.disabled = true; btn.textContent = 'MCP...'; }

  const pending = document.createElement('div');
  pending.className = 'msg assistant';
  pending.innerHTML = `<div class="bubble" style="border-color:${ag.glow};"><span class="typing mono"><img src="${ag.icon}" style="width:20px;height:20px;border-radius:50%;border:1px solid ${ag.color};" /><span class="pulse" style="background:${ag.color};"></span>${escHtml(ag.callsign)} calling Ghost-MCP <code>${escHtml(toolName)}</code> over encrypted Reticulum...</span></div>`;
  thread.appendChild(pending);
  scrollChatToBottom();

  try {
    const r = await fetch(`/api/mcp/call?hash=${encodeURIComponent(hash)}&tool=${encodeURIComponent(toolName)}&_t=${Date.now()}`);
    const d = await r.json();
    pending.remove();
    if (!d.ok) {
      appendMessage('error', d.error || `Ghost-MCP '${toolName}' failed.`);
      return;
    }
    const wrap = document.createElement('div');
    wrap.className = 'msg assistant';
    const bubble = document.createElement('div');
    bubble.className = 'bubble';
    bubble.style.borderColor = ag.glow;
    let inner = `
      <div class="msg-agent-head">
        <img src="${ag.icon}" alt="${escHtml(ag.callsign)}" style="border-color:${ag.color};" />
        <span class="msg-agent-callsign mono" style="color:${ag.color};">${escHtml(ag.callsign)}</span>
        <span class="mono" style="font-size:10px;color:var(--muted);">· ${escHtml(ag.role)}</span>
        <span class="msg-agent-tag mono">GHOST-MCP · DYNAMIC APP SKILL</span>
      </div>
      <div class="tool-card-title mono">${escHtml(d.title || toolName)}</div>
      <p>${escHtml(d.summary || '')}</p>
    `;
    if (d.code_output) {
      inner += `<pre><code>${escHtml(d.code_output)}</code></pre>`;
    }
    inner += `<div class="tool-actions">`;
    if (d.open_uri) {
      inner += `<a class="btn-sm mono" style="text-decoration:none;" href="${escHtml(d.open_uri)}">${escHtml(d.open_label || 'OPEN APP →')}</a>`;
    }
    if (d.analysis_prompt) {
      const qAttr = JSON.stringify(d.analysis_prompt).replace(/"/g, '&quot;');
      inner += `<button type="button" class="btn-sm holo mono" onclick="askPreset(${qAttr})">🧠 ASK ${escHtml(ag.callsign)} TO BRIEF</button>`;
    }
    inner += `</div>`;
    bubble.innerHTML = inner;
    wrap.appendChild(bubble);
    const prov = document.createElement('div');
    prov.className = 'provenance mono';
    prov.innerHTML = `
      <span class="hi">🔌 Ghost-MCP: ${escHtml(toolName)}</span>
      <span>${d.latency_ms || 0} ms</span>
      <span>${d.wire_bytes || 0} B encrypted</span>
      <span>0 Cloud Calls</span>
    `;
    wrap.appendChild(prov);
    thread.appendChild(wrap);
    scrollChatToBottom();
  } catch (err) {
    pending.remove();
    appendMessage('error', `Ghost-MCP error: ${err}`);
  } finally {
    isBusy = false;
    if (btn) btn.disabled = false;
    updateOmniboxMode();
  }
}

function selectAgent(id, focusInput = true) {
  if (!GHOST_AGENTS[id]) return;
  activeAgent = id;
  const ag = GHOST_AGENTS[id];
  const stage = document.getElementById('stage');
  if (stage) {
    stage.style.setProperty('--agent-color', ag.color);
    stage.style.setProperty('--agent-glow', ag.glow);
    stage.style.setProperty('--agent-soft', ag.soft);
  }
  document.querySelectorAll('#rail-bots .rail-orb').forEach(b => {
    b.classList.toggle('active', b.getAttribute('data-agent') === id);
  });
  const aImg = document.getElementById('active-agent-img');
  const aLbl = document.getElementById('active-agent-lbl');
  if (aImg) aImg.src = ag.icon;
  if (aLbl) aLbl.textContent = ag.callsign;
  const inp = document.getElementById('omni-input');
  if (inp) {
    inp.placeholder = ag.placeholder;
    if (focusInput) inp.focus();
  }
  renderStarterPrompts();
  updateOmniboxMode();
}

function botHandleFor(agentId) {
  if (agentId === 's3c') return '@s3-c';
  if (agentId === 'andvari') return '@andvari';
  if (agentId === 'brokk') return '@brokk';
  return '@bifrost';
}

function tagBotInOmnibox(agentId) {
  const inp = document.getElementById('omni-input');
  if (!inp) return;
  if (agentId === 'bifrost') {
    selectAgent('bifrost', true);
    closeFlyout();
    return;
  }
  const tag = botHandleFor(agentId);
  const val = inp.value || '';
  const hasTag = new RegExp(`(^|\\s)${tag.replace('-', '\\-')}(\\b|\\s|$)`, 'i').test(val);
  if (!hasTag) {
    const start = typeof inp.selectionStart === 'number' ? inp.selectionStart : val.length;
    const end = typeof inp.selectionEnd === 'number' ? inp.selectionEnd : val.length;
    const before = val.slice(0, start);
    const after = val.slice(end);
    const leadSpace = before.length > 0 && !/\s$/.test(before) ? ' ' : '';
    const trailSpace = after.length > 0 && !/^\s/.test(after) ? ' ' : ' ';
    const insert = `${leadSpace}${tag}${trailSpace}`;
    inp.value = before + insert + after;
    const caret = before.length + insert.length;
    inp.focus();
    try { inp.setSelectionRange(caret, caret); } catch (_) {}
  } else {
    inp.focus();
  }
  // Keep BIFROST as coordinator so tagging 1 or multiple bots directs them cleanly via Ghost-MCP
  if (activeAgent !== 'bifrost') {
    selectAgent('bifrost', false);
  }
  updateOmniboxMode();
  closeFlyout();
}

function detectMentionAgent(raw) {
  const v = (raw || '').trim().toLowerCase();
  // Only auto-switch when user explicitly starts a single-bot command and no other bots are mentioned
  const mentions = [];
  if (/(^|\s)@s3-?c(\b|$)/.test(v)) mentions.push('s3c');
  if (/(^|\s)@andvari(\b|$)/.test(v)) mentions.push('andvari');
  if (/(^|\s)@brokk(\b|$)/.test(v)) mentions.push('brokk');
  if (mentions.length > 1) return 'bifrost';
  if (v.startsWith('@bifrost') || v.startsWith('@heimdal')) return 'bifrost';
  return null;
}

async function copyTextSafe(text) {
  if (!text) return false;
  let copied = false;
  // 1. Synchronous WebKit/GTK execCommand FIRST (must stay inside user click gesture!)
  try {
    const ta = document.createElement('textarea');
    ta.value = text;
    ta.style.position = 'fixed';
    ta.style.top = '0';
    ta.style.left = '0';
    ta.style.opacity = '0.01';
    document.body.appendChild(ta);
    ta.focus();
    ta.select();
    ta.setSelectionRange(0, text.length);
    copied = Boolean(document.execCommand('copy'));
    ta.remove();
  } catch (_) {}
  // 2. Native Rust OS clipboard via IPC (pbcopy on macOS, wl-copy/xclip on Linux)
  try {
    if (window.ipc && window.ipc.postMessage) {
      window.ipc.postMessage(JSON.stringify({ cmd: 'copy_text', text }));
    }
  } catch (_) {}
  try {
    const r = await fetch(`/api/copy?text=${encodeURIComponent(text)}&_t=${Date.now()}`);
    const d = await r.json();
    if (d && d.ok) copied = true;
  } catch (_) {}
  // 3. Standard Clipboard API fallback
  if (!copied) {
    try {
      if (navigator.clipboard && navigator.clipboard.writeText) {
        await navigator.clipboard.writeText(text);
        copied = true;
      }
    } catch (_) {}
  }
  return copied;
}

async function copyMyClientId() {
  if (!myClientId) return;
  const el = document.getElementById('my-client-id');
  const secEl = document.getElementById('sec-client-id');
  if (el && el.select && document.getElementById('contacts-backdrop').classList.contains('open')) { el.focus(); el.select(); }
  else if (secEl && secEl.select) { secEl.focus(); secEl.select(); }
  const ok = await copyTextSafe(myClientId);
  ['copy-cid-btn', 'sec-copy-cid-btn'].forEach(id => {
    const btn = document.getElementById(id);
    if (btn) {
      btn.textContent = ok ? '✓ COPIED!' : '📋 SELECTED';
      setTimeout(() => { btn.textContent = '📋 COPY ID'; }, 2000);
    }
  });
  const m = document.getElementById('cb-msg');
  if (m) {
    m.style.color = 'var(--lime)';
    m.textContent = ok ? `Copied Ed25519 Device ID: ${myClientId}` : `Selected — press Ctrl+C / Cmd+C: ${myClientId}`;
  }
}

function findContactByPetname(raw) {
  const key = (raw || '').trim().toLowerCase().replace(/^@/, '');
  return savedContacts.find(c => c.petname === key) || null;
}

function findContactByHash(hash) {
  const h = (hash || '').trim().toLowerCase();
  return savedContacts.find(c => c.hash === h) || null;
}

function detectGhostUri(raw) {
  const v = (raw || '').trim();
  if (!v) return null;
  if (/^bifrost-pair:\/\//i.test(v)) {
    return v;
  }
  if (/^bifrost-card:\/\//i.test(v)) {
    return v;
  }
  const hybrid = v.match(/#ip=([^\s]+)/i);
  if (hybrid && hybrid[1]) {
    return 'ironpass://' + hybrid[1].replace(/^\/+/, '');
  }
  if (/^(bifrost|citadel|ironpass):\/\//i.test(v)) {
    return v;
  }
  // Bare 128-bit Reticulum destination hash (optionally followed by /path)
  if (/^[0-9a-f]{32}(\/.*)?$/i.test(v)) {
    return 'bifrost://' + (v.includes('/') ? v : v + '/');
  }
  // Bare local petname from Contact Book (e.g. "forge" or "@huginn" or "forge/dpp/drone-01")
  const [head, ...rest] = v.split('/');
  const matched = findContactByPetname(head);
  if (matched) {
    const scheme = matched.scheme || 'bifrost';
    const sub = rest.length ? '/' + rest.join('/') : (matched.path || '/');
    return `${scheme}://${matched.petname}${sub}`;
  }
  return null;
}

function updateOmniboxMode() {
  const input = document.getElementById('omni-input');
  const form = document.getElementById('omnibox-form');
  const icon = document.getElementById('omni-icon');
  const btn = document.getElementById('omni-submit');
  const mentioned = detectMentionAgent(input.value);
  if (mentioned && mentioned !== activeAgent) {
    selectAgent(mentioned, false);
  }
  const ag = GHOST_AGENTS[activeAgent] || GHOST_AGENTS.bifrost;
  const detected = detectGhostUri(input.value);
  const isPair = Boolean(detected && /^bifrost-pair:\/\//i.test(detected));
  const isCard = Boolean(detected && /^bifrost-card:\/\//i.test(detected));
  const isUri = Boolean(detected);
  form.classList.toggle('mode-uri', isUri);
  icon.textContent = isPair ? '⚡' : (isCard ? '★' : (isUri ? '🔒' : '✦'));
  if (!isBusy) {
    btn.textContent = isPair ? 'PAIR REALM →' : (isCard ? 'SAVE NODE →' : (isUri ? 'OPEN URI →' : `${ag.callsign} ↵`));
  }
}

function toggleThinking() {
  enableThinking = !enableThinking;
  const btn = document.getElementById('think-toggle');
  btn.textContent = enableThinking ? '🧠 THINK: ON' : '🧠 THINK: OFF';
  btn.classList.toggle('active', enableThinking);
}

function escHtml(s) {
  return String(s || '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;');
}

function renderMarkdownLite(text) {
  const escaped = escHtml(text);
  // Extract fenced code blocks first
  const blocks = [];
  let work = escaped.replace(/```([a-zA-Z0-9_-]*)\n([\s\S]*?)```/g, (_, _lang, code) => {
    const idx = blocks.length;
    blocks.push(`<pre><code>${code.trimEnd()}</code></pre>`);
    return `\u0000BLOCK${idx}\u0000`;
  });
  // Inline code & bold
  work = work
    .replace(/`([^`\n]+)`/g, '<code>$1</code>')
    .replace(/\*\*([^*\n]+)\*\*/g, '<strong>$1</strong>');

  const lines = work.split('\n');
  let html = '';
  let inList = false;
  for (const line of lines) {
    const trimmed = line.trim();
    if (/^[-*•]\s+/.test(trimmed)) {
      if (!inList) { html += '<ul>'; inList = true; }
      html += `<li>${trimmed.replace(/^[-*•]\s+/, '')}</li>`;
    } else {
      if (inList) { html += '</ul>'; inList = false; }
      if (trimmed) html += `<p>${line}</p>`;
    }
  }
  if (inList) html += '</ul>';
  html = html.replace(/\u0000BLOCK(\d+)\u0000/g, (_, i) => blocks[Number(i)] || '');
  return html || '<p></p>';
}

function appendMessage(role, content, meta = null) {
  const thread = document.getElementById('chat-thread');
  enterChatMode();

  const wrap = document.createElement('div');
  wrap.className = `msg ${role}`;

  const bubble = document.createElement('div');
  bubble.className = 'bubble';

  if (role === 'assistant') {
    const ag = GHOST_AGENTS[(meta && meta.agent) || activeAgent] || GHOST_AGENTS.bifrost;
    bubble.style.borderColor = ag.glow;
    bubble.innerHTML += `
      <div class="msg-agent-head">
        <img src="${ag.icon}" alt="${escHtml(ag.callsign)}" style="border-color:${ag.color};" />
        <span class="msg-agent-callsign mono" style="color:${ag.color};">${escHtml(ag.callsign)}</span>
        <span class="mono" style="font-size:10px;color:var(--muted);">· ${escHtml(ag.role)}</span>
        <span class="msg-agent-tag mono">GHOST-CLEARED · LOCAL SILICON</span>
      </div>`;
  }
  if (role === 'assistant' && meta && meta.thinking) {
    bubble.innerHTML += `<details class="think-box"><summary class="mono">🧠 Ventuno Q Reasoning Trace</summary><pre class="mono">${escHtml(meta.thinking)}</pre></details>`;
  }
  bubble.innerHTML += role === 'user' ? escHtml(content) : renderMarkdownLite(content);
  wrap.appendChild(bubble);

  if (role === 'assistant' && meta) {
    const prov = document.createElement('div');
    prov.className = 'provenance mono';
    const shortHash = (meta.dest_hash || llmHash).slice(0, 8) + '…' + (meta.dest_hash || llmHash).slice(-4);
    const tps = meta.tok_per_sec ? `<span>${meta.tok_per_sec} tok/s</span>` : '';
    const sec = meta.latency_ms ? `<span>${(meta.latency_ms / 1000).toFixed(2)}s</span>` : '';
    const delNames = Array.isArray(meta.delegated) && meta.delegated.length
      ? meta.delegated.map(id => (GHOST_AGENTS[id] ? GHOST_AGENTS[id].callsign : id.toUpperCase())).join(' · ')
      : '';
    const delChip = delNames
      ? `<span style="color:#7dd3fc;border-color:rgba(56,189,248,0.42);background:rgba(56,189,248,0.10);">⚡ Ghost-MCP Team: ${escHtml(delNames)}</span>`
      : '';
    const kbSources = Array.isArray(meta.knowledge_sources) && meta.knowledge_sources.length
      ? `<span style="color:#bef264;border-color:rgba(132,204,22,0.45);background:rgba(132,204,22,0.10);">📚 Vault: ${escHtml(meta.knowledge_sources.join(' · '))}</span>`
      : '';
    const brainLabel = meta.brain_callsign ? `${meta.brain_callsign} · ` : '';
    const failChip = meta.failover ? `<span style="color:#fcd34d;border-color:rgba(245,158,11,0.4);">↻ Failover</span>` : '';
    prov.innerHTML = `
      <span class="hi">⚡ ${escHtml(brainLabel)}${escHtml(meta.model || llmModel)}</span>
      ${failChip}
      ${delChip}
      ${kbSources}
      ${tps}
      ${sec}
      <span>${meta.wire_bytes || 0} B encrypted · ${meta.chunks_cht2 || 0} CHT2</span>
      <span>RNS ${shortHash}</span>
      <span>0 Cloud Calls</span>
    `;
    wrap.appendChild(prov);
  }

  thread.appendChild(wrap);
  scrollChatToBottom();
  return wrap;
}

function appendGuidanceReply(d) {
  const thread = document.getElementById('chat-thread');
  enterChatMode();

  const ag = GHOST_AGENTS[activeAgent] || GHOST_AGENTS.bifrost;
  const reason = (d && d.reason) || (latestSituation && latestSituation.code) || 'mesh_no_ai';
  const rHealth = (d && Array.isArray(d.relay_health) && d.relay_health.length) ? d.relay_health : (latestRelayHealth || []);

  let headline = 'Local Sovereign AI is currently unreachable';
  let bodyHtml = escHtml((d && d.error) || 'No local Sovereign AI peer is online on your mesh right now.');
  let actionsHtml = '';

  if (reason === 'offline_manual') {
    headline = 'BIFROST is in Offline / Air-Gap Mode';
    bodyHtml = 'Remote relays and Port-443 Travel Bridges are paused so zero packets leave this device. Your <strong>USB Vault</strong>, <strong>Ghost Map</strong>, <strong>QR Tags</strong>, and <strong>Local Sandbox DPP</strong> are ready right now.';
    actionsHtml = `
      <button type="button" class="sit-btn primary" onclick="toggleOfflineMode(false)">📡 Go Online &amp; Reconnect</button>
      <a class="sit-btn amber" href="bifrost://home/usb-vault">🔑 Open USB Vault</a>
      <a class="sit-btn holo" href="ironpass://local-demo/dpp/battery-01">📜 Local Sandbox DPP</a>
    `;
  } else if (reason === 'ai_auth_required') {
    const keyInputId = 'chat-llm-key-' + Date.now();
    const keyMsgId = 'chat-llm-msg-' + Date.now();
    headline = 'Your Local AI is online — enter its API Key to chat';
    bodyHtml = `Your message reached <strong>${escHtml(llmModel)}</strong> over encrypted Reticulum, and the server asked for its Bearer API key. Paste it once below — it is saved safely to <code>~/.config/bifrost/llm_api_key</code> (<code>chmod 600</code>) and applied immediately with no restart.`;
    actionsHtml = `
      <form onsubmit="event.preventDefault(); saveLlmKeyFromChat('${keyInputId}', '${keyMsgId}');" style="display:flex;gap:8px;width:100%;flex-wrap:wrap;align-items:center;">
        <input id="${keyInputId}" type="password" class="mono" placeholder="Paste your local AI API key..." style="flex:1;min-width:220px;background:rgba(2,8,5,0.92);border:1px solid rgba(132,204,22,0.45);color:#fff;border-radius:999px;padding:8px 14px;font-size:12px;outline:none;" />
        <button type="submit" class="sit-btn primary">🔑 Save Key &amp; Retry</button>
      </form>
      <div id="${keyMsgId}" class="mono" style="width:100%;font-size:11px;color:var(--muted);"></div>
    `;
  } else if (reason === 'setup_needed') {
    headline = 'Connect a Relay first to reach your local AI';
    bodyHtml = 'This Mac has no Reticulum relays saved yet. Pair it with an existing BIFROST device (1-QR setup) or add your relay address in Deep View.';
    actionsHtml = `
      <button type="button" class="sit-btn primary" onclick="openContacts()">⚡ Pair with QR / Link</button>
      <button type="button" class="sit-btn holo" onclick="focusAddRelay()">＋ Add Relay</button>
      <button type="button" class="sit-btn" onclick="openInspector('guide')">🧭 How BIFROST Works</button>
    `;
  } else if (reason === 'relays_unreachable') {
    const standbyBridge = (latestBridges || []).find(b => b.state !== 'connected' && b.state !== 'connected_external');
    headline = "I can't reach your Ventuno Q / MIMIR AI from this network";
    bodyHtml = "None of your saved Reticulum relays responded — in-flight, hotel, or restricted Wi-Fi often blocks relay ports (like <code>14290</code>), and local lab relays only work on your lab Wi-Fi. Use your <strong>Port-443 Travel Bridge</strong> or offline tools below.";
    actionsHtml = `
      ${standbyBridge
        ? `<button type="button" class="sit-btn primary" onclick="startTravelBridge('${escHtml(standbyBridge.id)}')">✈️ Connect ${escHtml(standbyBridge.label)}</button>`
        : `<button type="button" class="sit-btn primary" onclick="focusAddBridge()">✈️ Set Up Travel Bridge (443)</button>`}
      <button type="button" class="sit-btn holo" onclick="reprobeRelays()">↻ Re-test Relays</button>
      <a class="sit-btn amber" href="bifrost://home/usb-vault">🔑 Open Offline USB Vault</a>
    `;
  } else if (reason === 'relay_listening') {
    headline = 'Relay is connected — waiting for your AI node to announce';
    bodyHtml = 'Your Reticulum relay responded, but no Ghost nodes have announced yet. Wait ~5–10 seconds and try again, or inspect your Lock 1 (IFAC) / Lock 2 (Device ID) settings.';
    actionsHtml = `
      <button type="button" class="sit-btn primary" onclick="reprobeRelays()">↻ Re-check Mesh</button>
      <button type="button" class="sit-btn holo" onclick="openInspector('security')">🔐 Check Security &amp; Locks</button>
      <button type="button" class="sit-btn" onclick="openInspector('nodes')">📡 Inspect Nodes</button>
    `;
  } else {
    headline = 'Your Mesh is online, but no local AI peer is active';
    bodyHtml = 'Your Ghost Apps in the dock below are reachable over Reticulum, but no local AI server (Ventuno Q NPU or MIMIR) is currently announcing on this mesh.';
    actionsHtml = `
      <button type="button" class="sit-btn primary" onclick="openInspector('nodes')">📡 Browse Live Nodes</button>
      <button type="button" class="sit-btn holo" onclick="openInspector('overview')">🧭 Open Deep View</button>
    `;
  }

  let relayRowsHtml = '';
  if (rHealth.length && (reason === 'relays_unreachable' || reason === 'relay_listening')) {
    relayRowsHtml = `<div class="sit-relays" style="margin:10px 0;">` + rHealth.map(rh => `
      <div class="sit-relay-row">
        <span class="sit-relay-left mono">
          <span class="sit-dot ${rh.reachable ? 'ok' : 'fail'}"></span>
          <span>${escHtml(rh.addr)}</span>
          <span class="sit-scope">${rh.scope === 'lan' ? 'LOCAL LAN' : 'REMOTE'}</span>
        </span>
        <span class="sit-relay-reason">${escHtml(rh.detail || rh.status)}</span>
      </div>
    `).join('') + `</div>`;
  }

  const techNote = (d && d.technical) || (d && d.error) || '';
  const techBlock = techNote
    ? `<details class="guide-tech-details mono"><summary>Technical Details</summary><div style="margin-top:6px;line-height:1.5;">${escHtml(techNote)}</div></details>`
    : '';

  const wrap = document.createElement('div');
  wrap.className = 'msg assistant guide';
  wrap.innerHTML = `
    <div class="bubble">
      <div class="msg-agent-head">
        <img src="${ag.icon}" alt="${escHtml(ag.callsign)}" style="border-color:${ag.color};" />
        <span class="msg-agent-callsign mono" style="color:${ag.color};">${escHtml(ag.callsign)}</span>
        <span class="mono" style="font-size:10px;color:var(--muted);">· Situation Guide</span>
        <span class="msg-agent-tag mono" style="border-color:rgba(245,158,11,0.42);color:#fde68a;background:rgba(245,158,11,0.12);">LOCAL DIAGNOSTIC</span>
      </div>
      <div style="font-size:15px;font-weight:800;color:#fff;margin-bottom:6px;">${escHtml(headline)}</div>
      <p style="font-size:13.5px;color:#cfe4d7;line-height:1.55;">${bodyHtml}</p>
      ${relayRowsHtml}
      <div class="sit-actions" style="margin-top:10px;">${actionsHtml}</div>
      ${techBlock}
    </div>
  `;
  thread.appendChild(wrap);
  scrollChatToBottom();
}
function resetChat() {
  conversation.length = 0;
  document.getElementById('chat-thread').innerHTML = '';
  document.getElementById('stage').classList.remove('chat-active');
  document.body.classList.remove('chat-mode');
  const input = document.getElementById('omni-input');
  input.value = '';
  updateOmniboxMode();
  input.focus();
}

function askPreset(text) {
  const input = document.getElementById('omni-input');
  input.value = text;
  updateOmniboxMode();
  handleOmnibox(new Event('submit'));
}

async function handleOmnibox(e) {
  if (e && e.preventDefault) e.preventDefault();
  const input = document.getElementById('omni-input');
  const raw = input.value.trim();
  if (!raw || isBusy) return;

  // Route Zero-IP URIs, Pair Bundles, or Invite Cards directly
  const uri = detectGhostUri(raw);
  if (uri && /^bifrost-pair:\/\//i.test(uri)) {
    input.value = '';
    updateOmniboxMode();
    openContacts();
    importPairLink(uri);
    return;
  }
  if (uri && uri.startsWith('bifrost-card://')) {
    input.value = '';
    updateOmniboxMode();
    openContacts();
    const det = document.getElementById('manual-node-details');
    if (det) det.open = true;
    document.getElementById('cb-card').value = uri;
    parseInviteCardInput();
    return;
  }
  if (uri) {
    if (window.__bifrostShowTransit) window.__bifrostShowTransit(uri);
    window.location.href = uri;
    return;
  }

  // Otherwise: talk to our Sovereign AI LLM on Ventuno Q over Reticulum
  lastUserPrompt = raw;
  input.value = '';
  updateOmniboxMode();
  appendMessage('user', raw);
  conversation.push({ role: 'user', content: raw });

  isBusy = true;
  const btn = document.getElementById('omni-submit');
  btn.disabled = true;
  btn.textContent = 'NPU...';

  const thread = document.getElementById('chat-thread');
  enterChatMode();

  const ag = GHOST_AGENTS[activeAgent] || GHOST_AGENTS.bifrost;
  const pending = document.createElement('div');
  pending.className = 'msg assistant';
  pending.innerHTML = `<div class="bubble" style="border-color:${ag.glow};"><span class="typing mono"><img src="${ag.icon}" style="width:20px;height:20px;border-radius:50%;border:1px solid ${ag.color};" /><span class="pulse" style="background:${ag.color};"></span>Contacting ${escHtml(ag.callsign)} over encrypted Reticulum → Ventuno Q 40 TOPS NPU (${escHtml(llmModel)})...</span></div>`;
  thread.appendChild(pending);
  scrollChatToBottom();

  try {
    const bodyStr = JSON.stringify({
      agent: activeAgent,
      model: llmModel,
      enable_thinking: enableThinking,
      messages: conversation.slice(-12),
    });
    const encoded = encodeURIComponent(bodyStr);
    const r = encoded.length <= 6000
      ? await fetch(`/api/ai-chat?payload=${encoded}&_t=${Date.now()}`)
      : await fetch('/api/ai-chat', {
          method: 'POST',
          headers: { 'Content-Type': 'text/plain;charset=UTF-8' },
          body: bodyStr,
        });
    const d = await r.json();
    pending.remove();
    if (!d.ok) {
      if (d.reason || (d.error && d.error.includes('Sovereign AI'))) {
        appendGuidanceReply(d);
      } else {
        appendMessage('error', d.error || 'Unknown error from local AI peer.');
      }
    } else {
      conversation.push({ role: 'assistant', content: d.reply || '' });
      appendMessage('assistant', d.reply || '(empty response)', d);
    }
  } catch (err) {
    pending.remove();
    appendMessage('error', `Reticulum transport error: ${err}`);
  } finally {
    isBusy = false;
    btn.disabled = false;
    updateOmniboxMode();
    input.focus();
  }
}

function openZen() { document.getElementById('zen-backdrop').classList.add('open'); }
function closeZen() { document.getElementById('zen-backdrop').classList.remove('open'); }

window.__usbFiles = [];
window.__usbFolder = 'ALL';
function setUsbFolder(folder) {
  window.__usbFolder = folder || 'ALL';
  renderUsbFiles();
}
function usbFileKind(name) {
  const n = (name || '').toLowerCase();
  if (n.endsWith('.glb') || n.endsWith('.obj') || n.endsWith('.gltf')) return { tag: '3D', col: '#38bdf8' };
  if (n.endsWith('.jpg') || n.endsWith('.jpeg') || n.endsWith('.png') || n.endsWith('.webp') || n.endsWith('.svg')) return { tag: 'IMG', col: '#a3e635' };
  if (n.endsWith('.json')) return { tag: 'DPP', col: '#fcd34d' };
  if (n.endsWith('.pdf') || n.endsWith('.md') || n.endsWith('.txt')) return { tag: 'DOC', col: '#c084fc' };
  return { tag: 'FILE', col: '#94a3b8' };
}
function renderUsbFiles() {
  const files = window.__usbFiles || [];
  const tabsEl = document.getElementById('usb-folder-tabs');
  const fl = document.getElementById('usb-files-list');
  const q = ((document.getElementById('usb-search-input') || {}).value || '').trim().toLowerCase();
  const sortMode = ((document.getElementById('usb-sort-select') || {}).value || 'newest');
  const folderCounts = {};
  files.forEach(f => {
    const fd = f.folder || 'General';
    folderCounts[fd] = (folderCounts[fd] || 0) + 1;
  });
  const folders = Object.keys(folderCounts).sort();
  if (tabsEl) {
    const pill = (key, label, cnt) => {
      const act = window.__usbFolder === key;
      const st = act
        ? 'background:rgba(16,185,129,0.2);border-color:#10b981;color:#ecfdf5;'
        : 'background:rgba(2,8,5,0.85);border-color:rgba(148,198,168,0.25);color:#94a3b8;';
      return `<button type="button" class="mono" onclick="setUsbFolder('${escHtml(key)}')" style="font-size:10px;font-weight:800;padding:3px 8px;border-radius:999px;border:1px solid;cursor:pointer;${st}">${escHtml(label)} (${cnt})</button>`;
    };
    tabsEl.innerHTML = pill('ALL', 'ALL', files.length) + folders.map(fd => pill(fd, '📁 ' + fd, folderCounts[fd])).join('');
  }
  let filtered = files.filter(f => {
    const fd = f.folder || 'General';
    if (window.__usbFolder !== 'ALL' && fd !== window.__usbFolder) return false;
    if (q && !(f.filename || '').toLowerCase().includes(q) && !fd.toLowerCase().includes(q)) return false;
    return true;
  });
  filtered.sort((a, b) => {
    if (sortMode === 'name') return (a.filename || '').localeCompare(b.filename || '');
    if (sortMode === 'size') return (b.size_bytes || 0) - (a.size_bytes || 0);
    if (sortMode === 'type') return usbFileKind(a.filename).tag.localeCompare(usbFileKind(b.filename).tag);
    return (b.created_at || 0) - (a.created_at || 0);
  });
  if (fl) {
    fl.innerHTML = filtered.length
      ? filtered.map(f => {
          const k = usbFileKind(f.filename);
          const fd = f.folder || 'General';
          return `
            <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;padding:8px;border-radius:8px;background:rgba(2,8,5,0.88);border:1px solid rgba(16,185,129,0.28);">
              <div style="min-width:0;">
                <div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap;">
                  <span class="mono" style="font-size:9px;font-weight:800;padding:1px 5px;border-radius:4px;border:1px solid ${k.col};color:${k.col};">${k.tag}</span>
                  <span class="mono" style="font-size:11.5px;font-weight:800;color:#fff;word-break:break-all;">${escHtml(f.filename)}</span>
                </div>
                <div class="mono" style="font-size:9.5px;color:var(--muted);">📁 ${escHtml(fd)} · ${(f.size_bytes/1024).toFixed(1)} KB · sha256:${escHtml(f.sha256_short)}</div>
              </div>
              <div style="display:flex;gap:5px;flex-shrink:0;">
                <button type="button" class="btn-sm mono" onclick="viewUsbFile('${escHtml(f.ipf1_name)}', '${escHtml(f.filename)}')">👁 VIEW</button>
                <button type="button" class="btn-sm holo mono" onclick="saveUsbFile('${escHtml(f.ipf1_name)}')">⬇ SAVE</button>
                <button type="button" class="btn-sm amber mono" onclick="deleteUsbFile('${escHtml(f.ipf1_name)}')">🗑</button>
              </div>
            </div>
          `;
        }).join('')
      : '<div class="mono" style="font-size:11px;color:var(--muted);">No matching encrypted files in this folder/search.</div>';
  }
}
function openUsbVault() {
  document.getElementById('usb-backdrop').classList.add('open');
  refreshUsbVault();
}
function closeUsbVault() {
  document.getElementById('usb-backdrop').classList.remove('open');
}
async function refreshUsbVault() {
  try {
    const r = await fetch(`/api/usb/status?_t=${Date.now()}`);
    const d = await r.json();
    const sel = document.getElementById('usb-drive-select');
    const devs = d.detected || [];
    if (sel) {
      sel.innerHTML = devs.length
        ? devs.map(x => `<option value="${escHtml(x.vault_path)}">🔑 ${escHtml(x.mount_name)} (${escHtml(x.vault_path)})</option>`).join('')
        : '<option value="">No USB with vault.ironpass detected — plug in stick &amp; click SCAN USB</option>';
    }
    const btn = document.getElementById('usb-key-btn');
    const ubox = document.getElementById('usb-unlock-box');
    const abox = document.getElementById('usb-active-box');
    const dcard = document.getElementById('usb-drive-card');
    const ovUsb = document.getElementById('ov-usb');
    if (d.unlocked) {
      if (btn) { btn.style.display = 'inline-flex'; btn.textContent = `🟢 ${d.label || 'USB Key'} · Unlocked`; btn.style.borderColor = '#10b981'; btn.style.color = '#6ee7b7'; }
      if (ovUsb) { ovUsb.textContent = `${d.label || 'Unlocked'} (${(d.files || []).length} files)`; ovUsb.style.color = '#6ee7b7'; }
      if (ubox) ubox.style.display = 'none';
      if (abox) abox.style.display = 'flex';
      if (dcard) dcard.style.display = 'flex';
      const scard = document.getElementById('usb-sess-card');
      if (scard) scard.style.display = 'flex';
      const who = document.getElementById('usb-who-badge');
      const what = document.getElementById('usb-what-badge');
      const pk = document.getElementById('usb-pubkey-box');
      if (who) who.textContent = `WHO: ${d.label || '—'} (${d.site || '—'})`;
      if (what) what.textContent = `WHAT: ${d.role_id || '—'} · ${d.espr_tier || '—'}${d.tier2_physics ? ' · ⚡PHYSICS' : ''}`;
      if (pk) pk.textContent = `Ed25519: ${d.human_pub || '—'}`;
      window.__usbFiles = d.files || [];
      renderUsbFiles();
    } else {
      if (btn) {
        if (devs.length) {
          btn.style.display = 'inline-flex';
          btn.textContent = `🔑 USB Key (${devs.length})`;
          btn.style.borderColor = 'rgba(245,158,11,0.55)';
          btn.style.color = '#fcd34d';
        } else {
          btn.style.display = 'none';
        }
      }
      if (ovUsb) {
        ovUsb.textContent = devs.length ? `${devs.length} detected (locked)` : 'Not inserted';
        ovUsb.style.color = devs.length ? '#fcd34d' : '#94a3b8';
      }
      if (ubox) ubox.style.display = 'flex';
      if (abox) abox.style.display = 'none';
      if (dcard) dcard.style.display = 'none';
      const scard = document.getElementById('usb-sess-card');
      if (scard) scard.style.display = 'none';
    }
  } catch (e) {}
}
async function unlockUsbVault() {
  const vp = document.getElementById('usb-drive-select').value;
  const passEl = document.getElementById('usb-pass-input');
  const msg = document.getElementById('usb-msg');
  if (!vp) { if (msg) msg.textContent = 'No USB stick with vault.ironpass selected.'; return; }
  if (msg) msg.textContent = 'Deriving Argon2id key in RAM...';
  const r = await fetch('/api/usb/unlock', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ vault_path: vp, passphrase: passEl.value }) });
  const d = await r.json();
  passEl.value = '';
  if (!d.ok) { if (msg) { msg.style.color = '#fca5a5'; msg.textContent = d.error || 'Unlock failed'; } return; }
  if (msg) { msg.style.color = '#6ee7b7'; msg.textContent = 'Unlocked in RAM!'; }
  refreshUsbVault();
}
async function lockUsbVault() {
  await fetch('/api/usb/lock');
  refreshUsbVault();
}
async function uploadToUsbDrive(file) {
  if (!file) return;
  const msg = document.getElementById('usb-drive-msg');
  if (msg) msg.textContent = `Encrypting ${file.name} (AES-256-GCM)...`;
  const buf = await file.arrayBuffer();
  const bytes = new Uint8Array(buf);
  let bin = '';
  for (let i = 0; i < bytes.length; i += 0x8000) {
    bin += String.fromCharCode.apply(null, bytes.subarray(i, i + 0x8000));
  }
  const b64 = btoa(bin);
  const folder = ((document.getElementById('usb-upload-folder') || {}).value || 'General');
  const r = await fetch('/api/usb/put', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ folder, filename: file.name, data_b64: b64 }) });
  const d = await r.json();
  if (msg) msg.textContent = d.ok ? `Encrypted ${file.name} -> ${d.file.ipf1_name}` : (d.error || 'Encrypt failed');
  refreshUsbVault();
}
function viewUsbFile(ipf1, filename) {
  const modal = document.getElementById('usb-preview-modal');
  const title = document.getElementById('usb-preview-title');
  const body = document.getElementById('usb-preview-body');
  const saveBtn = document.getElementById('usb-preview-save');
  if (title) title.textContent = `👁 RAM PREVIEW · ${filename}`;
  if (saveBtn) saveBtn.onclick = () => saveUsbFile(ipf1);
  const url = `/api/usb/get?name=${encodeURIComponent(ipf1)}`;
  const lower = (filename || '').toLowerCase();
  const isImg = ['.jpg', '.jpeg', '.png', '.webp', '.gif', '.svg'].some(e => lower.endsWith(e));
  if (body) {
    body.innerHTML = isImg
      ? `<img src="${url}" alt="${escHtml(filename)}" style="max-width:100%;max-height:74vh;border-radius:8px;object-fit:contain;" />`
      : `<iframe src="${url}" style="width:100%;height:74vh;border:none;border-radius:8px;background:#020805;"></iframe>`;
  }
  if (modal) modal.classList.add('open');
}
function closeUsbPreview() {
  const modal = document.getElementById('usb-preview-modal');
  const body = document.getElementById('usb-preview-body');
  if (modal) modal.classList.remove('open');
  if (body) body.innerHTML = '';
}
async function saveUsbFile(ipf1) {
  const msg = document.getElementById('usb-drive-msg');
  if (msg) msg.textContent = `Decrypting ${ipf1} to ~/Downloads...`;
  const r = await fetch(`/api/usb/save?name=${encodeURIComponent(ipf1)}`);
  const d = await r.json();
  if (msg) {
    msg.style.color = d.ok ? '#6ee7b7' : '#fca5a5';
    msg.textContent = d.ok ? `Saved decrypted file to ${d.saved_to}` : (d.error || 'Save failed');
  }
}
async function deleteUsbFile(ipf1) {
  await fetch(`/api/usb/delete?name=${encodeURIComponent(ipf1)}`);
  refreshUsbVault();
}
function resolveSessHash() {
  const p = (latestPeers || []).find(x =>
    x.hash === '7b940270ec9ce7685a533112fd603723' ||
    x.hash === '7b940270ec9ce7685a533112fd603723' ||
    (x.alias || '').toLowerCase().includes('guatemala') ||
    (x.alias || '').toLowerCase().includes('sess')
  );
  return p ? p.hash : '7b940270ec9ce7685a533112fd603723';
}
async function fetchSessFiles() {
  const msg = document.getElementById('usb-sess-msg');
  const list = document.getElementById('usb-sess-list');
  const shash = resolveSessHash();
  if (msg) msg.textContent = `Querying Sessrumnir (${shash.slice(0,8)}...) over Reticulum...`;
  try {
    const r = await fetch(`/api/usb/sess-list?hash=${encodeURIComponent(shash)}`);
    const d = await r.json();
    const files = d.files || [];
    if (!d.ok) { if (msg) msg.textContent = d.error || 'Sessrumnir unreachable'; return; }
    if (msg) msg.textContent = `Found ${files.length} files in Sessrumnir.`;
    if (list) {
      list.innerHTML = files.slice(0, 30).map(f => `
        <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;padding:7px 8px;border-radius:8px;background:rgba(2,8,5,0.85);border:1px solid rgba(56,189,248,0.25);">
          <div style="min-width:0;">
            <div class="mono" style="font-size:11px;font-weight:800;color:#fff;word-break:break-all;">${escHtml(f.name)}</div>
            <div class="mono" style="font-size:9.5px;color:var(--muted);">${escHtml(f.folder || '')} · ${(Number(f.size||0)/1024).toFixed(1)} KB</div>
          </div>
          <button type="button" class="btn-sm amber mono" onclick="pullSessFile('${escHtml(f.url)}', '${escHtml(f.name)}', '${escHtml(f.folder || 'Sessrumnir')}')">🔒 ENCRYPT TO USB</button>
        </div>
      `).join('');
    }
  } catch (e) { if (msg) msg.textContent = 'Error querying Sessrumnir'; }
}
async function pullSessFile(url, name, folder) {
  const msg = document.getElementById('usb-sess-msg');
  const shash = resolveSessHash();
  if (msg) msg.textContent = `Pulling ${name} over Reticulum & encrypting to USB...`;
  const r = await fetch('/api/usb/sess-pull', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ hash: shash, url, name, folder: folder || 'Sessrumnir' })
  });
  const d = await r.json();
  if (msg) msg.textContent = d.ok ? `Encrypted ${name} -> ${d.file.ipf1_name}` : (d.error || 'Sync failed');
  refreshUsbVault();
}

function switchInspectorTab(tab) {
  activeInspectorTab = tab || 'overview';
  document.querySelectorAll('.insp-tab').forEach(b => {
    b.classList.toggle('active', b.getAttribute('data-tab') === activeInspectorTab);
  });
  document.querySelectorAll('.insp-pane').forEach(p => {
    p.classList.toggle('active', p.id === 'insp-pane-' + activeInspectorTab);
  });
}

function openInspector(tab = 'overview') {
  switchInspectorTab(tab);
  document.getElementById('drawer-backdrop').classList.add('open');
  refreshPeers();
}

function focusAddRelay() {
  openInspector('overview');
  setTimeout(() => {
    const inp = document.getElementById('relay-addr-input');
    if (inp) inp.focus();
  }, 80);
}

function focusAddBridge() {
  openInspector('overview');
  const det = document.getElementById('add-bridge-details');
  if (det) det.open = true;
  setTimeout(() => {
    const inp = document.getElementById('br-target');
    if (inp) { inp.scrollIntoView({ behavior: 'smooth', block: 'center' }); inp.focus(); }
  }, 80);
}

function updateBridgeTargetPlaceholder() {
  const kind = ((document.getElementById('br-kind') || {}).value || 'ssh');
  const inp = document.getElementById('br-target');
  if (inp) {
    inp.placeholder = kind === 'cloudflared'
      ? 'Cloudflare TCP hostname (e.g. relay.example.org)'
      : 'SSH host alias from ~/.ssh/config (e.g. my-relay-host)';
  }
}

async function saveTravelBridge() {
  const kind = ((document.getElementById('br-kind') || {}).value || 'ssh');
  const label = ((document.getElementById('br-label') || {}).value || '').trim();
  const target = ((document.getElementById('br-target') || {}).value || '').trim();
  const port = ((document.getElementById('br-port') || {}).value || '14295').trim();
  const autoConnect = Boolean((document.getElementById('br-auto') || {}).checked);
  const msg = document.getElementById('br-msg');
  if (!target) {
    if (msg) { msg.style.color = 'var(--danger)'; msg.textContent = 'Enter a host alias or Cloudflare hostname.'; }
    return;
  }
  if (msg) { msg.style.color = 'var(--muted)'; msg.textContent = 'Saving Travel Bridge...'; }
  try {
    const params = new URLSearchParams({
      kind,
      label: label || `${target} (Port 443)`,
      target,
      local_port: port,
      remote_port: port,
      auto_connect: autoConnect ? '1' : '0',
      _t: String(Date.now()),
    });
    const r = await fetch(`/api/bridges/save?${params.toString()}`);
    const d = await r.json();
    if (!d.ok) {
      if (msg) { msg.style.color = 'var(--danger)'; msg.textContent = d.error || 'Could not save bridge.'; }
      return;
    }
    const savedList = d.bridges || [];
    const created = savedList.find(b => b.target === target && String(b.local_port) === String(port)) || savedList[savedList.length - 1];
    if (document.getElementById('br-label')) document.getElementById('br-label').value = '';
    if (document.getElementById('br-target')) document.getElementById('br-target').value = '';
    if (msg) { msg.style.color = 'var(--lime)'; msg.textContent = 'Saved! Opening Port 443 Travel Bridge...'; }
    if (created) {
      await startTravelBridge(created.id);
    } else {
      refreshPeers();
    }
  } catch (e) {
    if (msg) { msg.style.color = 'var(--danger)'; msg.textContent = `Bridge save error: ${e}`; }
  }
}

async function startTravelBridge(id) {
  const msg = document.getElementById('br-msg');
  const sitBtn = document.getElementById('sit-bridge-btn');
  if (sitBtn) { sitBtn.disabled = true; sitBtn.textContent = '✈️ Connecting over Port 443...'; }
  if (msg) { msg.style.color = '#7dd3fc'; msg.textContent = 'Opening encrypted Port 443 Travel Bridge...'; }
  try {
    const r = await fetch(`/api/bridges/start?id=${encodeURIComponent(id)}&_t=${Date.now()}`);
    const d = await r.json();
    if (!d.ok) {
      if (msg) { msg.style.color = 'var(--danger)'; msg.textContent = d.error || 'Could not connect Travel Bridge.'; }
    } else if (msg) {
      msg.style.color = 'var(--lime)';
      msg.textContent = `✓ Connected via ${d.bridge ? d.bridge.local_addr : 'Port 443'} — discovering mesh nodes...`;
    }
  } catch (e) {
    if (msg) { msg.style.color = 'var(--danger)'; msg.textContent = `Bridge error: ${e}`; }
  } finally {
    await refreshPeers();
    setTimeout(refreshPeers, 1800);
  }
}

async function stopTravelBridge(id) {
  try {
    await fetch(`/api/bridges/stop?id=${encodeURIComponent(id)}&_t=${Date.now()}`);
  } catch (_) {}
  refreshPeers();
}

async function deleteTravelBridge(id) {
  try {
    await fetch(`/api/bridges/delete?id=${encodeURIComponent(id)}&_t=${Date.now()}`);
  } catch (_) {}
  refreshPeers();
}

async function saveLlmKeyValue(rawKey) {
  const key = (rawKey || '').trim();
  if (!key) return { ok: false, error: 'Paste your API key first.' };
  const r = await fetch('/api/llm-key/save', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ key }),
  });
  return await r.json();
}

async function saveLlmKeyFromSecurity() {
  const inp = document.getElementById('sec-llm-key-input');
  const msg = document.getElementById('sec-llm-key-msg');
  if (!inp) return;
  if (msg) { msg.style.color = 'var(--muted)'; msg.textContent = 'Saving key (chmod 600)...'; }
  try {
    const d = await saveLlmKeyValue(inp.value);
    if (!d.ok) {
      if (msg) { msg.style.color = 'var(--danger)'; msg.textContent = d.error || 'Save failed.'; }
      return;
    }
    inp.value = '';
    if (msg) { msg.style.color = 'var(--lime)'; msg.textContent = '✓ Saved & active immediately (no restart needed).'; }
    refreshPeers();
  } catch (e) {
    if (msg) { msg.style.color = 'var(--danger)'; msg.textContent = `Error: ${e}`; }
  }
}

async function saveLlmKeyFromChat(inputId, msgId) {
  const inp = document.getElementById(inputId);
  const msg = document.getElementById(msgId);
  if (!inp) return;
  if (msg) { msg.style.color = '#7dd3fc'; msg.textContent = 'Saving key to ~/.config/bifrost/llm_api_key...'; }
  try {
    const d = await saveLlmKeyValue(inp.value);
    if (!d.ok) {
      if (msg) { msg.style.color = 'var(--danger)'; msg.textContent = d.error || 'Could not save key.'; }
      return;
    }
    inp.value = '';
    if (msg) { msg.style.color = 'var(--lime)'; msg.textContent = '✓ Key saved & hot-loaded! Retrying your message...'; }
    refreshPeers();
    if (lastUserPrompt) {
      setTimeout(() => askPreset(lastUserPrompt), 250);
    }
  } catch (e) {
    if (msg) { msg.style.color = 'var(--danger)'; msg.textContent = `Error: ${e}`; }
  }
}

function renderBridgesList(bridges) {
  const el = document.getElementById('bridges-list');
  if (!el) return;
  if (!Array.isArray(bridges) || !bridges.length) {
    el.innerHTML = '<div class="mono" style="font-size:11px;color:var(--muted);">No travel bridges saved yet. Add your SSH host (e.g. <code>my-relay-host</code>) or Cloudflare Access TCP hostname below.</div>';
    return;
  }
  el.innerHTML = bridges.map(b => {
    const active = b.state === 'connected' || b.state === 'connected_external';
    const connecting = b.state === 'connecting';
    const err = b.state === 'error';
    const dotCls = active ? 'ok' : 'fail';
    const stateLabel = active ? (b.managed ? 'CONNECTED' : 'ACTIVE') : (connecting ? 'CONNECTING...' : (err ? 'ERROR' : 'STANDBY'));
    const stateCol = active ? '#bef264' : (connecting ? '#7dd3fc' : (err ? '#fca5a5' : '#94a3b8'));
    const actionBtn = active
      ? (b.managed
          ? `<button type="button" class="btn-sm amber mono" onclick="stopTravelBridge('${escHtml(b.id)}')">⏹ DISCONNECT</button>`
          : `<span class="mono" style="font-size:10px;color:#6ee7b7;">Using active tunnel</span>`)
      : `<button type="button" class="btn-sm mono" onclick="startTravelBridge('${escHtml(b.id)}')">✈️ CONNECT</button>`;
    return `
      <div style="display:flex;flex-direction:column;gap:5px;padding:8px 10px;border-radius:9px;background:rgba(2,8,5,0.9);border:1px solid ${active ? 'rgba(132,204,22,0.45)' : 'rgba(148,198,168,0.2)'};">
        <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;flex-wrap:wrap;">
          <span class="sit-relay-left">
            <span class="sit-dot ${dotCls}"></span>
            <strong style="color:#fff;font-size:12px;">${escHtml(b.label)}</strong>
            <span class="sit-scope mono">${escHtml((b.kind || 'ssh').toUpperCase())}</span>
            ${b.auto_connect ? '<span class="sit-scope mono" style="color:#bef264;border-color:rgba(132,204,22,0.38);background:rgba(132,204,22,0.1);">AUTO</span>' : ''}
          </span>
          <span class="mono" style="font-size:10px;font-weight:800;color:${stateCol};">${stateLabel}</span>
        </div>
        <div class="mono" style="font-size:10.5px;color:#8ea99a;">${escHtml(b.target)} → ${escHtml(b.local_addr)} · ${escHtml(b.detail || '')}</div>
        <div style="display:flex;align-items:center;gap:7px;flex-wrap:wrap;">
          ${actionBtn}
          <button type="button" class="btn-sm amber mono" onclick="deleteTravelBridge('${escHtml(b.id)}')" title="Delete Travel Bridge">✕</button>
        </div>
      </div>
    `;
  }).join('');
}

function openDrawer() {
  openInspector('nodes');
}
function closeDrawer() {
  document.getElementById('drawer-backdrop').classList.remove('open');
}

function toggleSituationCompact() {
  situationCompact = !situationCompact;
  const exp = document.getElementById('sit-expandable');
  const btn = document.getElementById('sit-min-btn');
  if (exp) exp.style.display = situationCompact ? 'none' : 'flex';
  if (btn) btn.textContent = situationCompact ? 'Show Guide' : 'Minimize';
}

async function reprobeRelays() {
  const btn = document.getElementById('probe-relays-btn');
  const sitBtn = document.getElementById('sit-retest-btn');
  if (btn) { btn.disabled = true; btn.textContent = '↻ TESTING...'; }
  if (sitBtn) { sitBtn.disabled = true; sitBtn.textContent = '↻ Testing relays...'; }
  try {
    await fetch(`/api/relays/probe?_t=${Date.now()}`);
  } catch (_) {}
  await refreshPeers();
  if (btn) { btn.disabled = false; btn.textContent = '↻ RE-TEST RELAYS'; }
  if (sitBtn) { sitBtn.disabled = false; sitBtn.textContent = '↻ Re-test Relays'; }
}

async function toggleOfflineMode(forceVal) {
  const next = typeof forceVal === 'boolean' ? forceVal : !latestOfflineMode;
  const btn = document.getElementById('offline-mode-btn');
  if (btn) { btn.disabled = true; btn.textContent = next ? 'Switching Offline...' : 'Reconnecting...'; }
  try {
    await fetch(`/api/mode/offline?enabled=${next ? '1' : '0'}&_t=${Date.now()}`);
  } catch (_) {}
  await refreshPeers();
  if (btn) btn.disabled = false;
}

async function renameBrainCallsign(hash, callsign, idx) {
  try {
    const params = new URLSearchParams({ hash, callsign, _t: String(Date.now()) });
    await fetch(`/api/brains/save?${params.toString()}`);
    await refreshPeers();
    if (typeof idx === 'number') {
      const orb = document.querySelector(`#rail-nodes .rail-orb[data-node-idx="${idx}"]`);
      if (orb) openNodeFlyout(idx, orb, true);
    }
  } catch (e) { console.warn('renameBrainCallsign error', e); }
}

async function preferBrain(hash, idx) {
  try {
    await fetch(`/api/brains/prefer?hash=${encodeURIComponent(hash || 'auto')}&_t=${Date.now()}`);
    await refreshPeers();
    if (typeof idx === 'number') {
      const orb = document.querySelector(`#rail-nodes .rail-orb[data-node-idx="${idx}"]`);
      if (orb) openNodeFlyout(idx, orb, true);
    }
  } catch (e) { console.warn('preferBrain error', e); }
}

function renderKnowledgeVault(cat) {
  const el = document.getElementById('knowledge-vault-list');
  const rootEl = document.getElementById('kv-root-path');
  if (!el) return;
  if (cat && cat.root_dir && rootEl) rootEl.textContent = cat.root_dir;
  const files = (cat && Array.isArray(cat.files)) ? cat.files : [];
  if (!files.length) {
    el.innerHTML = '<div class="mono" style="font-size:11px;color:var(--muted);">No local knowledge files loaded yet.</div>';
    return;
  }
  el.innerHTML = files.map(f => {
    const scopeColor = f.scope === 'brokk' ? '#7dd3fc' : f.scope === 's3c' ? '#bef264' : f.scope === 'andvari' ? '#fcd34d' : '#cbd5e1';
    return `
      <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;padding:6px 9px;border-radius:8px;background:rgba(2,8,5,0.88);border:1px solid rgba(16,185,129,0.22);">
        <div style="min-width:0;flex:1;">
          <div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap;">
            <span class="mono" style="font-size:9.5px;font-weight:800;color:${scopeColor};text-transform:uppercase;">${escHtml(f.scope)}</span>
            <strong class="mono" style="font-size:11px;color:#fff;word-break:break-all;">${escHtml(f.name)}</strong>
            <span class="mono" style="font-size:9.5px;color:#8ea99a;">${f.chunks} chunks</span>
          </div>
          <div style="font-size:10.5px;color:var(--muted);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;margin-top:2px;">${escHtml(f.preview || '')}</div>
        </div>
        <button type="button" class="btn-sm mono" style="padding:2px 6px;font-size:10px;border-color:rgba(239,68,68,0.35);color:#fca5a5;" onclick="deleteKnowledgeDoc('${escHtml(f.scope)}', '${escHtml(f.name)}')" title="Remove file">✕</button>
      </div>
    `;
  }).join('');
}

async function reloadKnowledgeVault() {
  try {
    const r = await fetch(`/api/knowledge/list?_t=${Date.now()}`);
    const d = await r.json();
    if (d.ok) renderKnowledgeVault(d.knowledge);
  } catch (e) { console.warn('reloadKnowledgeVault error', e); }
}

async function saveKnowledgeDoc() {
  const scope = document.getElementById('kv-scope')?.value || 'brokk';
  const filename = (document.getElementById('kv-filename')?.value || '').trim();
  const content = (document.getElementById('kv-content')?.value || '').trim();
  const st = document.getElementById('kv-save-status');
  if (!filename || !content) {
    if (st) st.textContent = 'Enter a filename and content.';
    return;
  }
  try {
    const r = await fetch('/api/knowledge/save', {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ scope, filename, content }),
    });
    const d = await r.json();
    if (d.ok) {
      if (st) { st.style.color = '#6ee7b7'; st.textContent = `✓ Saved ${d.file.rel_path}`; }
      document.getElementById('kv-filename').value = '';
      document.getElementById('kv-content').value = '';
      renderKnowledgeVault(d.knowledge);
    } else if (st) {
      st.style.color = '#fca5a5';
      st.textContent = d.error || 'Could not save file.';
    }
  } catch (e) {
    if (st) { st.style.color = '#fca5a5'; st.textContent = 'Save failed.'; }
  }
}

async function deleteKnowledgeDoc(scope, filename) {
  try {
    const r = await fetch(`/api/knowledge/delete?scope=${encodeURIComponent(scope)}&filename=${encodeURIComponent(filename)}&_t=${Date.now()}`);
    const d = await r.json();
    if (d.ok) renderKnowledgeVault(d.knowledge);
  } catch (e) { console.warn('deleteKnowledgeDoc error', e); }
}

function renderBrainsFleet(brains) {
  const el = document.getElementById('brains-fleet-list');
  if (!el) return;
  const list = Array.isArray(brains) ? brains : [];
  if (!list.length) {
    el.innerHTML = '<div class="mono" style="font-size:11px;color:var(--muted);">No Ventuno Q / MIMIR AI Brains discovered yet.</div>';
    return;
  }
  el.innerHTML = list.map(b => {
    const tagCol = b.active ? '#bef264' : '#94a3b8';
    const badges = [
      b.home ? '<span class="sit-scope mono" style="color:#6ee7b7;border-color:rgba(16,185,129,0.4);">HOME</span>' : '',
      b.preferred ? '<span class="sit-scope mono" style="color:#fcd34d;border-color:rgba(245,158,11,0.45);">★ PINNED</span>' : '',
    ].join(' ');
    return `
      <div style="display:flex;flex-direction:column;gap:5px;padding:8px 10px;border-radius:9px;background:rgba(2,8,5,0.9);border:1px solid ${b.active ? 'rgba(192,132,252,0.42)' : 'rgba(148,198,168,0.18)'};">
        <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;flex-wrap:wrap;">
          <span class="sit-relay-left">
            <span class="sit-dot ${b.active ? 'ok' : 'fail'}"></span>
            <strong class="mono" style="color:#fff;font-size:12px;">${escHtml(b.callsign)}</strong>
            ${badges}
          </span>
          <span class="mono" style="font-size:10px;font-weight:800;color:${tagCol};">${b.active ? 'ONLINE' : 'OFFLINE'}</span>
        </div>
        <div class="mono" style="font-size:10.5px;color:#8ea99a;">${escHtml(b.model)} · ${escHtml(b.role)} · ${escHtml(b.hash.slice(0, 10))}…</div>
        <div style="display:flex;gap:5px;flex-wrap:wrap;">
          ${b.preferred
            ? `<button type="button" class="btn-sm holo mono" onclick="preferBrain('auto')">⚡ USE AUTO-ROUTE</button>`
            : `<button type="button" class="btn-sm mono" onclick="preferBrain('${escHtml(b.hash)}')">★ PIN ${escHtml(b.callsign)}</button>`}
          ${['ALPHA', 'BRAVO', 'CHARLIE', 'DELTA'].filter(c => c !== b.callsign).map(c =>
            `<button type="button" class="btn-sm holo mono" style="padding:3px 7px;font-size:9.5px;" onclick="renameBrainCallsign('${escHtml(b.hash)}', '${c}')">${c}</button>`
          ).join('')}
        </div>
      </div>
    `;
  }).join('');
}

function renderSituationCard(sit, relayHealth) {
  const card = document.getElementById('situation-card');
  if (!card || !sit) return;
  const eyebrow = document.getElementById('sit-eyebrow');
  const title = document.getElementById('sit-title');
  const body = document.getElementById('sit-body');
  const relaysBox = document.getElementById('sit-relays');
  const actions = document.getElementById('sit-actions');
  const omniHint = document.getElementById('omni-hint');
  const code = sit.code || 'checking';

  if (code === 'ready') {
    card.className = 'situation-card tone-ok hidden';
    if (omniHint) omniHint.innerHTML = 'Mesh &amp; Local AI ready · Ask a local agent, type a saved server name, or paste any <code>bifrost://</code> or <code>#ip=</code> link.';
    return;
  }

  card.classList.remove('hidden');
  const health = Array.isArray(relayHealth) ? relayHealth : [];

  const renderRelayRows = () => {
    if (!health.length) {
      if (relaysBox) relaysBox.style.display = 'none';
      return;
    }
    if (relaysBox) {
      relaysBox.style.display = 'flex';
      relaysBox.innerHTML = health.map(rh => `
        <div class="sit-relay-row">
          <span class="sit-relay-left mono">
            <span class="sit-dot ${rh.reachable ? 'ok' : 'fail'}"></span>
            <span>${escHtml(rh.addr)}</span>
            <span class="sit-scope">${rh.scope === 'lan' ? 'LOCAL LAN' : 'REMOTE'}</span>
          </span>
          <span class="sit-relay-reason">${escHtml(rh.detail || rh.status)}</span>
        </div>
      `).join('');
    }
  };

  if (code === 'offline_manual') {
    card.className = 'situation-card tone-info';
    if (eyebrow) eyebrow.textContent = 'OFFLINE / AIR-GAP MODE · LOCAL WORKSPACE';
    if (title) title.textContent = 'Running strictly offline — zero outbound traffic';
    if (body) body.innerHTML = 'Remote relays and Port-443 Travel Bridges are paused. Your <strong>USB Vault</strong>, <strong>Ghost Map</strong>, <strong>QR Tags</strong>, and <strong>Local Sandbox DPP</strong> work 100% locally right now.';
    if (relaysBox) relaysBox.style.display = 'none';
    if (actions) actions.innerHTML = `
      <button type="button" class="sit-btn primary" onclick="toggleOfflineMode(false)">📡 Go Online</button>
      <a class="sit-btn amber" href="bifrost://home/usb-vault">🔑 Open USB Vault</a>
      <a class="sit-btn holo" href="bifrost://home/ghost-map">🗺️ Ghost Map</a>
      <a class="sit-btn" href="ironpass://local-demo/dpp/battery-01">📜 Sandbox DPP</a>
    `;
    if (omniHint) omniHint.innerHTML = 'Offline Air-Gap Mode · Click <strong>Go Online</strong> whenever you want to reconnect your mesh.';
  } else if (code === 'checking') {
    card.className = 'situation-card tone-info';
    if (eyebrow) eyebrow.textContent = 'CHECKING YOUR CONNECTION';
    if (title) title.textContent = 'Testing your saved Reticulum relays...';
    if (body) body.textContent = 'Checking which relays are reachable from this network. This takes about 2 seconds.';
    if (relaysBox) relaysBox.style.display = 'none';
    if (actions) actions.innerHTML = `
      <button type="button" class="sit-btn holo" onclick="openInspector('overview')">🧭 Open Deep View</button>
      <button type="button" class="sit-btn" onclick="openInspector('guide')">❓ How BIFROST Works</button>
    `;
  } else if (code === 'setup_needed') {
    card.className = 'situation-card tone-info';
    if (eyebrow) eyebrow.textContent = 'STEP 1 · CONNECT YOUR MESH';
    if (title) title.textContent = 'Welcome to BIFROST — Connect your first relay';
    if (body) body.innerHTML = 'BIFROST does not use the public internet or websites. Scan a <strong>Pair QR</strong> from an existing BIFROST device, or enter a relay address to join your private Ghost Mesh.';
    if (relaysBox) relaysBox.style.display = 'none';
    if (actions) actions.innerHTML = `
      <button type="button" class="sit-btn primary" onclick="openContacts()">⚡ Pair via QR / Link</button>
      <button type="button" class="sit-btn holo" onclick="focusAddRelay()">＋ Add Relay Address</button>
      <button type="button" class="sit-btn" onclick="openInspector('guide')">🧭 How BIFROST Works</button>
    `;
    if (omniHint) omniHint.innerHTML = 'Tip: Paste a <code>bifrost-pair://</code> link above to sync your relays and apps in 5 seconds.';
  } else if (code === 'relays_unreachable') {
    card.className = 'situation-card tone-warn';
    if (eyebrow) eyebrow.textContent = 'OFFLINE MODE · RELAYS UNREACHABLE';
    if (sit.lan_only_relays) {
      if (title) title.textContent = "You're away from your local Ghost network";
      if (body) body.innerHTML = 'Your saved relays are local-LAN addresses that only respond on your home/lab Wi-Fi. Add a remote relay to connect while traveling, or use your <strong>offline tools</strong> below (USB Vault, Ghost Map, QR Tags).';
    } else if (sit.wan_timed_out) {
      if (title) title.textContent = "Your Ghost Mesh isn't reachable on this network";
      if (body) body.innerHTML = 'None of your saved relays responded. In-flight, hotel, or corporate Wi-Fi often blocks relay ports (like <code>14290</code>). Your <strong>USB Vault</strong>, <strong>Ghost Map</strong>, and <strong>QR Tags</strong> work offline right now.';
    } else {
      if (title) title.textContent = "Offline Mode — Couldn't reach your saved relays";
      if (body) body.innerHTML = 'Check your Wi-Fi or retry once your relay is online. Your local offline tools (<strong>USB Vault</strong>, <strong>Ghost Map</strong>, <strong>QR Tags</strong>) are ready right now.';
    }
    renderRelayRows();
    const standbyBridge = (latestBridges || []).find(b => b.state !== 'connected' && b.state !== 'connected_external');
    if (actions) actions.innerHTML = `
      ${standbyBridge
        ? `<button type="button" class="sit-btn primary" id="sit-bridge-btn" onclick="startTravelBridge('${escHtml(standbyBridge.id)}')">✈️ Connect ${escHtml(standbyBridge.label)}</button>`
        : `<button type="button" class="sit-btn primary" onclick="focusAddBridge()">✈️ Set Up Travel Bridge (443)</button>`}
      <button type="button" class="sit-btn holo" id="sit-retest-btn" onclick="reprobeRelays()">↻ Re-test Relays</button>
      <a class="sit-btn amber" href="bifrost://home/usb-vault">🔑 Open USB Vault</a>
      <button type="button" class="sit-btn" onclick="openInspector('guide')">🧭 How It Works</button>
    `;
    if (omniHint) omniHint.innerHTML = 'Offline Mode · Local tools in the dock work right now. Paste a <code>bifrost-pair://</code> or open <strong>Deep View</strong> to manage relays.';
  } else if (code === 'relay_listening') {
    card.className = 'situation-card tone-info';
    if (eyebrow) eyebrow.textContent = 'RELAY CONNECTED · DISCOVERING NODES';
    if (title) title.textContent = 'Connected to your relay — listening for Ghost nodes...';
    if (body) body.innerHTML = 'Your relay responded! Ghost apps normally announce within 5–10 seconds. If this stays empty, make sure your vaults are running and check Lock 1 (IFAC) / Lock 2 (Device ID).';
    renderRelayRows();
    if (actions) actions.innerHTML = `
      <button type="button" class="sit-btn primary" id="sit-retest-btn" onclick="reprobeRelays()">↻ Refresh</button>
      <button type="button" class="sit-btn holo" onclick="openInspector('security')">🔑 Device ID &amp; Locks</button>
      <button type="button" class="sit-btn" onclick="openInspector('nodes')">📡 View Nodes</button>
    `;
    if (omniHint) omniHint.innerHTML = 'Relay connected · Waiting for Ghost vaults to announce on Reticulum...';
  } else if (code === 'mesh_no_ai') {
    card.className = 'situation-card tone-ok';
    if (eyebrow) eyebrow.textContent = `MESH ONLINE · ${sit.total_nodes || 0} NODES READY`;
    if (title) title.textContent = 'Your Ghost Apps are ready — Local AI is offline';
    if (body) body.innerHTML = 'Open any app in the dock below right now. To chat with BIFROST AI, start a local AI node (Ventuno Q NPU or MIMIR) on this mesh.';
    if (relaysBox) relaysBox.style.display = 'none';
    if (actions) actions.innerHTML = `
      <button type="button" class="sit-btn primary" onclick="openInspector('nodes')">📡 Browse ${sit.total_nodes || 0} Live Nodes</button>
      <button type="button" class="sit-btn holo" onclick="openInspector('overview')">🧭 Deep View</button>
    `;
    if (omniHint) omniHint.innerHTML = `${sit.total_nodes || 0} Ghost node(s) online · Open apps in the dock below or paste any <code>bifrost://</code> URI.`;
  }
}

function renderDock(bookmarks, peers) {
  const dock = document.getElementById('shortcuts');
  if (!dock) return;
  const activeHashes = new Set((peers || []).filter(p => p.active).map(p => (p.hash || '').toLowerCase()));
  const anyPeerOnline = (peers || []).length > 0;

  const iconForBookmark = (label, uri, icon) => {
    const l = (label || '').toLowerCase();
    if (l.includes('huginn')) return `<img src="bifrost://home/icons/huginn.png" alt="${escHtml(label)}" />`;
    if (l.includes('forge')) return `<img src="bifrost://home/icons/ironpass.png" alt="${escHtml(label)}" />`;
    if (l.includes('microsite') || l.includes('citadel')) return `<img src="bifrost://home/icons/citadel.png" alt="${escHtml(label)}" />`;
    if (l.includes('sess')) return `<img src="bifrost://home/icons/bifrost.png" alt="${escHtml(label)}" />`;
    return escHtml(icon || '🌐');
  };

  const extractHash = (uri) => {
    const m = String(uri || '').match(/([0-9a-f]{32})/i);
    return m ? m[1].toLowerCase() : '';
  };

  const defaultMeshApps = [
    { label: 'Huginn', uri: 'bifrost://9229b16d5c1b1a3435d842e9a595e1f2/', icon: '🐦' },
    { label: 'Forge', uri: 'bifrost://646f21f37516483534ee65dd42f7d08f/', icon: '⚒️' },
    { label: 'Sessrumnir', uri: 'bifrost://7b940270ec9ce7685a533112fd603723/sess/', icon: '🛡️' },
    { label: 'Microsite', uri: 'bifrost://7b940270ec9ce7685a533112fd603723/', icon: '🌐' },
  ];

  const userMeshApps = (Array.isArray(bookmarks) ? bookmarks : []).filter(b => b && b.uri && !/^bifrost:\/\/home\//i.test(b.uri));
  const meshApps = userMeshApps.length ? userMeshApps : defaultMeshApps;

  const meshHtml = meshApps.map(b => {
    const h = extractHash(b.uri);
    const isLive = h && activeHashes.has(h);
    const cls = anyPeerOnline && isLive ? 'ld-item mesh-app' : 'ld-item mesh-app mesh-offline';
    const pip = isLive ? `<span class="ld-pip live"></span>` : '';
    const sub = isLive ? ' · Live' : ' · Offline';
    return `
      <a class="${cls}" href="${escHtml(b.uri)}">
        ${pip}
        ${iconForBookmark(b.label, b.uri, b.icon)}
        <span class="ld-tip">${escHtml(b.label)}<span style="color:${isLive ? '#bef264' : '#94a3b8'};font-weight:600;">${sub}</span></span>
      </a>
    `;
  }).join('');

  const pinned = document.body.classList.contains('left-dock-pinned');
  const localHtml = `
    <div class="ld-sep" aria-hidden="true"></div>
    <a class="ld-item local-tool" href="bifrost://home/usb-vault">
      <span class="ld-pip local"></span>
      🔑
      <span class="ld-tip">USB Vault <span style="color:#7dd3fc;font-weight:600;">· Offline Ready</span></span>
    </a>
    <a class="ld-item local-tool" href="bifrost://home/ghost-map">
      <span class="ld-pip local"></span>
      🗺️
      <span class="ld-tip">Ghost Map <span style="color:#7dd3fc;font-weight:600;">· Offline Ready</span></span>
    </a>
    <a class="ld-item local-tool" href="bifrost://home/qr-sheet">
      <span class="ld-pip local"></span>
      🖨️
      <span class="ld-tip">QR Tags <span style="color:#7dd3fc;font-weight:600;">· Offline Ready</span></span>
    </a>
    <button type="button" class="ld-pin mono" id="ld-pin-btn" onclick="toggleLeftDockPin()" title="${pinned ? 'Pinned open — click to auto-hide in chat' : 'Auto-hides in chat — click to pin open'}">${pinned ? '📌' : '↔'}</button>
  `;

  dock.innerHTML = meshHtml + localHtml;
  renderRightNodeRail(peers);
}

async function toggleBookmarkPin(label, uri, icon, idx) {
  try {
    const params = new URLSearchParams({ label, uri, icon: icon || '🌐', _t: String(Date.now()) });
    const r = await fetch(`/api/bookmarks/toggle?${params.toString()}`);
    const d = await r.json();
    if (d && d.ok) {
      latestBookmarks = d.bookmarks || [];
      renderDock(latestBookmarks, latestPeers);
      const orb = document.querySelector(`#rail-nodes .rail-orb[data-node-idx="${idx}"]`);
      if (orb) openNodeFlyout(idx, orb, true);
    }
  } catch (e) {
    console.warn('bookmark toggle error', e);
  }
}

function inspectNodeInDeepView(hash) {
  closeFlyout();
  openInspector('nodes');
  const t = document.getElementById('dpp-target');
  if (t) t.value = hash;
}

async function copyFlyoutAddr(uri, btnId) {
  const ok = await copyTextSafe(uri);
  const b = document.getElementById(btnId);
  if (b) {
    b.textContent = ok ? '✓ Copied' : 'Copy';
    setTimeout(() => { b.textContent = 'Copy'; }, 1600);
  }
}

// === Right Edge Asgaard-Style Nodes Rail & Flip-Out Card ===
let flyoutTimer = null;
let flyoutPinned = false;

function cancelCloseFlyout() {
  if (flyoutTimer) { clearTimeout(flyoutTimer); flyoutTimer = null; }
}
function scheduleCloseFlyout() {
  if (flyoutPinned) return;
  cancelCloseFlyout();
  flyoutTimer = setTimeout(() => { closeFlyout(); }, 220);
}
function closeFlyout() {
  cancelCloseFlyout();
  flyoutPinned = false;
  const el = document.getElementById('rail-flyout');
  if (el) el.classList.remove('open');
  document.querySelectorAll('.rail-orb.focused').forEach(o => o.classList.remove('focused'));
}

function positionFlyoutNear(anchorEl) {
  const fly = document.getElementById('rail-flyout');
  if (!fly) return;
  let targetY = window.innerHeight * 0.5;
  if (anchorEl && anchorEl.getBoundingClientRect) {
    const r = anchorEl.getBoundingClientRect();
    targetY = r.top + r.height / 2;
  }
  fly.classList.add('open');
  const h = fly.offsetHeight || 220;
  const top = Math.max(66, Math.min(window.innerHeight - h - 18, targetY - h / 2));
  fly.style.top = `${Math.round(top)}px`;
  fly.style.transform = 'none';
}

function openBotFlyout(agentId, anchorEl, pin = false) {
  const ag = GHOST_AGENTS[agentId] || GHOST_AGENTS.bifrost;
  const fly = document.getElementById('rail-flyout');
  if (!fly) return;
  cancelCloseFlyout();
  if (pin) flyoutPinned = true;
  document.querySelectorAll('.rail-orb.focused').forEach(o => o.classList.remove('focused'));
  if (anchorEl) anchorEl.classList.add('focused');

  fly.style.borderColor = ag.color;
  fly.style.boxShadow = `0 22px 58px rgba(0,0,0,0.78), 0 0 28px ${ag.glow}`;
  fly.style.setProperty('--fly-col', ag.color);
  fly.style.setProperty('--fly-glow', ag.glow);

  const isSelected = activeAgent === ag.id;
  const tag = botHandleFor(ag.id);
  const toolsHtml = (ag.tools || []).map(t =>
    `<button type="button" class="btn-sm holo mono" onclick="closeFlyout(); runGhostTool('${escHtml(t.id)}', '${escHtml(ag.id)}')">${escHtml(t.label)}</button>`
  ).join('');

  const primaryCta = ag.id === 'bifrost'
    ? `<button type="button" class="fly-cta primary" onclick="selectAgent('bifrost', true); closeFlyout();">✦ Focus BIFROST Coordinator</button>`
    : `<button type="button" class="fly-cta" onclick="tagBotInOmnibox('${escHtml(ag.id)}')">⚡ Tag ${escHtml(tag)} for BIFROST to direct</button>`;

  const footerDirect = ag.id === 'bifrost'
    ? ''
    : `<div class="fly-foot-link"><span class="mono" style="font-size:10px;">CLICK ICON TO TAG ${escHtml(tag.toUpperCase())}</span><button type="button" onclick="selectAgent('${escHtml(ag.id)}', true); closeFlyout();">${isSelected ? 'Direct mode active' : `Talk directly ↗`}</button></div>`;

  const botSkills = (latestAppSkills || []).filter(s => ag.id === 'bifrost' ? true : s.assigned_bot === ag.id);
  const skillsHtml = botSkills.length
    ? `<div style="display:flex;flex-direction:column;gap:6px;padding:8px 9px;border-radius:10px;background:rgba(2,8,5,0.9);border:1px solid rgba(56,189,248,0.26);">
        <div class="mono" style="font-size:9.5px;font-weight:800;color:#7dd3fc;letter-spacing:0.06em;">🔌 LIVE APP SKILLS (GHOST-MCP)</div>
        ${botSkills.map(s => {
          const runnable = (s.tools || []).filter(t => !t.requires_args).slice(0, 3);
          const paramCount = (s.tools || []).filter(t => t.requires_args).length;
          return `
            <div style="display:flex;flex-direction:column;gap:4px;">
              <div class="mono" style="font-size:10.5px;color:#e0f2fe;font-weight:700;">${escHtml(s.app_name)} ${s.version ? `<span style="color:#759685;">v${escHtml(s.version)}</span>` : ''} <span style="color:#84cc16;">(${(s.tools || []).length} tools)</span></div>
              <div style="display:flex;gap:5px;flex-wrap:wrap;">
                ${runnable.map(t => `<button type="button" class="btn-sm mono" style="padding:3px 7px;font-size:10px;" onclick="closeFlyout(); runDynamicMcpTool('${escHtml(s.peer_hash)}', '${escHtml(t.name)}', '${escHtml(ag.id)}')">▶ ${escHtml(t.name)}</button>`).join('')}
                ${paramCount ? `<span class="mono" style="font-size:9.5px;color:#8ea99a;padding:3px 4px;">+${paramCount} parametric</span>` : ''}
              </div>
            </div>
          `;
        }).join('')}
      </div>`
    : '';

  fly.innerHTML = `
    <div class="fly-head">
      <div class="fly-avatar"><img src="${ag.icon}" alt="${escHtml(ag.callsign)}" /></div>
      <div>
        <div class="fly-title mono">${escHtml(ag.callsign)}</div>
        <div class="fly-sub">${escHtml(ag.role)}</div>
      </div>
    </div>
    <div class="fly-desc">${escHtml(ag.desc || '')}</div>
    ${skillsHtml}
    <div class="fly-actions">
      ${primaryCta}
      ${toolsHtml ? `<div class="fly-row-btns">${toolsHtml}</div>` : ''}
    </div>
    ${footerDirect}
  `;
  positionFlyoutNear(anchorEl);
}

function describePeerNode(p) {
  const hash = (p.hash || '').toLowerCase();
  const alias = (p.alias || '').toLowerCase();
  const saved = findContactByHash(hash);

  const known = {
    '9229b16d5c1b1a3435d842e9a595e1f2': { label: 'Huginn Chat', role: 'P2P Sovereign Team Chat', desc: 'End-to-end encrypted Ed25519 Reticulum chat node.', col: '#38bdf8', glow: 'rgba(56,189,248,0.42)', iconHtml: '<img src="bifrost://home/icons/huginn.png" alt="Huginn" />', kind: 'huginn' },
    '1e31e16e9cc7e7a2c42a91ddd2282025': { label: 'Huginn NPU', role: 'Ventuno-TWO Chat Node', desc: 'P2P encrypted chat backed by Ventuno Q 40 TOPS NPU.', col: '#38bdf8', glow: 'rgba(56,189,248,0.42)', iconHtml: '<img src="bifrost://home/icons/huginn.png" alt="Huginn" />', kind: 'huginn' },
    '646f21f37516483534ee65dd42f7d08f': { label: 'IronPass Forge', role: 'Sovereign DPP Studio', desc: 'EU ESPR Digital Product Passport authoring & Ed25519 hash-chained ledger.', col: '#f59e0b', glow: 'rgba(245,158,11,0.42)', iconHtml: '<img src="bifrost://home/icons/ironpass.png" alt="Forge" />', kind: 'forge' },
    '7b940270ec9ce7685a533112fd603723': { label: 'Citadel · Guatemala', role: 'Microsite + Sessrumnir', desc: 'Zero-IP Ghost Linux enclave hosting Citadel Microsite, Sessrumnir vault, camera & DPPs.', col: '#10b981', glow: 'rgba(16,185,129,0.42)', iconHtml: '<img src="bifrost://home/icons/citadel.png" alt="Citadel" />', kind: 'gua' },
    'bf8ac1797077050ed362a74d55e121bb': { label: 'Asgaard Enterprise', role: 'Ventuno-TWO Host', desc: 'Sovereign Agentic AI OS node bridged directly into your Reticulum Ghost mesh.', col: '#38bdf8', glow: 'rgba(56,189,248,0.42)', iconHtml: '<img src="bifrost://home/icons/bifrost.png" alt="Asgaard" />', kind: 'asg' },
    '7c59bece4ec5f6e0dd1a063eca029b30': { label: 'Ventuno Q NPU', role: '40 TOPS Local AI Brain', desc: 'Runs Qwen3-4B inference 100% locally on Snapdragon NPU over encrypted Reticulum.', col: '#c084fc', glow: 'rgba(192,132,252,0.45)', iconHtml: '<svg width="20" height="20" viewBox="0 0 36 36" fill="none"><polygon points="18,3 30,10 30,26 18,33 6,26 6,10" stroke="#c084fc" stroke-width="2.4" fill="rgba(168,85,247,0.2)"/><circle cx="18" cy="18" r="4.5" fill="#bef264"/></svg>', kind: 'npu' },
  }[hash];

  const brainMatch = (latestBrains || []).find(b => (b.hash || '').toLowerCase() === hash);
  if (brainMatch) {
    return {
      label: `${brainMatch.callsign} · AI Brain`,
      role: `${brainMatch.role || 'Ventuno Q NPU'} (${brainMatch.model})`,
      desc: `Sovereign local AI brain (${brainMatch.specialty}) running over encrypted Reticulum${brainMatch.home ? ' · Home Suitcase Brain' : ''}${brainMatch.preferred ? ' · Pinned Primary' : ''}.`,
      col: '#c084fc',
      glow: 'rgba(192,132,252,0.45)',
      iconHtml: '<svg width="20" height="20" viewBox="0 0 36 36" fill="none"><polygon points="18,3 30,10 30,26 18,33 6,26 6,10" stroke="#c084fc" stroke-width="2.4" fill="rgba(168,85,247,0.2)"/><circle cx="18" cy="18" r="4.5" fill="#bef264"/></svg>',
      kind: 'npu',
      brain: brainMatch,
      saved,
    };
  }
  if (known) {
    return { ...known, label: saved ? saved.label : known.label, saved };
  }
  if (alias.includes('mesh-map') || alias.includes('map')) {
    return { label: saved ? saved.label : 'Bifrost Mesh Map', role: 'RF & RNS Live Map', desc: 'Live Reticulum, MeshCore & Meshtastic node map served over Zero-IP.', col: '#14b8a6', glow: 'rgba(20,184,166,0.42)', iconHtml: '<span style="font-size:17px;">🗺️</span>', kind: 'app', saved };
  }
  if (alias.includes('esp32') || alias.includes('lora') || alias.includes('nano')) {
    return { label: saved ? saved.label : p.alias, role: 'Hardware Spark · RF/IoT', desc: 'Zero-IP bridged ESP32 / LoRa hardware node announcing over Reticulum.', col: '#38bdf8', glow: 'rgba(56,189,248,0.42)', iconHtml: '<svg width="20" height="20" viewBox="0 0 36 36" fill="none"><rect x="10" y="10" width="16" height="16" rx="3" stroke="#38bdf8" stroke-width="2.2" fill="rgba(56,189,248,0.16)"/><circle cx="18" cy="18" r="3.5" fill="#bef264"/><path d="M14 5v5M22 5v5M14 26v5M22 26v5M5 14h5M5 22h5M26 14h5M26 22h5" stroke="#7dd3fc" stroke-width="2" stroke-linecap="round"/></svg>', kind: 'spark', saved };
  }
  if (alias.includes('npu') || alias.includes('llm') || alias.includes('ollama')) {
    return { label: saved ? saved.label : p.alias, role: 'Local AI Node', desc: 'Sovereign local LLM inference peer reachable over Reticulum.', col: '#c084fc', glow: 'rgba(192,132,252,0.45)', iconHtml: '<svg width="20" height="20" viewBox="0 0 36 36" fill="none"><polygon points="18,3 30,10 30,26 18,33 6,26 6,10" stroke="#c084fc" stroke-width="2.4" fill="rgba(168,85,247,0.2)"/><circle cx="18" cy="18" r="4.5" fill="#bef264"/></svg>', kind: 'npu', saved };
  }
  return { label: saved ? saved.label : p.alias, role: 'Reticulum Ghost Node', desc: 'End-to-end encrypted Zero-IP Ghost server on your Reticulum mesh.', col: '#84cc16', glow: 'rgba(132,204,22,0.42)', iconHtml: '<span style="font-size:17px;">📡</span>', kind: 'app', saved };
}

function renderRightNodeRail(peers) {
  const container = document.getElementById('rail-nodes');
  const lbl = document.getElementById('rail-nodes-lbl');
  if (!container) return;
  const list = Array.isArray(peers) ? peers : [];
  if (lbl) lbl.textContent = list.length ? `NODES · ${list.length}` : 'NODES';
  if (!list.length) {
    container.innerHTML = `
      <button type="button" class="rail-orb" style="--orb-col:#f59e0b;--orb-glow:rgba(245,158,11,0.38);" onclick="openInspector('overview')" title="No mesh nodes online yet — click to inspect relays">
        <span style="font-size:16px;opacity:0.75;">📡</span>
      </button>
    `;
    return;
  }
  container.innerHTML = list.map((p, idx) => {
    const meta = describePeerNode(p);
    return `
      <button type="button" class="rail-orb" data-node-idx="${idx}" style="--orb-col:${meta.col};--orb-glow:${meta.glow};"
        onmouseenter="openNodeFlyout(${idx}, this)" onmouseleave="scheduleCloseFlyout()" onclick="openNodeFlyout(${idx}, this, true)">
        ${meta.iconHtml}
        <span class="rail-orb-pip ${p.active ? '' : 'waiting'}"></span>
      </button>
    `;
  }).join('');
}

function openNodeFlyout(idx, anchorEl, pin = false) {
  const p = (latestPeers || [])[idx];
  const fly = document.getElementById('rail-flyout');
  if (!p || !fly) return;
  cancelCloseFlyout();
  if (pin) flyoutPinned = true;
  document.querySelectorAll('.rail-orb.focused').forEach(o => o.classList.remove('focused'));
  if (anchorEl) anchorEl.classList.add('focused');

  const meta = describePeerNode(p);
  const dest = meta.saved ? meta.saved.petname : p.hash;
  const fullUri = `bifrost://${p.hash}/`;
  const shortHash = `${(p.hash || '').slice(0, 10)}…${(p.hash || '').slice(-6)}`;
  const isPinnedOnLeft = (latestBookmarks || []).some(b => b && b.uri && b.uri.toLowerCase().includes((p.hash || '').toLowerCase()));
  const pinIcon = meta.kind === 'spark' ? '🔌' : (meta.kind === 'forge' ? '⚒️' : (meta.kind === 'gua' ? '🌐' : (meta.kind === 'asg' ? '⚡' : '🗺️')));
  const copyBtnId = 'fly-copy-' + idx;

  fly.style.borderColor = meta.col;
  fly.style.boxShadow = `0 22px 58px rgba(0,0,0,0.78), 0 0 28px ${meta.glow}`;
  fly.style.setProperty('--fly-col', meta.col);
  fly.style.setProperty('--fly-glow', meta.glow);

  const pinButtonHtml = meta.kind === 'npu'
    ? (meta.brain
        ? `${meta.brain.preferred
              ? `<button type="button" class="fly-cta" onclick="preferBrain('auto', ${idx})">★ Pinned Primary (Switch to Auto-Route)</button>`
              : `<button type="button" class="fly-cta primary" onclick="preferBrain('${escHtml(p.hash)}', ${idx})">★ Pin ${escHtml(meta.brain.callsign)} as Primary Brain</button>`}
           <div class="fly-row-btns" style="margin-top:2px;">
             ${['ALPHA', 'BRAVO', 'CHARLIE', 'DELTA'].map(c =>
               `<button type="button" class="btn-sm ${meta.brain.callsign === c ? '' : 'holo'} mono" style="padding:4px 6px;font-size:10px;" onclick="renameBrainCallsign('${escHtml(p.hash)}', '${c}', ${idx})">${c}</button>`
             ).join('')}
           </div>`
        : `<button type="button" class="fly-cta" onclick="closeFlyout(); openInspector('security');">🔑 Local AI Key &amp; Reasoning Settings</button>`)
    : `<button type="button" class="fly-cta ${isPinnedOnLeft ? '' : 'primary'}" onclick="toggleBookmarkPin('${escHtml(meta.label)}', '${escHtml(fullUri)}', '${escHtml(pinIcon)}', ${idx})">
        ${isPinnedOnLeft ? '✓ On Left App Bar (Click to Unpin)' : '＋ Pin to Left App Bar'}
      </button>`;

  const quickOpenLink = meta.kind === 'npu'
    ? `<button type="button" onclick="closeFlyout(); document.getElementById('omni-input').focus();">Focus AI Chat ↗</button>`
    : `<a href="bifrost://${escHtml(dest)}/">Open App ↗</a>`;

  const nodeSkill = (latestAppSkills || []).find(s => (s.peer_hash || '').toLowerCase() === (p.hash || '').toLowerCase());
  const nodeSkillHtml = nodeSkill
    ? `<div class="mono" style="font-size:10.5px;padding:6px 8px;border-radius:8px;background:rgba(56,189,248,0.10);border:1px solid rgba(56,189,248,0.34);color:#bae6fd;">
        🔌 Ghost-MCP · <strong>${(nodeSkill.tools || []).length} live tools</strong> → Attached to <strong style="color:#bef264;">@${escHtml(nodeSkill.assigned_bot.toUpperCase())}</strong>
      </div>`
    : '';

  fly.innerHTML = `
    <div class="fly-head">
      <div class="fly-avatar">${meta.iconHtml}</div>
      <div style="min-width:0;">
        <div class="fly-title">${escHtml(meta.label)}</div>
        <div class="fly-sub">${escHtml(meta.role)} · ${p.active ? 'X25519 LIVE' : 'LINKING'}</div>
      </div>
    </div>
    <div class="fly-desc">${escHtml(meta.desc)}</div>
    ${nodeSkillHtml}
    <div class="fly-stats mono">
      <div class="fly-stat"><div class="fly-stat-lbl">REQS</div><div class="fly-stat-val">${p.requests}</div></div>
      <div class="fly-stat"><div class="fly-stat-lbl">WIRE</div><div class="fly-stat-val">${(p.wire_bytes / 1024).toFixed(1)} KB</div></div>
      <div class="fly-stat"><div class="fly-stat-lbl">CHUNKS</div><div class="fly-stat-val">${p.chunks_rx}</div></div>
    </div>
    <div class="fly-addr-row mono">
      <span style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">${meta.saved ? `@${escHtml(meta.saved.petname)} · ` : ''}bifrost://${escHtml(shortHash)}/</span>
      <button type="button" class="fly-copy-btn mono" id="${copyBtnId}" onclick="copyFlyoutAddr('${escHtml(fullUri)}', '${copyBtnId}')">Copy</button>
    </div>
    <div class="fly-actions">
      ${pinButtonHtml}
      <div class="fly-row-btns">
        <button type="button" class="btn-sm holo mono" onclick="closeFlyout(); openContacts('${escHtml(p.hash)}', '${escHtml(meta.label)}')">${meta.saved ? '✎ PETNAME' : '＋ PETNAME'}</button>
        <button type="button" class="btn-sm amber mono" onclick="inspectNodeInDeepView('${escHtml(p.hash)}')">⚡ INSPECT</button>
      </div>
    </div>
    <div class="fly-foot-link">
      <span class="mono" style="font-size:10px;">NODE INFO &amp; SETTINGS</span>
      ${quickOpenLink}
    </div>
  `;
  positionFlyoutNear(anchorEl);
}

document.addEventListener('click', (ev) => {
  const fly = document.getElementById('rail-flyout');
  const rail = document.getElementById('right-rail-wrap');
  const pill = document.getElementById('active-agent-pill');
  if (!fly || !fly.classList.contains('open')) return;
  if (fly.contains(ev.target) || (rail && rail.contains(ev.target)) || (pill && pill.contains(ev.target))) return;
  closeFlyout();
});
document.addEventListener('keydown', (ev) => {
  if (ev.key === 'Escape') closeFlyout();
});

let qrStream = null;
let qrScanTimer = null;

function openQrScanner() {
  document.getElementById('qr-backdrop').classList.add('open');
  const st = document.getElementById('qr-status');
  if (st) { st.style.color = 'var(--lime)'; st.textContent = 'Ready — click START CAMERA, upload/paste a QR image (Ctrl+V / Cmd+V), or scan via USB.'; }
  setTimeout(() => { const m = document.getElementById('qr-manual-input'); if (m) m.focus(); }, 60);
}

function stopQrCamera() {
  if (qrScanTimer) { clearInterval(qrScanTimer); qrScanTimer = null; }
  if (qrStream) {
    try { qrStream.getTracks().forEach(t => t.stop()); } catch (_) {}
    qrStream = null;
  }
  const v = document.getElementById('qr-video');
  const ph = document.getElementById('qr-placeholder');
  const btn = document.getElementById('qr-cam-btn');
  if (v) { v.srcObject = null; v.style.display = 'none'; }
  if (ph) ph.style.display = 'block';
  if (btn) btn.textContent = '🎥 START CAMERA';
}

function closeQrScanner() {
  stopQrCamera();
  document.getElementById('qr-backdrop').classList.remove('open');
}

function handleDecodedQrPayload(raw) {
  const txt = (raw || '').trim();
  const st = document.getElementById('qr-status');
  if (!txt) return false;
  const hybrid = txt.match(/#ip=([^\s]+)/i);
  if (hybrid && hybrid[1]) {
    const dest = 'ironpass://' + hybrid[1].replace(/^\/+/, '');
    if (st) { st.style.color = 'var(--lime)'; st.textContent = `✓ HYBRID #ip= DETECTED — Stripping HTTPS locally → ${dest}`; }
    stopQrCamera();
    setTimeout(() => { window.location.href = dest; }, 350);
    return true;
  }
  if (/^bifrost-pair:\/\//i.test(txt)) {
    if (st) { st.style.color = 'var(--lime)'; st.textContent = '✓ BIFROST REALM PAIR QR DETECTED — Syncing relays, dock & nodes...'; }
    closeQrScanner();
    openContacts();
    importPairLink(txt);
    return true;
  }
  if (/^bifrost-card:\/\//i.test(txt)) {
    closeQrScanner();
    openContacts();
    const det = document.getElementById('manual-node-details');
    if (det) det.open = true;
    document.getElementById('cb-card').value = txt;
    parseInviteCardInput();
    return true;
  }
  if (/^(ironpass|bifrost|citadel):\/\//i.test(txt)) {
    if (st) { st.style.color = 'var(--lime)'; st.textContent = `✓ OPENING ZERO-IP URI → ${txt}`; }
    stopQrCamera();
    setTimeout(() => { window.location.href = txt; }, 250);
    return true;
  }
  if (/^[0-9a-f]{32}(\/.*)?$/i.test(txt)) {
    const dest = 'bifrost://' + (txt.includes('/') ? txt : txt + '/');
    if (st) { st.style.color = 'var(--lime)'; st.textContent = `✓ 128-BIT HASH → ${dest}`; }
    stopQrCamera();
    setTimeout(() => { window.location.href = dest; }, 250);
    return true;
  }
  if (st) { st.style.color = 'var(--amber)'; st.textContent = `Decoded non-Reticulum QR (blocked by Ghost isolation): ${txt}`; }
  return false;
}

function submitQrManual() {
  const inp = document.getElementById('qr-manual-input');
  const val = (inp.value || '').trim();
  if (!val) return;
  if (handleDecodedQrPayload(val)) inp.value = '';
}

async function toggleQrCamera() {
  if (qrStream) { stopQrCamera(); return; }
  const st = document.getElementById('qr-status');
  const v = document.getElementById('qr-video');
  const ph = document.getElementById('qr-placeholder');
  const btn = document.getElementById('qr-cam-btn');
  if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
    if (st) { st.style.color = 'var(--amber)'; st.textContent = 'WebView camera API unavailable on custom scheme — use 🖼️ UPLOAD QR IMAGE, paste a screenshot (Ctrl+V/Cmd+V), or USB scanner!'; }
    return;
  }
  if (st) { st.style.color = 'var(--muted)'; st.textContent = 'Requesting local webcam...'; }
  try {
    qrStream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: 'environment' }, audio: false });
    v.srcObject = qrStream;
    v.style.display = 'block';
    if (ph) ph.style.display = 'none';
    if (btn) btn.textContent = '⏹ STOP CAMERA';
    if (st) { st.style.color = 'var(--lime)'; st.textContent = 'Camera LIVE — hold printed Hybrid #ip= or ironpass:// QR inside the frame...'; }
    const canvas = document.getElementById('qr-canvas');
    const ctx = canvas.getContext('2d', { willReadFrequently: true });
    qrScanTimer = setInterval(() => {
      if (!v || v.readyState < 2 || !window.jsQR) return;
      canvas.width = v.videoWidth || 640;
      canvas.height = v.videoHeight || 480;
      ctx.drawImage(v, 0, 0, canvas.width, canvas.height);
      const imgData = ctx.getImageData(0, 0, canvas.width, canvas.height);
      const code = window.jsQR(imgData.data, imgData.width, imgData.height, { inversionAttempts: 'attemptBoth' });
      if (code && code.data) {
        handleDecodedQrPayload(code.data);
      }
    }, 150);
  } catch (err) {
    if (st) { st.style.color = 'var(--amber)'; st.textContent = `Camera blocked (${err.message || err}) — use 🖼️ UPLOAD QR IMAGE or paste a screenshot (Ctrl+V / Cmd+V)!`; }
  }
}

function decodeQrFromBlob(blob) {
  const st = document.getElementById('qr-status');
  if (!blob || !window.jsQR) return;
  const url = URL.createObjectURL(blob);
  const img = new Image();
  img.onload = () => {
    try {
      const canvas = document.getElementById('qr-canvas');
      const ctx = canvas.getContext('2d', { willReadFrequently: true });
      canvas.width = img.naturalWidth || img.width;
      canvas.height = img.naturalHeight || img.height;
      ctx.drawImage(img, 0, 0);
      const imgData = ctx.getImageData(0, 0, canvas.width, canvas.height);
      const code = window.jsQR(imgData.data, imgData.width, imgData.height, { inversionAttempts: 'attemptBoth' });
      if (code && code.data) {
        handleDecodedQrPayload(code.data);
      } else if (st) {
        st.style.color = 'var(--danger)';
        st.textContent = 'No QR code detected in that image — try a tighter crop or higher contrast.';
      }
    } finally {
      URL.revokeObjectURL(url);
    }
  };
  img.src = url;
}

function decodeQrImageFile(ev) {
  const f = ev.target && ev.target.files && ev.target.files[0];
  if (f) decodeQrFromBlob(f);
  if (ev.target) ev.target.value = '';
}

window.addEventListener('paste', (ev) => {
  const bd = document.getElementById('qr-backdrop');
  if (!bd || !bd.classList.contains('open')) return;
  const items = (ev.clipboardData && ev.clipboardData.items) || [];
  for (const it of items) {
    if (it.type && it.type.startsWith('image/')) {
      const blob = it.getAsFile();
      if (blob) { ev.preventDefault(); decodeQrFromBlob(blob); return; }
    }
  }
});

let latestPairToken = '';

async function loadPairBundle() {
  const box = document.getElementById('pair-qr-box');
  const meta = document.getElementById('pair-meta');
  try {
    const r = await fetch(`/api/pair/export?_t=${Date.now()}`);
    const d = await r.json();
    if (d && d.ok) {
      latestPairToken = d.token || '';
      if (box && d.qr_svg) {
        const uri = 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(d.qr_svg);
        box.innerHTML = `<img src="${uri}" alt="BIFROST Pair QR" style="width:220px;height:220px;display:block;image-rendering:pixelated;" />`;
      }
      if (meta) meta.textContent = `Bundles ${d.relay_count || 0} relay(s) · ${d.node_count || 0} saved node(s) · ${d.bookmark_count || 0} dock app(s)`;
    }
  } catch (e) {
    if (meta) meta.textContent = `QR unavailable: ${e}`;
  }
}

async function copyPairLink() {
  if (!latestPairToken) await loadPairBundle();
  if (!latestPairToken) return;
  const ok = await copyTextSafe(latestPairToken);
  const btn = document.getElementById('copy-pair-btn');
  if (btn) {
    btn.textContent = ok ? '✓ PAIR LINK COPIED!' : '📋 COPY PAIR LINK';
    setTimeout(() => { btn.textContent = '📋 COPY PAIR LINK'; }, 2200);
  }
}

async function importPairLink(overrideToken = '') {
  const inp = document.getElementById('pair-import-input');
  const msg = document.getElementById('pair-import-msg');
  const token = (overrideToken || (inp ? inp.value : '') || '').trim();
  if (!token) return;
  if (msg) { msg.style.color = 'var(--muted)'; msg.textContent = 'Pairing BIFROST Realm...'; }
  try {
    const r = await fetch(`/api/pair/import?token=${encodeURIComponent(token)}&_t=${Date.now()}`);
    const d = await r.json();
    if (!d.ok) {
      if (msg) { msg.style.color = 'var(--danger)'; msg.textContent = d.error || 'Invalid pair link.'; }
      return;
    }
    if (inp) inp.value = '';
    if (msg) {
      msg.style.color = 'var(--lime)';
      msg.textContent = `✓ Paired! Connected ${d.relays_total || 0} relay(s), imported ${d.nodes_added || 0} node(s) & ${d.bookmarks_saved || 0} dock app(s).`;
    }
    refreshContacts();
    refreshPeers();
    loadPairBundle();
  } catch (e) {
    if (window.ipc && window.ipc.postMessage) {
      window.ipc.postMessage(JSON.stringify({ cmd: 'import_pair', token }));
      if (inp) inp.value = '';
      if (msg) { msg.style.color = 'var(--lime)'; msg.textContent = '✓ Paired via native IPC! Connecting relays...'; }
      setTimeout(() => { refreshContacts(); refreshPeers(); loadPairBundle(); }, 500);
    } else if (msg) {
      msg.style.color = 'var(--danger)';
      msg.textContent = `Pairing error: ${e}`;
    }
  }
}

function openContacts(prefillHash = '', prefillLabel = '') {
  document.getElementById('contacts-backdrop').classList.add('open');
  if (prefillHash) {
    const det = document.getElementById('manual-node-details');
    if (det) det.open = true;
    document.getElementById('cb-hash').value = prefillHash;
    const existing = findContactByHash(prefillHash);
    if (existing) {
      document.getElementById('cb-petname').value = existing.petname || '';
      document.getElementById('cb-label').value = existing.label || '';
      document.getElementById('cb-notes').value = existing.notes || '';
    } else {
      document.getElementById('cb-label').value = prefillLabel || '';
      const slug = (prefillLabel || prefillHash.slice(0, 8)).toLowerCase().replace(/[^a-z0-9-_]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 20);
      document.getElementById('cb-petname').value = slug;
      document.getElementById('cb-notes').value = '';
    }
    document.getElementById('cb-msg').textContent = 'Review short name & click Save.';
    setTimeout(() => {
      const det = document.getElementById('manual-node-details');
      if (det && det.scrollIntoView) det.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
    }, 60);
  } else {
    loadPairBundle();
  }
  refreshContacts();
}
function closeContacts() {
  document.getElementById('contacts-backdrop').classList.remove('open');
}

function parseInviteCardInput() {
  const raw = (document.getElementById('cb-card').value || '').trim();
  if (!raw) return;
  if (raw.startsWith('bifrost-card://')) {
    const body = raw.slice('bifrost-card://'.length);
    const [mainPart, qPart] = body.split('?');
    const idPart = mainPart.split('/')[0] || '';
    if (idPart.includes('@')) {
      const [p, h] = idPart.split('@');
      if (p) document.getElementById('cb-petname').value = p;
      if (h) document.getElementById('cb-hash').value = h;
    } else if (/^[0-9a-f]{32}$/i.test(idPart)) {
      document.getElementById('cb-hash').value = idPart.toLowerCase();
    }
    if (qPart) {
      const params = new URLSearchParams(qPart);
      if (params.get('label')) document.getElementById('cb-label').value = params.get('label');
      if (params.get('notes')) document.getElementById('cb-notes').value = params.get('notes');
    }
    document.getElementById('cb-msg').textContent = 'Invite card parsed — click Save!';
    return;
  }
  const m = raw.match(/([0-9a-f]{32})/i);
  if (m) {
    document.getElementById('cb-hash').value = m[1].toLowerCase();
    document.getElementById('cb-msg').textContent = '32-hex hash extracted — enter a petname & click Save.';
  }
}

async function refreshContacts() {
  try {
    const r = await fetch(`/api/contacts?_t=${Date.now()}`);
    const d = await r.json();
    savedContacts = d.contacts || [];
    const btn = document.getElementById('contacts-btn');
    if (btn) btn.textContent = '⚡ Pair';
    renderContactsList();
  } catch (e) {
    console.warn('contacts refresh error', e);
  }
}

function makeInviteCard(c) {
  const params = new URLSearchParams();
  if (c.label) params.set('label', c.label);
  if (c.notes) params.set('notes', c.notes);
  if (c.scheme && c.scheme !== 'bifrost') params.set('scheme', c.scheme);
  const pathPart = c.path && c.path !== '/' ? c.path : '';
  return `bifrost-card://${c.petname}@${c.hash}${pathPart}?${params.toString()}`;
}

async function copyInviteCard(petname) {
  const c = findContactByPetname(petname);
  if (!c) return;
  const card = makeInviteCard(c);
  const msg = document.getElementById('cb-msg');
  const ok = await copyTextSafe(card);
  if (msg) {
    msg.style.color = 'var(--lime)';
    msg.textContent = ok ? `Copied invite card for @${c.petname}!` : card;
  }
}

async function saveContact() {
  const msg = document.getElementById('cb-msg');
  if ((document.getElementById('cb-card').value || '').trim() && !(document.getElementById('cb-hash').value || '').trim()) {
    parseInviteCardInput();
  }
  const params = new URLSearchParams();
  const card = (document.getElementById('cb-card').value || '').trim();
  const petname = (document.getElementById('cb-petname').value || '').trim();
  const label = (document.getElementById('cb-label').value || '').trim();
  const hash = (document.getElementById('cb-hash').value || '').trim();
  const notes = (document.getElementById('cb-notes').value || '').trim();
  if (card) params.set('card', card);
  if (petname) params.set('petname', petname);
  if (label) params.set('label', label);
  if (hash) params.set('hash', hash);
  if (notes) params.set('notes', notes);
  params.set('_t', String(Date.now()));
  msg.style.color = 'var(--muted)';
  msg.textContent = 'Saving...';
  try {
    const r = await fetch(`/api/contacts/save?${params.toString()}`);
    const d = await r.json();
    if (!d.ok) {
      msg.style.color = 'var(--danger)';
      msg.textContent = d.error || 'Could not save contact.';
      return;
    }
    savedContacts = d.contacts || [];
    const cbtn = document.getElementById('contacts-btn');
    if (cbtn) cbtn.textContent = '⚡ Pair';
    document.getElementById('cb-card').value = '';
    document.getElementById('cb-petname').value = '';
    document.getElementById('cb-label').value = '';
    document.getElementById('cb-hash').value = '';
    document.getElementById('cb-notes').value = '';
    msg.style.color = 'var(--lime)';
    msg.textContent = `Saved locally (${savedContacts.length} contacts in ~/.config/bifrost/contacts.json).`;
    renderContactsList();
    refreshPeers();
  } catch (e) {
    if (window.ipc && window.ipc.postMessage) {
      window.ipc.postMessage(JSON.stringify({ cmd: 'save_contact', card, petname, label, hash, notes }));
      ['cb-card','cb-petname','cb-label','cb-hash','cb-notes'].forEach(id => document.getElementById(id).value = '');
      msg.style.color = 'var(--lime)';
      msg.textContent = 'Saved via native IPC (~/.config/bifrost/contacts.json).';
      setTimeout(() => { refreshContacts(); refreshPeers(); }, 200);
    } else {
      msg.style.color = 'var(--danger)';
      msg.textContent = `Save error: ${e}`;
    }
  }
}

async function deleteContact(petname) {
  try {
    const r = await fetch(`/api/contacts/delete?petname=${encodeURIComponent(petname)}&_t=${Date.now()}`);
    const d = await r.json();
    if (d.ok) {
      savedContacts = d.contacts || [];
      const cbtn = document.getElementById('contacts-btn');
      if (cbtn) cbtn.textContent = '⚡ Pair';
      renderContactsList();
      refreshPeers();
    }
  } catch (e) {
    if (window.ipc && window.ipc.postMessage) {
      window.ipc.postMessage(JSON.stringify({ cmd: 'delete_contact', petname }));
      setTimeout(() => { refreshContacts(); refreshPeers(); }, 200);
    } else {
      const msg = document.getElementById('cb-msg');
      if (msg) { msg.style.color = 'var(--danger)'; msg.textContent = `Delete error: ${e}`; }
    }
  }
}

function renderContactsList() {
  const el = document.getElementById('contacts-list');
  if (!el) return;
  if (!savedContacts.length) {
    el.innerHTML = `<div class="peer-card"><div class="mono" style="font-size:12px;color:var(--muted);">No saved contacts yet. Add one above or click "+ SAVE CONTACT" on any peer in NODES.</div></div>`;
    return;
  }
  const activeHashes = new Set((latestPeers || []).filter(p => p.active).map(p => p.hash));
  el.innerHTML = savedContacts.map(c => {
    const online = activeHashes.has(c.hash);
    const scheme = c.scheme || 'bifrost';
    const path = c.path || '/';
    const petUri = `${scheme}://${c.petname}${path}`;
    return `
      <div class="peer-card">
        <div style="display:flex; justify-content:space-between; align-items:center; gap:8px;">
          <h3>${escHtml(c.label || c.petname)}</h3>
          <span class="status-chip ${online ? 'online' : 'waiting'} mono" style="padding:3px 8px;font-size:10px;">
            ${online ? 'ONLINE' : 'SAVED'}
          </span>
        </div>
        <div class="hash-box mono" style="color:#d9f99d; border-color:rgba(132,204,22,0.3);">
          ${escHtml(petUri)} <span style="color:var(--muted);">→ ${escHtml(c.hash.slice(0, 12))}…${escHtml(c.hash.slice(-6))}</span>
        </div>
        ${c.notes ? `<div style="font-size:11px; color:var(--muted);">${escHtml(c.notes)}</div>` : ''}
        <div class="card-actions">
          <button class="btn-sm mono" onclick="window.location.href='${escHtml(petUri)}'">OPEN ${escHtml('@' + c.petname)}</button>
          <button class="btn-sm holo mono" onclick="copyInviteCard('${escHtml(c.petname)}')">📋 COPY INVITE CARD</button>
          <button class="btn-sm amber mono" onclick="deleteContact('${escHtml(c.petname)}')">✕</button>
        </div>
      </div>
    `;
  }).join('');
}

async function addRelayPeer() {
  const inp = document.getElementById('relay-addr-input');
  const msg = document.getElementById('relay-msg');
  const addr = (inp.value || '').trim();
  if (!addr) return;
  if (!addr.includes(':')) {
    msg.style.color = 'var(--danger)';
    msg.textContent = 'Include port, e.g. 203.0.113.10:14290';
    return;
  }
  msg.style.color = 'var(--muted)';
  msg.textContent = `Dialing ${addr}...`;
  try {
    const r = await fetch(`/api/relays/add?addr=${encodeURIComponent(addr)}&_t=${Date.now()}`);
    const d = await r.json();
    if (!d.ok) { msg.style.color = 'var(--danger)'; msg.textContent = d.error || 'Could not add relay.'; return; }
    inp.value = '';
    msg.style.color = 'var(--lime)';
    msg.textContent = `Connected & saved ${addr} — waiting for peer announces (~2s)...`;
    refreshPeers();
  } catch (e) {
    if (window.ipc && window.ipc.postMessage) {
      window.ipc.postMessage(JSON.stringify({ cmd: 'add_relay', addr }));
      inp.value = '';
      msg.style.color = 'var(--lime)';
      msg.textContent = `Connected & saved ${addr} via native IPC — waiting for peers (~2s)...`;
      setTimeout(refreshPeers, 400);
    } else {
      msg.style.color = 'var(--danger)';
      msg.textContent = `Relay error: ${e}`;
    }
  }
}

async function removeRelayPeer(addr) {
  try {
    await fetch(`/api/relays/remove?addr=${encodeURIComponent(addr)}&_t=${Date.now()}`);
    const msg = document.getElementById('relay-msg');
    if (msg) { msg.style.color = 'var(--amber)'; msg.textContent = `Removed ${addr} from saved relays (takes effect next launch).`; }
    refreshPeers();
  } catch (_) {
    if (window.ipc && window.ipc.postMessage) {
      window.ipc.postMessage(JSON.stringify({ cmd: 'remove_relay', addr }));
      setTimeout(refreshPeers, 250);
    }
  }
}

async function clearEncCache() {
  const info = document.getElementById('enc-cache-info');
  if (info) info.textContent = 'Clearing encrypted asset cache...';
  try {
    const r = await fetch(`/api/cache/clear?_t=${Date.now()}`);
    const d = await r.json();
    if (info) info.textContent = `Cleared ${d.removed || 0} files · 0.0 MB encrypted on disk`;
    refreshPeers();
  } catch (_) {
    if (window.ipc && window.ipc.postMessage) {
      window.ipc.postMessage(JSON.stringify({ cmd: 'clear_cache' }));
      if (info) info.textContent = 'Cleared via native IPC.';
      setTimeout(refreshPeers, 250);
    }
  }
}

window.__meshFilter = 'all';
function setMeshFilter(cat) {
  window.__meshFilter = cat || 'all';
  ['all', 'spark', 'ai', 'site', 'app'].forEach(k => {
    const el = document.getElementById('tile-' + k);
    if (el) el.classList.toggle('active', k === window.__meshFilter || (k === 'app' && window.__meshFilter === 'asgaard'));
  });
  refreshPeers();
}

async function refreshPeers() {
  try {
    const r = await fetch(`/api/peers?_t=${Date.now()}`);
    const d = await r.json();
    if (d.llm_hash) llmHash = d.llm_hash;
    if (d.llm_model) llmModel = d.llm_model;
    if (d.client_id) {
      myClientId = d.client_id;
      const cidEl = document.getElementById('my-client-id');
      if (cidEl) { cidEl.value = d.client_id; cidEl.textContent = d.client_id; }
      const secCidEl = document.getElementById('sec-client-id');
      if (secCidEl) { secCidEl.value = d.client_id; secCidEl.textContent = d.client_id; }
    }
    const relayHealth = d.relay_health || [];
    latestRelayHealth = relayHealth;
    latestBridges = d.bridges || [];
    latestBrains = d.brains || [];
    latestOfflineMode = Boolean(d.offline_mode);
    latestAppSkills = d.app_skills || [];
    latestSituation = d.situation || null;
    latestBookmarks = d.bookmarks || [];
    renderBridgesList(latestBridges);
    renderBrainsFleet(latestBrains);
    if (d.knowledge) renderKnowledgeVault(d.knowledge);
    const offBtn = document.getElementById('offline-mode-btn');
    const offDesc = document.getElementById('offline-mode-desc');
    if (offBtn) {
      offBtn.textContent = latestOfflineMode ? '📡 GO ONLINE' : '✈ GO OFFLINE';
      offBtn.className = latestOfflineMode ? 'btn-sm mono' : 'btn-sm holo mono';
    }
    if (offDesc) {
      offDesc.textContent = latestOfflineMode
        ? 'Air-Gap Active — remote relays & Port-443 bridges paused (local tools & home brain only).'
        : 'Online — direct relays & Port-443 Travel Bridges active.';
    }
    const keyChip = document.getElementById('llm-key-chip');
    if (keyChip) {
      if (d.llm_key_configured) {
        keyChip.className = 'status-chip online mono';
        keyChip.textContent = '✓ CONFIGURED';
      } else {
        keyChip.className = 'status-chip waiting mono';
        keyChip.textContent = 'NOT SET';
      }
    }

    const relaysEl = document.getElementById('relays-list');
    if (relaysEl) {
      const relays = d.relays || [];
      if (!relays.length) {
        relaysEl.innerHTML = '<div class="mono" style="font-size:11px;color:var(--muted);">No relays configured yet. Add one below or scan a Pair QR.</div>';
      } else {
        const healthByAddr = new Map(relayHealth.map(x => [x.addr, x]));
        relaysEl.innerHTML = relays.map(addr => {
          const rh = healthByAddr.get(addr);
          const ok = rh && rh.reachable;
          const scopeLbl = rh ? (rh.scope === 'lan' ? 'LAN' : 'WAN') : 'RELAY';
          const statusTxt = rh ? (ok ? `${rh.latency_ms || 1} ms` : (rh.status || 'unreachable')) : 'checking...';
          const detailTxt = rh && rh.detail ? rh.detail : '';
          return `
            <div style="display:flex;flex-direction:column;gap:3px;padding:7px 9px;border-radius:8px;background:rgba(2,8,5,0.88);border:1px solid ${ok ? 'rgba(132,204,22,0.38)' : 'rgba(245,158,11,0.32)'};">
              <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;">
                <span class="sit-relay-left mono" style="font-size:11px;color:#e0f2fe;">
                  <span class="sit-dot ${ok ? 'ok' : 'fail'}"></span>
                  <span>${escHtml(addr)}</span>
                  <span class="sit-scope">${scopeLbl}</span>
                </span>
                <span style="display:inline-flex;align-items:center;gap:8px;">
                  <span class="mono" style="font-size:10px;font-weight:700;color:${ok ? '#bef264' : '#fcd34d'};">${escHtml(statusTxt)}</span>
                  <button type="button" onclick="removeRelayPeer('${escHtml(addr)}')" title="Remove relay" style="background:none;border:none;color:#fca5a5;cursor:pointer;font-size:11px;padding:0;">✕</button>
                </span>
              </div>
              ${detailTxt ? `<div style="font-size:10.5px;color:#8ea99a;padding-left:14px;">${escHtml(detailTxt)}</div>` : ''}
            </div>
          `;
        }).join('');
      }
    }
    const ifacEl = document.getElementById('ifac-chip');
    if (ifacEl) {
      if (d.ifac_fingerprint) {
        ifacEl.className = 'status-chip online mono';
        ifacEl.textContent = `🔒 IFAC: ${d.ifac_fingerprint}`;
      } else {
        ifacEl.className = 'status-chip waiting mono';
        ifacEl.textContent = 'IFAC: OFF';
      }
    }
    const secLlm = document.getElementById('sec-llm-info');
    if (secLlm) {
      secLlm.textContent = `Local AI model: ${llmModel} · Peer hash: ${d.llm_hash ? d.llm_hash.slice(0, 12) + '…' : 'auto-detect'}`;
    }
    const cacheEl = document.getElementById('enc-cache-info');
    if (cacheEl && typeof d.cache_files === 'number') {
      const mb = ((d.cache_bytes || 0) / (1024 * 1024)).toFixed(2);
      cacheEl.textContent = `${d.cache_files} encrypted files · ${mb} MB (static JS/CSS/3D twins · <15 ms reload)`;
    }
    const lanEl = document.getElementById('lan-esp32-list');
    const lanDevs = d.lan_devices || [];
    if (lanEl) {
      const peerList = d.peers || [];
      if (!lanDevs.length) {
        lanEl.innerHTML = 'Listening passively on UDP 14299 — flash any ESP32-S3 with <code>BifrostNode.h</code> to auto-detect.';
      } else {
        lanEl.innerHTML = lanDevs.map(dev => {
          const slug = dev.name.toLowerCase().replace(/[^a-z0-9-]+/g, '-');
          const bridged = peerList.find(p => (p.alias || '').toLowerCase().includes(slug));
          const tempTxt = typeof dev.temp_c === 'number' ? `${dev.temp_c.toFixed(1)}°C` : '—';
          const camBadge = dev.has_camera ? ' · 📷 CAM' : '';
          const actionBtn = bridged
            ? `<button class="btn-sm mono" onclick="window.location.href='bifrost://${bridged.hash}/'">🟢 OPEN BIFROST →</button>`
            : `<span style="font-size:10px;color:#fde68a;">Waiting for Ventuno edge bridge...</span>`;
          return `<div style="display:flex;flex-direction:column;gap:5px;padding:8px;margin-top:6px;border-radius:8px;background:rgba(2,8,5,0.85);border:1px solid rgba(56,189,248,0.28);">
            <div style="display:flex;justify-content:space-between;align-items:center;gap:6px;">
              <strong style="color:#fff;display:inline-flex;align-items:center;gap:6px;"><svg width="16" height="16" viewBox="0 0 36 36" fill="none" aria-hidden="true"><rect x="10" y="10" width="16" height="16" rx="3" stroke="#38bdf8" stroke-width="2" fill="rgba(56,189,248,0.16)"/><circle cx="18" cy="18" r="3.5" fill="#bef264"/><path d="M14 5v5M22 5v5M14 26v5M22 26v5M5 14h5M5 22h5M26 14h5M26 22h5" stroke="#7dd3fc" stroke-width="1.8" stroke-linecap="round"/></svg> ${escHtml(dev.name)}</strong>
              <span style="font-size:10px;color:#7dd3fc;">${escHtml(dev.board)}${camBadge}</span>
            </div>
            <div style="font-size:10px;color:var(--muted);">LAN ${escHtml(dev.ip)}:${dev.port} · ${dev.rssi} dBm · ${tempTxt} · MAC ${escHtml(dev.mac)}</div>
            <div>${actionBtn}</div>
          </div>`;
        }).join('');
      }
    }

    const peers = d.peers || [];
    latestPeers = peers;
    latestNodeLocations = d.node_locations || [];
    latestRelaysList = d.relays || [];
    if (hudViewMode === 'geo') renderHudGeoMap();
    renderContactsList();
    renderDock(latestBookmarks, peers);

    const badge = document.getElementById('nodes-count-badge');
    if (badge) badge.textContent = String(peers.length);
    const tabNodes = document.getElementById('insp-tab-nodes');
    if (tabNodes) tabNodes.textContent = `Nodes (${peers.length})`;
    const listenEl = document.getElementById('listen-info');
    if (listenEl) {
      listenEl.textContent = `Identity: ${d.identity} · Listener: ${d.rns_listen || 'outbound-only'}`;
    }

    // Update Overview KV summary cards
    const sit = d.situation || { code: 'checking', total_relays: (d.relays || []).length, reachable_relays: 0, total_nodes: peers.length, ai_online: false };
    const ovRel = document.getElementById('ov-relays');
    if (ovRel) {
      if (!sit.total_relays) { ovRel.textContent = 'None saved'; ovRel.style.color = '#fcd34d'; }
      else if (!sit.checked) { ovRel.textContent = `Checking ${sit.total_relays}...`; ovRel.style.color = '#7dd3fc'; }
      else {
        ovRel.textContent = `${sit.reachable_relays} / ${sit.total_relays} reachable`;
        ovRel.style.color = sit.reachable_relays > 0 ? '#bef264' : '#fcd34d';
      }
    }
    const ovNodes = document.getElementById('ov-nodes');
    if (ovNodes) {
      ovNodes.textContent = `${peers.length} discovered`;
      ovNodes.style.color = peers.length > 0 ? '#bef264' : '#94a3b8';
    }
    const ovAi = document.getElementById('ov-ai');
    if (ovAi) {
      ovAi.textContent = sit.ai_online ? `${llmModel} online` : 'Not linked';
      ovAi.style.color = sit.ai_online ? '#bef264' : '#94a3b8';
    }

    // Update Ghost Ironman / TRON HUD live counts + interactive filter
    function classifyPeer(p) {
      const a = (p.alias || '').toLowerCase();
      if (a.includes('esp32') || a.includes('lora') || a.includes('nano')) return 'spark';
      if (p.hash === llmHash || a.includes('npu') || a.includes('llm')) return 'ai';
      if (p.hash === '7b940270ec9ce7685a533112fd603723' || a.includes('site') || a.includes('sess')) return 'site';
      if (p.hash === 'bf8ac1797077050ed362a74d55e121bb' || a.includes('asgaard') || a.includes('dell') || a.includes('ventuno')) return 'asgaard';
      if (['646f21f37516483534ee65dd42f7d08f', '1e31e16e9cc7e7a2c42a91ddd2282025', '9229b16d5c1b1a3435d842e9a595e1f2'].includes(p.hash) || a.includes('forge') || a.includes('huginn')) return 'app';
      return 'app';
    }
    const sparkCount = new Set([
      ...lanDevs.map(x => (x.name || '').toLowerCase()),
      ...peers.filter(p => classifyPeer(p) === 'spark').map(p => (p.alias || p.hash).toLowerCase())
    ]).size;
    const aiCount = peers.filter(p => classifyPeer(p) === 'ai').length;
    const webCount = peers.filter(p => classifyPeer(p) === 'site').length;
    const appCount = peers.filter(p => classifyPeer(p) === 'app').length;
    const asgCount = peers.filter(p => classifyPeer(p) === 'asgaard').length + (d.relays || []).length;
    const setHud = (id, val) => { const el = document.getElementById(id); if (el) el.textContent = String(val); };
    setHud('hud-count-all', peers.length);
    setHud('hud-count-sparks', sparkCount);
    setHud('hud-count-ai', aiCount);
    setHud('hud-count-web', webCount);
    setHud('hud-count-apps', appCount + asgCount);
    setHud('svg-cnt-sparks', sparkCount);
    setHud('svg-cnt-ai', aiCount);
    setHud('svg-cnt-web', webCount);
    setHud('svg-cnt-apps', appCount);
    setHud('svg-cnt-comp', asgCount);
    const linksEl = document.getElementById('hud-core-links');
    if (linksEl) linksEl.textContent = `${peers.filter(p => p.active).length} LIVE · ${(window.__meshFilter || 'all').toUpperCase()}`;

    const chip = document.getElementById('npu-chip');
    const txt = document.getElementById('npu-status-text');
    const bridgeTag = sit.bridge_active ? ' · 443 Bridge' : '';
    const brainTag = sit.active_brains > 1
      ? `${sit.active_brains} Brains (${sit.primary_brain || 'AUTO'})`
      : (sit.primary_brain ? `${sit.primary_brain} Ready` : 'AI Ready');
    if (chip && txt) {
      if (sit.code === 'offline_manual') {
        chip.className = 'status-chip mesh';
        txt.textContent = 'Offline Mode · Air-Gap (Local Only)';
      } else if (sit.code === 'ready') {
        chip.className = 'status-chip online';
        txt.textContent = `Connected${bridgeTag} · ${brainTag} · ${peers.length} Nodes`;
      } else if (sit.code === 'mesh_no_ai') {
        chip.className = 'status-chip mesh';
        txt.textContent = `Mesh Online${bridgeTag} · ${peers.length} Nodes (AI Offline)`;
      } else if (sit.code === 'relay_listening') {
        chip.className = 'status-chip waiting';
        txt.textContent = `Relay Connected${bridgeTag} · Listening for Nodes...`;
      } else if (sit.code === 'relays_unreachable') {
        chip.className = 'status-chip offline';
        txt.textContent = 'Offline Mode · Relays Unreachable';
      } else if (sit.code === 'setup_needed') {
        chip.className = 'status-chip waiting';
        txt.textContent = 'Setup Needed · Connect a Relay';
      } else {
        chip.className = 'status-chip waiting';
        txt.textContent = 'Checking your relays...';
      }
    }
    renderSituationCard(sit, relayHealth);
    renderStarterPrompts();

    const list = document.getElementById('peers-list');
    const activeFilter = window.__meshFilter || 'all';
    const filteredPeers = activeFilter === 'all'
      ? peers
      : peers.filter(p => {
          const cat = classifyPeer(p);
          return activeFilter === 'app' ? (cat === 'app' || cat === 'asgaard') : (cat === activeFilter);
        });
    if (!filteredPeers.length) {
      list.innerHTML = `<div class="peer-card"><div class="mono" style="font-size:12px;color:var(--muted);">${peers.length ? 'No nodes in this filter. Click ALL NODES or RNS CORE.' : 'Waiting for 0-port Ghost peers to announce...'}</div></div>`;
      return;
    }

    const catMeta = {
      spark:   { txt: 'SPARK',    col: '#38bdf8', bg: 'rgba(56,189,248,0.12)', svg: '<svg width="14" height="14" viewBox="0 0 36 36" fill="none"><rect x="10" y="10" width="16" height="16" rx="3" stroke="#38bdf8" stroke-width="2.2" fill="rgba(56,189,248,0.16)"/><circle cx="18" cy="18" r="3.5" fill="#bef264"/><path d="M14 5v5M22 5v5M14 26v5M22 26v5M5 14h5M5 22h5M26 14h5M26 22h5" stroke="#7dd3fc" stroke-width="2" stroke-linecap="round"/></svg>' },
      ai:      { txt: 'AI BRAIN', col: '#d8b4fe', bg: 'rgba(168,85,247,0.14)', svg: '<svg width="14" height="14" viewBox="0 0 36 36" fill="none"><polygon points="18,3 30,10 30,26 18,33 6,26 6,10" stroke="#c084fc" stroke-width="2.2" fill="rgba(168,85,247,0.18)"/><circle cx="18" cy="18" r="4" fill="#bef264"/></svg>' },
      site:    { txt: 'SITE',     col: '#6ee7b7', bg: 'rgba(16,185,129,0.12)', svg: '<svg width="14" height="14" viewBox="0 0 36 36" fill="none"><circle cx="18" cy="18" r="12" stroke="#10b981" stroke-width="2.2" fill="rgba(16,185,129,0.14)"/><ellipse cx="18" cy="18" rx="5.5" ry="12" stroke="#6ee7b7" stroke-width="1.6"/></svg>' },
      app:     { txt: 'APP',      col: '#fcd34d', bg: 'rgba(245,158,11,0.12)', svg: '<svg width="14" height="14" viewBox="0 0 36 36" fill="none"><rect x="7" y="7" width="9" height="9" rx="2" fill="#fcd34d"/><rect x="20" y="7" width="9" height="9" rx="2" fill="#fcd34d"/><rect x="7" y="20" width="9" height="9" rx="2" fill="#fcd34d"/><rect x="20" y="20" width="9" height="9" rx="2" fill="#38bdf8"/></svg>' },
      asgaard: { txt: 'ASGAARD',  col: '#bae6fd', bg: 'rgba(125,211,252,0.12)', svg: '<svg width="14" height="14" viewBox="0 0 36 36" fill="none"><rect x="6" y="7" width="24" height="16" rx="2.5" stroke="#7dd3fc" stroke-width="2.2" fill="rgba(125,211,252,0.14)"/><path d="M12 27h12M18 23v4" stroke="#7dd3fc" stroke-width="2.2" stroke-linecap="round"/></svg>' },
    };

    list.innerHTML = filteredPeers.map(p => {
      const known = {
        '9229b16d5c1b1a3435d842e9a595e1f2': { label: '🐦‍⬛ Huginn RNS · Dell Ghost (Local P2P)', kind: 'huginn' },
        '1e31e16e9cc7e7a2c42a91ddd2282025': { label: '🐦‍⬛ Huginn RNS · Ventuno-TWO (40 TOPS NPU)', kind: 'huginn' },
        '646f21f37516483534ee65dd42f7d08f': { label: '⚒️ IronPass Forge · Sovereign DPP Studio (Ventuno NPU)', kind: 'forge' },
        '7b940270ec9ce7685a533112fd603723': { label: 'guatemala · Citadel Sessrumnir + C270 + DPPs', kind: 'gua' },
        'bf8ac1797077050ed362a74d55e121bb': { label: 'Ventuno-TWO · Asgaard Enterprise', kind: 'asg' },
        '7c59bece4ec5f6e0dd1a063eca029b30': { label: 'Ventuno-TWO · Qwen3-4B 40 TOPS NPU', kind: 'npu' },
      }[p.hash];
      const saved = findContactByHash(p.hash);
      const pinLoc = (latestNodeLocations || []).find(l => (l.id || '').toLowerCase() === (p.hash || '').toLowerCase());
      const title = saved ? `${saved.label} (@${saved.petname})` : (known ? known.label : p.alias);
      const kind = known ? known.kind : 'other';
      const peerCat = classifyPeer(p);
      const pinBtn = `<button class="btn-sm holo mono" onclick="openPinEditor('${escHtml(p.hash)}', '${escHtml(known ? known.label : p.alias)}', '${escHtml(peerCat)}')">${pinLoc ? '📍 ' + escHtml(pinLoc.region || (pinLoc.lat.toFixed(1) + ',' + pinLoc.lon.toFixed(1))) : '📍 PIN MAP'}</button>`;
      const saveBtn = `<button class="btn-sm holo mono" onclick="closeDrawer(); openContacts('${escHtml(p.hash)}', '${escHtml(known ? known.label : p.alias)}')">${saved ? '✎ EDIT CONTACT' : '＋ SAVE CONTACT'}</button> ${pinBtn}`;
      let actions = '';
      if (kind === 'npu') {
        actions = `<button class="btn-sm mono" onclick="closeDrawer(); document.getElementById('omni-input').focus();">✦ CHAT IN OMNIBOX</button> ${saveBtn}`;
      } else if (kind === 'huginn') {
        actions = `
          <button class="btn-sm holo mono" onclick="window.location.href='bifrost://${saved ? escHtml(saved.petname) : p.hash}/'">🐦‍⬛ OPEN HUGINN CHAT</button>
          ${saveBtn}
        `;
      } else if (kind === 'forge') {
        actions = `
          <button class="btn-sm amber mono" onclick="window.location.href='bifrost://${saved ? escHtml(saved.petname) : p.hash}/'">⚒️ OPEN IRONPASS FORGE</button>
          <button class="btn-sm holo mono" onclick="window.location.href='ironpass://${saved ? escHtml(saved.petname) : p.hash}/dpp/drone-01'">📜 DRONE DPP + LEDGER</button>
          ${saveBtn}
        `;
      } else if (kind === 'gua') {
        actions = `
          <button class="btn-sm mono" onclick="window.location.href='bifrost://${saved ? escHtml(saved.petname) : p.hash}/sess/'">SESSRUMNIR + CAM</button>
          <button class="btn-sm holo mono" onclick="window.location.href='bifrost://${saved ? escHtml(saved.petname) : p.hash}/'">MICROSITE</button>
          <button class="btn-sm amber mono" onclick="window.location.href='ironpass://${saved ? escHtml(saved.petname) : p.hash}/dpp/drone-01'">DRONE DPP</button>
          ${saveBtn}
        `;
      } else {
        actions = `
          <button class="btn-sm mono" onclick="window.location.href='bifrost://${saved ? escHtml(saved.petname) : p.hash}/'">OPEN APP</button>
          <button class="btn-sm amber mono" onclick="window.location.href='ironpass://${saved ? escHtml(saved.petname) : p.hash}/api/status'">JSON PROBE</button>
          ${saveBtn}
        `;
      }
      const cm = catMeta[classifyPeer(p)] || catMeta.app;
      return `
        <div class="peer-card">
          <div style="display:flex; justify-content:space-between; align-items:center; gap:8px;">
            <div style="display:flex; align-items:center; gap:7px; flex-wrap:wrap;">
              <span class="cat-pill mono" style="color:${cm.col};border-color:${cm.col};background:${cm.bg};">${cm.svg}${cm.txt}</span>
              <h3>${escHtml(title)}</h3>
            </div>
            <span class="status-chip ${p.active ? 'online' : 'waiting'} mono" style="padding:3px 8px;font-size:10px;">
              ${p.active ? 'X25519 LIVE' : 'LINKING'}
            </span>
          </div>
          <div class="hash-box mono">bifrost://${p.hash}/</div>
          <div class="stats-row mono">
            <span>Reqs: ${p.requests}</span>
            <span>Wire: ${(p.wire_bytes/1024).toFixed(1)} KB</span>
            <span>Chunks: ${p.chunks_rx}</span>
          </div>
          <div class="card-actions">${actions}</div>
        </div>
      `;
    }).join('');
  } catch (err) {
    document.getElementById('peers-list').innerHTML = `<div class="peer-card"><div class="mono" style="font-size:12px;color:var(--danger);">Error: ${escHtml(err)}</div></div>`;
  }
}

async function probeJson() {
  const target = document.getElementById('dpp-target').value.trim() || 'default';
  const path = document.getElementById('dpp-path').value.trim() || '/api/status';
  const out = document.getElementById('dpp-out');
  out.textContent = `Fetching pure JSON over encrypted Reticulum from ${target}${path}...`;
  try {
    const r = await fetch(`bifrost://home/api/dpp-fetch?target=${encodeURIComponent(target)}&path=${encodeURIComponent(path)}`);
    const d = await r.json();
    out.textContent = JSON.stringify(d, null, 2);
  } catch (e) {
    out.textContent = `Error: ${e}`;
  }
}

// ── OFFLINE TACTICAL VECTOR GEO MAP (0 external tile requests) ────────────────
const GEO_ZOOMS = {
  corridor: { lonMin: -10, lonMax: 66, latMin: 18, latMax: 66 },
  nordic:   { lonMin: 4,   lonMax: 24, latMin: 53.5, latMax: 63.5 },
  gulf:     { lonMin: 48,  lonMax: 60, latMin: 22.0, latMax: 28.0 },
  world:    { lonMin: -165, lonMax: 175, latMin: -52, latMax: 76 },
};
// Simplified low-poly coastline polylines (lon,lat pairs) — 100% offline embedded
const GEO_COASTS = [
  // Scandinavia & Baltics
  [[5,59],[6,62],[10,64],[14,67],[19,70],[28,71],[31,69],[28,66],[24,65],[21,63],[21,60],[25,60],[28,60],[24,59],[21,57],[20,55],[15,54],[10,54],[8,56],[10,58],[12,56],[14,55.4],[16,56],[18,59],[18,62],[20,64],[14,59],[11,59],[8,58],[5,59]],
  // Denmark Jutland + Zealand
  [[8.1,55.5],[8.6,57.1],[10.6,57.7],[10.9,56.3],[10.0,55.0],[8.5,54.9],[8.1,55.5]],
  [[11.1,55.7],[12.6,56.1],[12.5,55.3],[11.5,55.2],[11.1,55.7]],
  // UK & Ireland
  [[-5.5,50.1],[-3,51.4],[-5,54.5],[-5.5,58.5],[-2,58.6],[-1.5,55.5],[1.7,52.5],[1.4,51.1],[-2,50.6],[-5.5,50.1]],
  [[-10,51.5],[-9.5,54.3],[-6,55.2],[-6,52.2],[-10,51.5]],
  // Western & Southern Europe
  [[-9,37],[-9,43],[-2,43.4],[-4.5,48.4],[2,51],[5,53.3],[9,54],[14,54],[20,55],[29,46],[28,41],[24,38],[22,36.5],[19,40],[14,45.5],[16,41],[15,38],[12,41.8],[9,44.4],[5,43.3],[3,42],[0,38.5],[-5.5,36],[-9,37]],
  // Turkey & Levant
  [[26,40],[36,42],[41,41],[44,39],[36,36.8],[35.5,33],[34.5,31.3],[32.5,31.2],[34,36],[27,36.8],[26,40]],
  // Arabian Peninsula & Persian Gulf
  [[34.8,29.5],[39,21.5],[43.3,12.6],[52,15.5],[59.8,22.5],[56.3,26.2],[55.1,25.1],[54.3,24.4],[51.5,24.2],[51.5,26.1],[50.1,26.3],[48.2,29.9],[49.8,30.0],[52,27.5],[56.5,27.1],[61,25.2],[66,25.0]],
  // North & East Africa
  [[-17,15],[-13,28],[-6,35.8],[10.5,37],[11.5,33],[20,32.5],[32.5,31.2],[34.5,27.5],[43.2,11.6],[51,11.5],[41,-2],[35,-24],[20,-34.8],[15,-26],[9,-4],[2,6],[-8,4.5],[-17,15]],
  // Eurasia & Asia (world overview)
  [[31,69],[60,70],[105,76],[140,73],[170,66],[160,55],[140,52],[130,42],[122,37],[121,31],[114,22],[108,16],[103,1.3],[98,16],[88,22],[80,8],[72,20],[66,25]],
  // North America
  [[-165,65],[-140,70],[-95,69],[-65,60],[-55,47],[-70,42],[-81,25],[-97,26],[-87,21],[-78,9],[-92,15],[-110,24],[-124,42],[-135,58],[-165,65]],
  // South America
  [[-78,9],[-62,10],[-50,0],[-35,-6],[-40,-22],[-58,-38],[-68,-55],[-74,-45],[-71,-18],[-81,-5],[-78,9]],
  // Australia
  [[114,-22],[130,-12],[142,-11],[153,-28],[148,-38],[135,-34],[115,-34],[114,-22]],
];

function setHudMode(mode) {
  hudViewMode = mode === 'geo' ? 'geo' : 'topo';
  const topoWrap = document.getElementById('hud-topo-wrap');
  const geoWrap = document.getElementById('hud-geo-wrap');
  const btnT = document.getElementById('hud-mode-topo');
  const btnG = document.getElementById('hud-mode-geo');
  if (topoWrap) topoWrap.style.display = hudViewMode === 'topo' ? '' : 'none';
  if (geoWrap) geoWrap.style.display = hudViewMode === 'geo' ? 'flex' : 'none';
  if (btnT) {
    btnT.style.background = hudViewMode === 'topo' ? '#38bdf8' : 'transparent';
    btnT.style.color = hudViewMode === 'topo' ? '#020805' : '#7dd3fc';
  }
  if (btnG) {
    btnG.style.background = hudViewMode === 'geo' ? '#38bdf8' : 'transparent';
    btnG.style.color = hudViewMode === 'geo' ? '#020805' : '#7dd3fc';
  }
  if (hudViewMode === 'geo') renderHudGeoMap();
}

function setGeoZoom(z) {
  geoZoomKey = GEO_ZOOMS[z] ? z : 'corridor';
  ['corridor', 'nordic', 'gulf', 'world'].forEach(k => {
    const el = document.getElementById('geo-z-' + k);
    if (el) el.style.borderColor = k === geoZoomKey ? '#bef264' : '';
  });
  renderHudGeoMap();
}

function renderHudGeoMap() {
  const svg = document.getElementById('hud-geo-svg');
  if (!svg) return;
  const W = 500, H = 220;
  const box = GEO_ZOOMS[geoZoomKey] || GEO_ZOOMS.corridor;
  const projX = (lon) => ((lon - box.lonMin) / (box.lonMax - box.lonMin)) * W;
  const projY = (lat) => ((box.latMax - lat) / (box.latMax - box.latMin)) * H;

  let html = '';
  // Subtle lat/lon tactical grid
  const step = geoZoomKey === 'world' ? 30 : (geoZoomKey === 'corridor' ? 10 : 2);
  html += '<g stroke="rgba(56,189,248,0.08)" stroke-width="0.8">';
  for (let lo = Math.ceil(box.lonMin / step) * step; lo <= box.lonMax; lo += step) {
    const x = projX(lo).toFixed(1);
    html += `<line x1="${x}" y1="0" x2="${x}" y2="${H}"/>`;
  }
  for (let la = Math.ceil(box.latMin / step) * step; la <= box.latMax; la += step) {
    const y = projY(la).toFixed(1);
    html += `<line x1="0" y1="${y}" x2="${W}" y2="${y}"/>`;
  }
  html += '</g>';

  // Embedded offline coastlines
  html += '<g fill="rgba(20,184,166,0.08)" stroke="rgba(56,189,248,0.28)" stroke-width="1">';
  for (const poly of GEO_COASTS) {
    const pts = poly.map(([lo, la]) => `${projX(lo).toFixed(1)},${projY(la).toFixed(1)}`).join(' ');
    html += `<polyline points="${pts}"/>`;
  }
  html += '</g>';

  // HUD corner brackets
  html += '<path d="M8 18V8h12M492 18V8h-12M8 202v10h12M492 202v10h-12" stroke="#38bdf8" stroke-width="1.3" fill="none" opacity="0.6"/>';

  // Match pinned locations with live peer state
  const peerByHash = new Map((latestPeers || []).map(p => [(p.hash || '').toLowerCase(), p]));
  const relayOk = new Set((latestRelayHealth || []).filter(r => r.reachable).map(r => r.addr));
  const plotted = (latestNodeLocations || []).map(loc => {
    const key = (loc.id || '').toLowerCase();
    const peer = peerByHash.get(key);
    const isRelay = loc.kind === 'relay' || (latestRelaysList || []).includes(loc.id);
    const online = peer ? Boolean(peer.active) : (isRelay ? relayOk.has(loc.id) : true);
    const x = projX(loc.lon);
    const y = projY(loc.lat);
    return { ...loc, peer, isRelay, online, x, y };
  });

  // Draw curved encrypted Reticulum arcs from relays (or first hub) to all other pinned nodes
  const hubs = plotted.filter(n => n.isRelay || n.kind === 'ai');
  const anchor = hubs[0] || plotted[0];
  if (anchor && plotted.length > 1) {
    html += '<g fill="none">';
    for (const n of plotted) {
      if (n.id === anchor.id) continue;
      const mx = (anchor.x + n.x) / 2;
      const my = (anchor.y + n.y) / 2 - Math.min(34, Math.hypot(n.x - anchor.x, n.y - anchor.y) * 0.2);
      const col = n.online ? '#14b8a6' : '#475569';
      html += `<path d="M ${anchor.x.toFixed(1)} ${anchor.y.toFixed(1)} Q ${mx.toFixed(1)} ${my.toFixed(1)} ${n.x.toFixed(1)} ${n.y.toFixed(1)}" stroke="${col}" stroke-width="${n.online ? 1.5 : 1}" stroke-dasharray="4 3" opacity="${n.online ? 0.78 : 0.35}"/>`;
    }
    html += '</g>';
  }

  // Draw optional 868 MHz LoRa RF range rings + live pins
  const kindColors = { spark: '#38bdf8', ai: '#c084fc', relay: '#14b8a6', site: '#10b981', app: '#f59e0b', workstation: '#bef264' };
  for (const n of plotted) {
    const col = kindColors[n.kind] || '#38bdf8';
    if (n.rf_km && n.rf_km > 0) {
      const degLat = n.rf_km / 111.0;
      const rPx = Math.max(8, Math.min(90, (degLat / (box.latMax - box.latMin)) * H));
      html += `<circle cx="${n.x.toFixed(1)}" cy="${n.y.toFixed(1)}" r="${rPx.toFixed(1)}" fill="${col}" fill-opacity="0.09" stroke="${col}" stroke-width="1" stroke-dasharray="3 2" opacity="0.7"/>`;
    }
    const lbl = (n.label || n.id.slice(0, 10)).slice(0, 18);
    const clickAttr = n.peer
      ? `onclick="window.location.href='bifrost://${escHtml(n.peer.hash)}/'"`
      : `onclick="openPinEditor('${escHtml(n.id)}','${escHtml(n.label || n.id)}','${escHtml(n.kind)}')"`;
    html += `<g style="cursor:pointer;" ${clickAttr}>
      <circle cx="${n.x.toFixed(1)}" cy="${n.y.toFixed(1)}" r="${n.online ? 9 : 6}" fill="${col}" fill-opacity="${n.online ? 0.22 : 0.1}"/>
      <circle cx="${n.x.toFixed(1)}" cy="${n.y.toFixed(1)}" r="${n.isRelay ? 5.2 : 4.2}" fill="${n.online ? col : '#64748b'}" stroke="#02080c" stroke-width="1.4"/>
      <text x="${(n.x + 7).toFixed(1)}" y="${(n.y + 3).toFixed(1)}" fill="#e2f8ff" font-family="monospace" font-size="8.5" font-weight="700">${escHtml(lbl)}</text>
    </g>`;
  }

  if (!plotted.length) {
    html += `<text x="250" y="106" text-anchor="middle" fill="#7dd3fc" font-family="monospace" font-size="10.5" font-weight="700">NO PRIVATE NODES PINNED YET</text>
      <text x="250" y="124" text-anchor="middle" fill="#759685" font-family="monospace" font-size="9">Click 📍 PIN MAP on any node card below or ＋ PIN NODE above</text>`;
  }

  svg.innerHTML = html;
  const unpinned = (latestPeers || []).filter(p => !(latestNodeLocations || []).some(l => (l.id || '').toLowerCase() === (p.hash || '').toLowerCase())).length;
  const sum = document.getElementById('hud-geo-summary');
  if (sum) sum.textContent = `${plotted.length} pinned · ${unpinned} unpinned`;
}

function openPinEditor(id, label, kind) {
  const box = document.getElementById('node-pin-editor');
  if (!box) return;
  const existing = (latestNodeLocations || []).find(l => (l.id || '').toLowerCase() === (id || '').toLowerCase());
  document.getElementById('pin-id').value = existing ? existing.id : (id || '');
  document.getElementById('pin-label').value = existing ? existing.label : (label || '');
  document.getElementById('pin-kind').value = existing ? existing.kind : (kind || 'spark');
  document.getElementById('pin-lat').value = existing ? existing.lat : '';
  document.getElementById('pin-lon').value = existing ? existing.lon : '';
  document.getElementById('pin-rf').value = existing ? existing.rf_km : (kind === 'spark' ? 15 : 0);
  document.getElementById('pin-region').value = existing ? existing.region : '';
  document.getElementById('pin-notes').value = existing ? existing.notes : '';
  const delBtn = document.getElementById('pin-del-btn');
  if (delBtn) delBtn.style.display = existing ? '' : 'none';
  document.getElementById('pin-msg').textContent = '';
  box.style.display = 'block';
  box.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
}

function closePinEditor() {
  const box = document.getElementById('node-pin-editor');
  if (box) box.style.display = 'none';
}

function applyPinPreset(region, lat, lon) {
  document.getElementById('pin-region').value = region;
  document.getElementById('pin-lat').value = lat;
  document.getElementById('pin-lon').value = lon;
}

async function savePrivatePin() {
  const msg = document.getElementById('pin-msg');
  const id = (document.getElementById('pin-id').value || '').trim();
  const label = (document.getElementById('pin-label').value || '').trim();
  const kind = document.getElementById('pin-kind').value || 'spark';
  const lat = document.getElementById('pin-lat').value;
  const lon = document.getElementById('pin-lon').value;
  const rf = document.getElementById('pin-rf').value || '0';
  const region = (document.getElementById('pin-region').value || '').trim();
  const notes = (document.getElementById('pin-notes').value || '').trim();
  if (!id || lat === '' || lon === '') {
    if (msg) { msg.style.color = '#fca5a5'; msg.textContent = 'Enter Node ID, Lat, and Lon (or click a preset).'; }
    return;
  }
  const qs = `id=${encodeURIComponent(id)}&label=${encodeURIComponent(label)}&kind=${encodeURIComponent(kind)}&lat=${encodeURIComponent(lat)}&lon=${encodeURIComponent(lon)}&rf_km=${encodeURIComponent(rf)}&region=${encodeURIComponent(region)}&notes=${encodeURIComponent(notes)}`;
  try {
    const r = await fetch(`/api/locations/save?${qs}&_t=${Date.now()}`);
    const d = await r.json();
    if (!d.ok) { if (msg) { msg.style.color = '#fca5a5'; msg.textContent = d.error || 'Save failed'; } return; }
    latestNodeLocations = d.node_locations || [];
    closePinEditor();
    setHudMode('geo');
    refreshPeers();
  } catch (e) {
    if (msg) { msg.style.color = '#fca5a5'; msg.textContent = String(e); }
  }
}

async function deletePrivatePin() {
  const id = (document.getElementById('pin-id').value || '').trim();
  if (!id) return;
  try {
    const r = await fetch(`/api/locations/delete?id=${encodeURIComponent(id)}&_t=${Date.now()}`);
    const d = await r.json();
    if (d.ok) {
      latestNodeLocations = d.node_locations || [];
      closePinEditor();
      renderHudGeoMap();
      refreshPeers();
    }
  } catch (_) {}
}

function exportPrivateGeoJson() {
  const fc = {
    type: 'FeatureCollection',
    features: (latestNodeLocations || []).map(n => ({
      type: 'Feature',
      geometry: { type: 'Point', coordinates: [n.lon, n.lat, 20] },
      properties: {
        id: n.id,
        name: n.label || n.id,
        protocol: 'rns',
        role: n.kind === 'relay' ? 'backbone' : (n.kind === 'spark' ? 'gateway' : 'client'),
        hardware: n.notes || 'BIFROST Ghost Node',
        freqMhz: n.rf_km > 0 ? 868.0 : undefined,
        sf: n.rf_km > 0 ? 9 : undefined,
        notes: `${n.region || 'Private'} · ${n.notes || ''}`.trim()
      }
    }))
  };
  const json = JSON.stringify(fc, null, 2);
  if (navigator.clipboard && navigator.clipboard.writeText) {
    navigator.clipboard.writeText(json).catch(() => {});
  } else {
    const ta = document.createElement('textarea'); ta.value = json; document.body.appendChild(ta); ta.select();
    try { document.execCommand('copy'); } catch (_) {} ta.remove();
  }
  const sum = document.getElementById('hud-geo-summary');
  if (sum) sum.textContent = `Copied ${fc.features.length} private node(s) as GeoJSON (paste in mesh.whattio.me)!`;
}

selectAgent('bifrost', false);
refreshContacts();
refreshPeers();
refreshUsbVault();
setInterval(refreshPeers, 3000);
</script>
</body>
</html>
"##;

pub const HUD_INIT_SCRIPT: &str = r##"
(function() {
  // Safe RAM-only Storage shim for custom URI schemes in WebKitGTK incognito mode
  function ensureStorage(name) {
    try {
      const s = window[name];
      s.setItem('__citadel_probe', '1');
      s.removeItem('__citadel_probe');
    } catch (_) {
      const mem = Object.create(null);
      const shim = {
        getItem: (k) => (Object.prototype.hasOwnProperty.call(mem, String(k)) ? mem[String(k)] : null),
        setItem: (k, v) => { mem[String(k)] = String(v); },
        removeItem: (k) => { delete mem[String(k)]; },
        clear: () => { for (const k in mem) delete mem[k]; },
        key: (i) => Object.keys(mem)[i] ?? null,
        get length() { return Object.keys(mem).length; },
      };
      try { Object.defineProperty(window, name, { value: shim, configurable: true }); } catch (__) {}
    }
  }
  ensureStorage('localStorage');
  ensureStorage('sessionStorage');

  if (window.__citadelHudMounted) return;
  if (window.location.protocol !== 'bifrost:' && window.location.protocol !== 'citadel:' && window.location.protocol !== 'ironpass:') return;
  window.__citadelHudMounted = true;

  const isHomePage = (window.location.protocol === 'bifrost:' || window.location.protocol === 'citadel:') && window.location.hostname === 'home';

  // === BIFROST Animated Reticulum Encryption Transit & Live Asset Stream Overlay ===
  const activeStreams = new Map();
  let streamSeq = 0;
  let navTransitActive = false;
  let overlayVisible = false;
  let overlayMode = 'modal'; // 'modal' (navigation/boot) | 'dock' (in-app 3D/asset stream)
  let overlayTarget = window.location.href;
  let overlayStart = Date.now();
  let showTimer = null;
  let hideTimer = null;
  let tickerTimer = null;
  let userDismissed = false;
  let pageBootDone = document.readyState === 'complete';
  let cacheToastTimer = null;

  function shortTargetLabel(raw) {
    const s = String(raw || '').trim();
    if (s.includes('bf8ac1797077050ed362a74d55e121bb')) return '⚡ Asgaard Enterprise · bf8ac179…21bb';
    if (s.includes('646f21f37516483534ee65dd42f7d08f')) return '⚒️ IronPass Forge · 646f21f3…d08f';
    if (s.includes('7b940270ec9ce7685a533112fd603723')) return s.includes('/sess') ? '🛡️ Sessrumnir · Citadel Vault' : '🌐 Citadel Microsite · 05b43a1c…eb73';
    if (s.includes('9229b16d5c1b1a3435d842e9a595e1f2') || s.includes('1e31e16e9cc7e7a2c42a91ddd2282025')) return '🐦‍⬛ Huginn RNS Chat';
    if (s.length > 52) return s.slice(0, 26) + '…' + s.slice(-18);
    return s || 'Reticulum Ghost Vault';
  }

  function cleanAssetName(url) {
    try {
      const u = String(url || '').split('?')[0].split('#')[0];
      const parts = u.split('/').filter(Boolean);
      return parts.length ? parts[parts.length - 1] : u;
    } catch (_) {
      return 'encrypted-stream';
    }
  }

  function shouldTrackUrl(url) {
    const s = String(url || '').toLowerCase();
    if (!s || s.startsWith('data:') || s.startsWith('blob:')) return false;
    // Never pop the streaming dock for background API/cluster/health/camera polling
    if (
      s.includes('/api/') ||
      s.includes('/__bifrost_rns/') ||
      s.includes('/cluster') ||
      s.includes('/health') ||
      s.includes('/status') ||
      s.includes('/events') ||
      s.includes('/cam/')
    ) {
      return false;
    }
    const clean = s.split('?')[0].split('#')[0];
    if (clean.includes('/models/') || clean.includes('/assets/') || clean.includes('/_next/static/')) {
      return true;
    }
    return /\.(glb|gltf|obj|stl|ply|wasm|js|mjs|css|png|jpg|jpeg|webp|mp4|pdf)$/i.test(clean);
  }

  function injectLoaderStyles() {
    if (document.getElementById('__bf_rns_loader_css')) return;
    const st = document.createElement('style');
    st.id = '__bf_rns_loader_css';
    st.textContent = `
      @keyframes __bfSpin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }
      @keyframes __bfPulse { 0%,100% { opacity: .45; transform: scale(.96); } 50% { opacity: 1; transform: scale(1.05); } }
      @keyframes __bfFlow { 0% { stroke-dashoffset: 64; } 100% { stroke-dashoffset: 0; } }
      @keyframes __bfShimmer { 0% { transform: translateX(-100%); } 100% { transform: translateX(260%); } }
      @keyframes __bfFadeIn { from { opacity: 0; transform: translateY(8px) scale(.98); } to { opacity: 1; transform: translateY(0) scale(1); } }
      #__bf_rns_overlay {
        position: fixed; z-index: 2147483646; pointer-events: none;
        font-family: ui-monospace, 'JetBrains Mono', SFMono-Regular, Menlo, monospace;
        color: #ecfdf5; transition: opacity .28s ease, transform .28s ease;
        opacity: 0; display: none;
      }
      #__bf_rns_overlay.visible { display: flex; opacity: 1; }
      #__bf_rns_overlay.mode-modal {
        inset: 34px 0 0 0; align-items: center; justify-content: center;
        background: radial-gradient(circle at 50% 40%, rgba(4, 24, 16, 0.92), rgba(2, 6, 4, 0.96));
        pointer-events: auto;
      }
      #__bf_rns_overlay.mode-dock {
        right: 16px; bottom: 16px; width: min(410px, calc(100vw - 32px));
        pointer-events: auto;
      }
      .__bf_card {
        width: 100%; max-width: 500px;
        background: linear-gradient(160deg, rgba(5, 16, 11, 0.97), rgba(3, 10, 14, 0.97));
        border: 1px solid rgba(56, 189, 248, 0.45);
        border-radius: 14px; padding: 16px 18px;
        box-shadow: 0 18px 54px rgba(0, 0, 0, 0.72), 0 0 28px rgba(16, 185, 129, 0.16);
        animation: __bfFadeIn .22s ease-out;
      }
      #__bf_rns_overlay.mode-dock .__bf_card { padding: 13px 15px; border-color: rgba(132, 204, 22, 0.48); }
      .__bf_head { display: flex; align-items: center; justify-content: space-between; gap: 8px; margin-bottom: 10px; }
      .__bf_title { font-size: 11.5px; font-weight: 800; letter-spacing: .08em; color: #bef264; display: flex; align-items: center; gap: 7px; }
      .__bf_dot { width: 8px; height: 8px; border-radius: 50%; background: #38bdf8; box-shadow: 0 0 10px #38bdf8; animation: __bfPulse 1.1s infinite ease-in-out; }
      .__bf_meta { display: flex; align-items: center; gap: 8px; font-size: 10.5px; color: #7dd3fc; }
      .__bf_close {
        background: rgba(148,163,184,0.12); border: 1px solid rgba(148,163,184,0.28);
        color: #cbd5e1; border-radius: 6px; padding: 2px 7px; font-size: 10px;
        cursor: pointer; font-family: inherit;
      }
      .__bf_close:hover { background: rgba(248,113,113,0.2); color: #fecaca; border-color: rgba(248,113,113,0.45); }
      .__bf_target {
        font-size: 11px; color: #e0f2fe; background: rgba(2, 8, 5, 0.85);
        border: 1px solid rgba(56, 189, 248, 0.28); border-radius: 8px;
        padding: 5px 9px; margin-bottom: 11px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
      }
      .__bf_bridge { width: 100%; height: 68px; display: block; margin-bottom: 10px; }
      .__bf_steps { display: flex; flex-direction: column; gap: 5px; margin-bottom: 10px; font-size: 10.5px; }
      .__bf_step { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 4px 8px; border-radius: 7px; background: rgba(2, 9, 6, 0.72); border: 1px solid rgba(148, 198, 168, 0.14); }
      .__bf_step.done { color: #a7f3d0; border-color: rgba(16, 185, 129, 0.30); }
      .__bf_step.active { color: #e0f2fe; border-color: rgba(56, 189, 248, 0.45); background: rgba(8, 30, 42, 0.48); }
      .__bf_bar_wrap { height: 5px; border-radius: 999px; background: rgba(15, 23, 42, 0.9); overflow: hidden; border: 1px solid rgba(56,189,248,0.25); margin-bottom: 8px; }
      .__bf_bar_fill { width: 42%; height: 100%; border-radius: 999px; background: linear-gradient(90deg, #10b981, #38bdf8, #84cc16); animation: __bfShimmer 1.35s infinite linear; }
      .__bf_cipher { font-size: 9.5px; color: #6ee7b7; opacity: .82; display: flex; justify-content: space-between; gap: 8px; overflow: hidden; white-space: nowrap; }
      #__bf_cache_toast {
        position: fixed; top: 42px; right: 14px; z-index: 2147483646;
        padding: 5px 11px; border-radius: 999px;
        background: rgba(4, 24, 14, 0.94); border: 1px solid rgba(132, 204, 22, 0.55);
        color: #bef264; font-family: ui-monospace, Menlo, monospace; font-size: 10.5px; font-weight: 800;
        box-shadow: 0 6px 20px rgba(0,0,0,0.5); pointer-events: none;
        opacity: 0; transition: opacity .22s ease;
      }
      #__bf_cache_toast.show { opacity: 1; }
    `;
    (document.head || document.documentElement).appendChild(st);
  }

  function ensureOverlayEl() {
    if (!document.body) return null;
    injectLoaderStyles();
    let el = document.getElementById('__bf_rns_overlay');
    if (el) return el;
    el = document.createElement('div');
    el.id = '__bf_rns_overlay';
    el.innerHTML = `
      <div class="__bf_card">
        <div class="__bf_head">
          <div class="__bf_title"><span class="__bf_dot"></span><span id="__bf_rns_heading">ᛉ BIFROST // RETICULUM ENCRYPTED TUNNEL</span></div>
          <div class="__bf_meta">
            <span id="__bf_rns_elapsed">0.0s</span>
            <button type="button" class="__bf_close" id="__bf_rns_hide">✕</button>
          </div>
        </div>
        <div class="__bf_target" id="__bf_rns_target">Resolving 128-bit Reticulum destination…</div>
        <svg class="__bf_bridge" viewBox="0 0 460 68" fill="none" xmlns="http://www.w3.org/2000/svg">
          <defs>
            <linearGradient id="__bfGrad" x1="0" y1="0" x2="460" y2="0" gradientUnits="userSpaceOnUse">
              <stop offset="0%" stop-color="#84cc16"/>
              <stop offset="50%" stop-color="#38bdf8"/>
              <stop offset="100%" stop-color="#10b981"/>
            </linearGradient>
          </defs>
          <path d="M 88 34 Q 160 12 230 34 T 372 34" stroke="rgba(56,189,248,0.22)" stroke-width="3" fill="none"/>
          <path d="M 88 34 Q 160 12 230 34 T 372 34" stroke="url(#__bfGrad)" stroke-width="2.5" stroke-dasharray="10 6" style="animation:__bfFlow 0.85s linear infinite;" fill="none"/>
          <path d="M 88 34 Q 160 56 230 34 T 372 34" stroke="rgba(132,204,22,0.22)" stroke-width="2" stroke-dasharray="6 10" style="animation:__bfFlow 1.25s linear infinite reverse;" fill="none"/>
          <circle r="4" fill="#bef264"><animateMotion dur="1.15s" repeatCount="indefinite" path="M 88 34 Q 160 12 230 34 T 372 34"/></circle>
          <circle r="3.5" fill="#38bdf8"><animateMotion dur="1.15s" begin="0.38s" repeatCount="indefinite" path="M 88 34 Q 160 12 230 34 T 372 34"/></circle>
          <circle r="3" fill="#34d399"><animateMotion dur="1.45s" begin="0.2s" repeatCount="indefinite" path="M 372 34 Q 300 56 230 34 T 88 34"/></circle>
          <rect x="6" y="14" width="84" height="40" rx="9" fill="#06140d" stroke="#84cc16" stroke-width="1.3"/>
          <text x="48" y="31" text-anchor="middle" fill="#bef264" font-size="8.5" font-weight="800" font-family="ui-monospace,monospace">WORKSTATION</text>
          <text x="48" y="44" text-anchor="middle" fill="#7ea18d" font-size="7.5" font-family="ui-monospace,monospace">0 HTTP PORTS</text>
          <g transform="translate(230,34)">
            <circle r="21" fill="#04151e" stroke="#38bdf8" stroke-width="1.3"/>
            <circle r="26" fill="none" stroke="#84cc16" stroke-width="1" stroke-dasharray="5 5" style="transform-origin:0 0;animation:__bfSpin 5s linear infinite;"/>
            <text x="0" y="-2" text-anchor="middle" fill="#7dd3fc" font-size="8" font-weight="800" font-family="ui-monospace,monospace">X25519</text>
            <text x="0" y="9" text-anchor="middle" fill="#bef264" font-size="7.5" font-weight="800" font-family="ui-monospace,monospace">AES-256</text>
          </g>
          <rect x="370" y="14" width="84" height="40" rx="9" fill="#06140d" stroke="#10b981" stroke-width="1.3"/>
          <text x="412" y="31" text-anchor="middle" fill="#6ee7b7" font-size="8.5" font-weight="800" font-family="ui-monospace,monospace">CITADEL VAULT</text>
          <text x="412" y="44" text-anchor="middle" fill="#7ea18d" font-size="7.5" font-family="ui-monospace,monospace">0 OPEN PORTS</text>
        </svg>
        <div class="__bf_steps">
          <div class="__bf_step done"><span>✓ 01 · ZERO-DNS 128-BIT HASH</span><span>VERIFIED</span></div>
          <div class="__bf_step done"><span>✓ 02 · 512-BIT CURVE25519 LINK</span><span>X25519 + Ed25519</span></div>
          <div class="__bf_step active"><span id="__bf_rns_step3">⚡ 03 · STREAMING ENCRYPTED CHT2 CHUNKS…</span><span id="__bf_rns_badge">LIVE</span></div>
        </div>
        <div class="__bf_bar_wrap"><div class="__bf_bar_fill"></div></div>
        <div class="__bf_cipher">
          <span id="__bf_rns_hex">CHT2 AES-256-CBC · HMAC-SHA256</span>
          <span>0 DNS · 0 TLS CAs</span>
        </div>
      </div>
    `;
    document.body.appendChild(el);
    const hideBtn = document.getElementById('__bf_rns_hide');
    if (hideBtn) {
      hideBtn.onclick = () => {
        userDismissed = true;
        hideOverlayImmediate();
      };
    }
    return el;
  }

  function flashCacheToast(label) {
    if (!document.body) return;
    injectLoaderStyles();
    let t = document.getElementById('__bf_cache_toast');
    if (!t) {
      t = document.createElement('div');
      t.id = '__bf_cache_toast';
      document.body.appendChild(t);
    }
    t.textContent = `💾 ENCRYPTED CACHE HIT · ${label}`;
    t.classList.add('show');
    if (cacheToastTimer) clearTimeout(cacheToastTimer);
    cacheToastTimer = setTimeout(() => { t.classList.remove('show'); }, 1500);
  }

  function randCipherHex() {
    const h = '0123456789abcdef';
    let out = '0x';
    for (let i = 0; i < 16; i++) out += h[(Math.random() * 16) | 0];
    return out;
  }

  function renderOverlayContent() {
    const el = ensureOverlayEl();
    if (!el) return;
    const elapsed = ((Date.now() - overlayStart) / 1000).toFixed(1);
    const elEl = document.getElementById('__bf_rns_elapsed');
    const tgtEl = document.getElementById('__bf_rns_target');
    const step3 = document.getElementById('__bf_rns_step3');
    const badge = document.getElementById('__bf_rns_badge');
    const hexEl = document.getElementById('__bf_rns_hex');
    if (elEl) elEl.textContent = `${elapsed}s`;
    if (tgtEl) tgtEl.textContent = shortTargetLabel(overlayTarget);

    const items = Array.from(activeStreams.values());
    if (navTransitActive) {
      if (step3) step3.textContent = '⚡ 03 · NEGOTIATING ENCRYPTED RETICULUM PAYLOAD…';
      if (badge) badge.textContent = 'TRANSIT';
    } else if (items.length > 0) {
      const first = items[0].label;
      const extra = items.length > 1 ? ` (+${items.length - 1} queued)` : '';
      if (step3) step3.textContent = `⚡ 03 · STREAMING ${first}${extra}`;
      if (badge) badge.textContent = `${items.length} ACTIVE`;
    } else if (!pageBootDone) {
      if (step3) step3.textContent = '⚡ 03 · DECRYPTING SOVEREIGN APP BUNDLE…';
      if (badge) badge.textContent = 'LOADING';
    }
    if (hexEl) hexEl.textContent = `CHT2 ${randCipherHex()} · AES-256-CBC + HMAC`;
  }

  function showOverlay(mode, target) {
    if (userDismissed && !navTransitActive) return;
    if (hideTimer) { clearTimeout(hideTimer); hideTimer = null; }
    overlayMode = mode;
    if (target) overlayTarget = target;
    if (!overlayVisible) overlayStart = Date.now();
    const el = ensureOverlayEl();
    if (!el) return;
    el.className = `visible mode-${overlayMode}`;
    overlayVisible = true;
    renderOverlayContent();
    if (!tickerTimer) {
      tickerTimer = setInterval(renderOverlayContent, 160);
    }
  }

  function hideOverlayImmediate() {
    if (showTimer) { clearTimeout(showTimer); showTimer = null; }
    if (hideTimer) { clearTimeout(hideTimer); hideTimer = null; }
    if (tickerTimer) { clearInterval(tickerTimer); tickerTimer = null; }
    overlayVisible = false;
    const el = document.getElementById('__bf_rns_overlay');
    if (el) el.className = '';
  }

  function scheduleOverlayUpdate() {
    if (navTransitActive) {
      showOverlay('modal', overlayTarget);
      return;
    }
    const busy = activeStreams.size > 0 || (!isHomePage && !pageBootDone);
    if (busy) {
      if (hideTimer) { clearTimeout(hideTimer); hideTimer = null; }
      if (!overlayVisible && !showTimer && !userDismissed) {
        const mode = pageBootDone ? 'dock' : 'modal';
        showTimer = setTimeout(() => {
          showTimer = null;
          if (activeStreams.size > 0 || (!isHomePage && !pageBootDone)) {
            showOverlay(mode, window.location.href);
          }
        }, 260);
      } else if (overlayVisible) {
        renderOverlayContent();
      }
    } else {
      if (showTimer) { clearTimeout(showTimer); showTimer = null; }
      if (overlayVisible) {
        const step3 = document.getElementById('__bf_rns_step3');
        const badge = document.getElementById('__bf_rns_badge');
        if (step3) step3.textContent = '✓ 03 · DECRYPTED & VERIFIED IN LOCAL RAM';
        if (badge) badge.textContent = 'DONE';
        if (hideTimer) clearTimeout(hideTimer);
        hideTimer = setTimeout(() => {
          userDismissed = false;
          hideOverlayImmediate();
        }, 380);
      }
    }
  }

  function beginTransit(url) {
    if (!url || !/^(bifrost|citadel|ironpass):\/\//i.test(url)) return;
    if (/^(bifrost|citadel):\/\/home\/?$/i.test(url)) return;
    userDismissed = false;
    navTransitActive = true;
    overlayTarget = url;
    overlayStart = Date.now();
    showOverlay('modal', url);
  }
  window.__bifrostShowTransit = beginTransit;

  // Hook fetch() to visualize live Reticulum streaming (3D models, APIs, lazy JS chunks)
  if (typeof window.fetch === 'function') {
    const origFetch = window.fetch.bind(window);
    window.fetch = function(input, init) {
      const url = typeof input === 'string' ? input : (input && input.url) || '';
      if (!shouldTrackUrl(url)) return origFetch(input, init);
      const id = ++streamSeq;
      const label = cleanAssetName(url);
      activeStreams.set(id, { label, startedAt: Date.now() });
      scheduleOverlayUpdate();
      return origFetch(input, init).then((resp) => {
        try {
          if (resp && resp.headers && resp.headers.get('x-bifrost-cache') === 'HIT-ENC') {
            if (/\.(glb|gltf|obj|stl|js|wasm)$/i.test(label)) flashCacheToast(label);
          }
        } catch (_) {}
        activeStreams.delete(id);
        scheduleOverlayUpdate();
        return resp;
      }, (err) => {
        activeStreams.delete(id);
        scheduleOverlayUpdate();
        throw err;
      });
    };
  }

  // Hook XMLHttpRequest so Three.js OBJLoader / GLTFLoader show live Reticulum encryption progress
  if (typeof window.XMLHttpRequest === 'function') {
    const origOpen = XMLHttpRequest.prototype.open;
    const origSend = XMLHttpRequest.prototype.send;
    XMLHttpRequest.prototype.open = function(method, url) {
      this.__bfUrl = typeof url === 'string' ? url : String(url || '');
      return origOpen.apply(this, arguments);
    };
    XMLHttpRequest.prototype.send = function() {
      const url = this.__bfUrl || '';
      if (shouldTrackUrl(url)) {
        const id = ++streamSeq;
        const label = cleanAssetName(url);
        activeStreams.set(id, { label, startedAt: Date.now() });
        scheduleOverlayUpdate();
        const done = () => {
          try {
            if (this.getResponseHeader && this.getResponseHeader('x-bifrost-cache') === 'HIT-ENC') {
              if (/\.(glb|gltf|obj|stl|js|wasm)$/i.test(label)) flashCacheToast(label);
            }
          } catch (_) {}
          activeStreams.delete(id);
          scheduleOverlayUpdate();
        };
        this.addEventListener('loadend', done, { once: true });
      }
      return origSend.apply(this, arguments);
    };
  }

  // Show instant animated transit modal when clicking any bifrost://, ironpass://, or citadel:// link
  document.addEventListener('click', (ev) => {
    const a = ev.target && ev.target.closest ? ev.target.closest('a[href]') : null;
    if (!a) return;
    const href = a.getAttribute('href') || '';
    if (/^(bifrost|citadel|ironpass):\/\//i.test(href)) {
      beginTransit(href);
    }
  }, true);

  window.addEventListener('pageshow', () => {
    navTransitActive = false;
    if (document.readyState === 'complete') {
      pageBootDone = true;
      scheduleOverlayUpdate();
    }
  });
  window.addEventListener('load', () => {
    pageBootDone = true;
    navTransitActive = false;
    scheduleOverlayUpdate();
  });

  if (!isHomePage && !pageBootDone) {
    scheduleOverlayUpdate();
  }

  if (isHomePage) return;

  function mountHud() {
    if (!document.body || document.getElementById('__citadel_ghost_hud')) return;
    const bar = document.createElement('div');
    bar.id = '__citadel_ghost_hud';
    bar.style.cssText = [
      'position:fixed', 'top:0', 'left:0', 'right:0', 'height:34px', 'z-index:2147483647',
      'background:rgba(2,8,5,0.95)', 'border-bottom:1px solid rgba(132,204,22,0.45)',
      'display:flex', 'align-items:center', 'gap:8px', 'padding:0 10px',
      'font-family:ui-monospace,SFMono-Regular,Menlo,monospace', 'font-size:11.5px', 'color:#d9f99d',
      'box-shadow:0 4px 16px rgba(0,0,0,0.55)'
    ].join(';');

    bar.innerHTML = `
      <button id="__ch_home" style="background:rgba(132,204,22,0.18);border:1px solid rgba(132,204,22,0.55);color:#bef264;border-radius:6px;padding:3px 9px;cursor:pointer;font-weight:800;font-family:inherit;font-size:11px;white-space:nowrap;">ᛉ BIFROST</button>
      <span title="{{BIFROST_BUILD_TAG}}" style="padding:2px 7px;border-radius:999px;background:rgba(56,189,248,0.14);border:1px solid rgba(56,189,248,0.45);color:#7dd3fc;font-size:10px;font-weight:800;white-space:nowrap;">{{BIFROST_SHORT_TAG}}</span>
      <button id="__ch_back" style="background:transparent;border:1px solid rgba(16,185,129,0.4);color:#a7f3d0;border-radius:6px;padding:3px 7px;cursor:pointer;font-family:inherit;">←</button>
      <button id="__ch_reload" style="background:transparent;border:1px solid rgba(16,185,129,0.4);color:#a7f3d0;border-radius:6px;padding:3px 7px;cursor:pointer;font-family:inherit;">↻</button>
      <button data-ch-nav="bifrost://9229b16d5c1b1a3435d842e9a595e1f2/" style="background:rgba(0,240,255,0.14);border:1px solid rgba(0,240,255,0.48);color:#67e8f9;border-radius:6px;padding:3px 8px;cursor:pointer;font-weight:800;font-family:inherit;font-size:10.5px;white-space:nowrap;">🐦‍⬛ Huginn</button>
      <button data-ch-nav="bifrost://646f21f37516483534ee65dd42f7d08f/" style="background:rgba(245,158,11,0.16);border:1px solid rgba(245,158,11,0.52);color:#fde68a;border-radius:6px;padding:3px 8px;cursor:pointer;font-weight:800;font-family:inherit;font-size:10.5px;white-space:nowrap;">⚒️ Forge</button>
      <button data-ch-nav="bifrost://7b940270ec9ce7685a533112fd603723/" style="background:rgba(56,189,248,0.13);border:1px solid rgba(56,189,248,0.42);color:#bae6fd;border-radius:6px;padding:3px 8px;cursor:pointer;font-weight:700;font-family:inherit;font-size:10.5px;white-space:nowrap;">🌐 Microsite</button>
      <button data-ch-nav="bifrost://7b940270ec9ce7685a533112fd603723/sess/" style="background:rgba(16,185,129,0.13);border:1px solid rgba(16,185,129,0.42);color:#a7f3d0;border-radius:6px;padding:3px 8px;cursor:pointer;font-weight:700;font-family:inherit;font-size:10.5px;white-space:nowrap;">🛡️ Sessrumnir</button>
      <button data-ch-nav="ironpass://7b940270ec9ce7685a533112fd603723/dpp/drone-01" style="background:rgba(245,158,11,0.13);border:1px solid rgba(245,158,11,0.42);color:#fde68a;border-radius:6px;padding:3px 8px;cursor:pointer;font-weight:700;font-family:inherit;font-size:10.5px;white-space:nowrap;">📜 DPP + Ledger</button>
      <button data-ch-nav="bifrost://home/usb-vault" style="background:rgba(16,185,129,0.18);border:1px solid rgba(16,185,129,0.52);color:#6ee7b7;border-radius:6px;padding:3px 8px;cursor:pointer;font-weight:800;font-family:inherit;font-size:10.5px;white-space:nowrap;">🔑 USB Vault</button>
      <button data-ch-nav="bifrost://home/ghost-map" style="background:rgba(20,184,166,0.18);border:1px solid rgba(20,184,166,0.52);color:#5eead4;border-radius:6px;padding:3px 8px;cursor:pointer;font-weight:800;font-family:inherit;font-size:10.5px;white-space:nowrap;">🗺️ Ghost Map</button>
      <input id="__ch_addr" style="flex:1;min-width:120px;background:rgba(0,0,0,0.65);border:1px solid rgba(56,189,248,0.4);color:#e0f2fe;border-radius:6px;padding:4px 9px;font-family:inherit;font-size:11.5px;outline:none;" />
      <span style="padding:3px 8px;border-radius:999px;background:rgba(16,185,129,0.16);border:1px solid rgba(16,185,129,0.45);color:#6ee7b7;font-size:10px;font-weight:800;white-space:nowrap;">🔒 0 HTTP PORTS</span>
    `;
    document.body.prepend(bar);
    document.body.style.paddingTop = '34px';

    bar.querySelectorAll('[data-ch-nav]').forEach((b) => {
      b.onclick = () => {
        const dest = b.getAttribute('data-ch-nav');
        beginTransit(dest);
        window.location.href = dest;
      };
    });

    const addr = document.getElementById('__ch_addr');
    addr.value = window.location.href;
    addr.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') {
        let v = addr.value.trim();
        const hybrid = v.match(/#ip=([^\s]+)/i);
        if (hybrid && hybrid[1]) {
          v = 'ironpass://' + hybrid[1].replace(/^\/+/, '');
        } else if (v && !v.includes('://')) {
          v = 'bifrost://' + v;
        }
        if (v) {
          beginTransit(v);
          window.location.href = v;
        }
      }
    });
    document.getElementById('__ch_home').onclick = () => { window.location.href = 'bifrost://home/'; };
    document.getElementById('__ch_back').onclick = () => window.history.back();
    document.getElementById('__ch_reload').onclick = () => { beginTransit(window.location.href); window.location.reload(); };
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', mountHud);
  } else {
    mountHud();
  }
})();
"##;
