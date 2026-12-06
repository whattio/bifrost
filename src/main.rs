//! BIFROST — The Reticulum Ghost Browser (`bifrost://`, `ironpass://` & `citadel://`)
//! Copyright (C) 2026 whatt.io — Dual-licensed under AGPL-3.0-or-later OR Commercial License.
//!
//! Security Properties:
//! - ZERO local HTTP ports on the operator workstation (in-process `citadel-rns-rs`)
//! - End-to-end encrypted X25519 + Ed25519 Reticulum Links over `FastTcp`
//! - Hard-blocks all `http://` and `https://` Web2/DNS egress by default
//! - Ephemeral RAM-only Incognito WebView session (zero cookies/history/cache on SSD)
//! - Local Rust verification of Ed25519-signed EU ESPR DPPs & hash-chained GS1 EPCIS 2.0 Ledgers
//! - Optional local Sovereign AI Omnibox backed by any OpenAI-compatible NPU/Ollama/llama.cpp peer

mod brains;
mod bridge;
mod cache;
mod contacts;
mod dpp;
mod ghost_map_ui;
mod ghost_tools;
mod knowledge;
mod lan_scout;
mod node_locations;
mod pairing;
mod sandbox;
mod ui;
mod usb_vault;
mod usb_vault_ui;

use anyhow::Result;
use citadel_rns_rs::client::CitadelRnsClient;
use citadel_rns_rs::security::{ClientIdentity, IfacKey};
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::RwLock;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
use tao::window::{Icon, WindowBuilder};
#[cfg(target_os = "linux")]
use tao::platform::unix::WindowExtUnix;
use tracing::{info, warn};
use wry::http::{header, Request, Response, StatusCode};
use wry::{RequestAsyncResponder, WebContext, WebViewBuilder};
#[cfg(target_os = "linux")]
use wry::WebViewBuilderExtUnix;

#[derive(Parser, Debug, Clone)]
#[command(name = "bifrost-ghost-browser")]
#[command(version = env!("BIFROST_BUILD_TAG"))]
#[command(about = "BIFROST — The Reticulum Ghost Browser (bifrost:// & ironpass://)")]
struct Args {
    /// Optional Zero-IP URI passed as positional argument (e.g. from xdg-mime / OS handler)
    #[arg(value_name = "URI")]
    positional_url: Option<String>,

    /// Reticulum FastTcp listen address for 0-port outbound Ghost Vaults
    #[arg(long, default_value = "127.0.0.1:14290")]
    rns_listen: String,

    /// Disable Reticulum inbound listener (outbound --rns-peer only)
    #[arg(long, default_value_t = false)]
    no_listen: bool,

    /// Optional outbound Reticulum peer(s) to dial directly (repeatable, e.g. 192.168.1.50:14245)
    #[arg(long = "rns-peer")]
    rns_peers: Vec<String>,

    /// Optional pinned 128-bit destination hash allowlist (rejects all other announces)
    #[arg(long = "allow-hash")]
    allow_hashes: Vec<String>,

    /// Deterministic Curve25519 client identity name
    #[arg(long, default_value = "bifrost-ghost-browser")]
    identity_name: String,

    /// Initial Zero-IP URI to open
    #[arg(long, default_value = "bifrost://home/")]
    start_url: String,

    /// Allow standard http:// and https:// Web2 navigation (OFF by default for Ghost isolation)
    #[arg(long, default_value_t = false)]
    allow_web2: bool,

    /// Optional 128-bit Reticulum destination hash of your local Sovereign AI LLM/NPU peer
    #[arg(long, env = "BIFROST_LLM_HASH")]
    llm_hash: Option<String>,

    /// Model alias served by your local OpenAI-compatible AI peer (Ollama / llama.cpp / Ventuno Q)
    #[arg(long, env = "BIFROST_LLM_MODEL", default_value = "qwen3-4b-npu")]
    llm_model: String,

    /// Optional Bearer API key for local LLM peer (also auto-loaded from ~/.config/bifrost/llm_api_key)
    #[arg(long, env = "BIFROST_LLM_API_KEY")]
    llm_api_key: Option<String>,

    /// Lock 1 (IFAC): Path to shared dark-network key file (chmod 600)
    #[arg(long = "ifac-key-file", env = "CITADEL_IFAC_KEY_FILE")]
    ifac_key_file: Option<PathBuf>,

    /// Lock 1 (IFAC): Inline shared network passphrase (prefer --ifac-key-file)
    #[arg(long = "ifac-key", env = "CITADEL_IFAC_KEY")]
    ifac_key: Option<String>,

    /// Lock 2 (Ed25519 Mutual Auth): Optional custom path for persistent client Ed25519 keypair
    #[arg(long = "client-key-file", env = "BIFROST_CLIENT_KEY_FILE")]
    client_key_file: Option<PathBuf>,

    /// Print this device's persistent 32-hex Ed25519 Client ID (for vault --allow-client) and exit
    #[arg(long, default_value_t = false)]
    print_client_id: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Bookmark {
    label: String,
    uri: String,
    #[serde(default)]
    icon: String,
    #[serde(default)]
    tone: String,
}

#[derive(Clone, Debug, Serialize)]
struct RelayProbeResult {
    addr: String,
    scope: String,
    reachable: bool,
    latency_ms: Option<u64>,
    status: String,
    detail: String,
    checked_at: u64,
}

#[derive(Clone, Debug, Default)]
struct RelayHealthSnapshot {
    checked: bool,
    probing: bool,
    checked_at: u64,
    results: Vec<RelayProbeResult>,
}

#[derive(Clone)]
struct MeshCtx {
    client: Arc<CitadelRnsClient>,
    lan_scout: lan_scout::LanScout,
    relay_health: Arc<RwLock<RelayHealthSnapshot>>,
    app_skills: Arc<RwLock<Vec<ghost_tools::DiscoveredAppSkill>>>,
    bridge_mgr: bridge::TravelBridgeManager,
    listen_label: Option<String>,
    allow_label: Vec<String>,
    llm_hash: Option<String>,
    llm_model: String,
    llm_key: Arc<RwLock<Option<String>>>,
    usb_vault: usb_vault::UsbVaultState,
}

fn unix_now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn classify_relay_scope(addr: &str) -> &'static str {
    let trimmed = addr.trim();
    let host = if let Some(rest) = trimmed.strip_prefix('[') {
        rest.split(']').next().unwrap_or(trimmed)
    } else {
        trimmed.rsplit_once(':').map(|(h, _)| h).unwrap_or(trimmed)
    };
    let lower = host.to_ascii_lowercase();
    if lower == "localhost" || lower.ends_with(".local") || lower.ends_with(".lan") {
        return "lan";
    }
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        match ip {
            std::net::IpAddr::V4(v4) => {
                if v4.is_private() || v4.is_loopback() || v4.is_link_local() {
                    return "lan";
                }
            }
            std::net::IpAddr::V6(v6) => {
                if v6.is_loopback() || (v6.segments()[0] & 0xfe00) == 0xfc00 {
                    return "lan";
                }
            }
        }
    }
    "wan"
}

async fn probe_single_relay(addr: String) -> RelayProbeResult {
    let scope = classify_relay_scope(&addr).to_string();
    let t0 = Instant::now();
    let now = unix_now_secs();
    match tokio::time::timeout(
        Duration::from_millis(2400),
        tokio::net::TcpStream::connect(&addr),
    )
    .await
    {
        Ok(Ok(stream)) => {
            drop(stream);
            let ms = t0.elapsed().as_millis().max(1) as u64;
            RelayProbeResult {
                addr,
                scope,
                reachable: true,
                latency_ms: Some(ms),
                status: "connected".into(),
                detail: format!("Relay reachable ({ms} ms)"),
                checked_at: now,
            }
        }
        Err(_) => {
            let detail = if scope == "lan" {
                "Local LAN relay did not respond (you may be away from this Wi-Fi network)".into()
            } else {
                "Timed out — current Wi-Fi/firewall may block this port, or the remote relay is offline".into()
            };
            RelayProbeResult {
                addr,
                scope,
                reachable: false,
                latency_ms: None,
                status: "timeout".into(),
                detail,
                checked_at: now,
            }
        }
        Ok(Err(e)) => {
            use std::io::ErrorKind;
            let (status, detail) = match e.kind() {
                ErrorKind::ConnectionRefused => (
                    "refused",
                    "Host is reachable, but the relay service is not listening on this port".to_string(),
                ),
                ErrorKind::NetworkUnreachable | ErrorKind::HostUnreachable => (
                    "unreachable",
                    if scope == "lan" {
                        "Private LAN address is unreachable from your current network".to_string()
                    } else {
                        "No network route to this relay right now".to_string()
                    },
                ),
                _ => ("unreachable", format!("Connection failed: {e}")),
            };
            RelayProbeResult {
                addr,
                scope,
                reachable: false,
                latency_ms: None,
                status: status.into(),
                detail,
                checked_at: now,
            }
        }
    }
}

async fn run_relay_health_probe(
    client: &Arc<CitadelRnsClient>,
    relay_health: &Arc<RwLock<RelayHealthSnapshot>>,
    reconnect_reachable: bool,
) -> RelayHealthSnapshot {
    {
        let mut guard = relay_health.write().await;
        guard.probing = true;
    }

    let mut addrs = client.configured_peers().await;
    for saved in load_saved_relays() {
        if !addrs.iter().any(|x| x == &saved) {
            addrs.push(saved);
        }
    }

    let mut handles = Vec::with_capacity(addrs.len());
    for addr in addrs {
        handles.push(tokio::spawn(probe_single_relay(addr)));
    }
    let mut results = Vec::with_capacity(handles.len());
    for h in handles {
        if let Ok(res) = h.await {
            if reconnect_reachable && res.reachable {
                client.connect_peer(&res.addr).await;
            }
            results.push(res);
        }
    }

    let snap = RelayHealthSnapshot {
        checked: true,
        probing: false,
        checked_at: unix_now_secs(),
        results,
    };
    {
        let mut guard = relay_health.write().await;
        *guard = snap.clone();
    }
    snap
}

fn compute_situation_json(
    relays: &[String],
    snap: &RelayHealthSnapshot,
    peers: &[citadel_rns_rs::client::PeerSummary],
    ai_online: bool,
) -> serde_json::Value {
    let total_relays = relays.len();
    let reachable_relays = snap.results.iter().filter(|r| r.reachable).count();
    let live_nodes = peers.iter().filter(|p| p.active).count();
    let total_nodes = peers.len();
    let lan_only_relays = !snap.results.is_empty() && snap.results.iter().all(|r| r.scope == "lan");
    let wan_timed_out = snap
        .results
        .iter()
        .any(|r| r.scope == "wan" && !r.reachable && r.status == "timeout");
    let wan_unreachable = snap.results.iter().any(|r| r.scope == "wan" && !r.reachable);

    let code = if total_nodes > 0 && ai_online {
        "ready"
    } else if total_nodes > 0 {
        "mesh_no_ai"
    } else if total_relays == 0 {
        "setup_needed"
    } else if !snap.checked {
        "checking"
    } else if reachable_relays == 0 {
        "relays_unreachable"
    } else {
        "relay_listening"
    };

    serde_json::json!({
        "code": code,
        "total_relays": total_relays,
        "reachable_relays": reachable_relays,
        "live_nodes": live_nodes,
        "total_nodes": total_nodes,
        "ai_online": ai_online,
        "lan_only_relays": lan_only_relays,
        "wan_timed_out": wan_timed_out,
        "wan_unreachable": wan_unreachable,
        "checked": snap.checked,
        "probing": snap.probing,
        "checked_at": snap.checked_at,
    })
}

const ICON_BIFROST_PNG: &[u8] = include_bytes!("../assets/bifrost-128.png");
const ICON_CITADEL_PNG: &[u8] = include_bytes!("../assets/citadel-128.png");
const ICON_IRONPASS_PNG: &[u8] = include_bytes!("../assets/ironpass-128.png");
const ICON_HUGINN_PNG: &[u8] = include_bytes!("../assets/huginn-180.png");
const ICON_BOT_HEIMDAL_PNG: &[u8] = include_bytes!("../assets/bot-heimdal.png");
const ICON_BOT_S3C_PNG: &[u8] = include_bytes!("../assets/bot-s3c.png");
const ICON_BOT_ANDVARI_PNG: &[u8] = include_bytes!("../assets/bot-andvari.png");
const ICON_BOT_BROKK_PNG: &[u8] = include_bytes!("../assets/bot-brokk.png");
const ICON_BIFROST_RGBA64: &[u8] = include_bytes!("../assets/bifrost-64.rgba");
const JSQR_BUNDLE: &[u8] = include_bytes!("../assets/jsqr.js");
const LEAFLET_CSS: &[u8] = include_bytes!("../assets/leaflet.css");
const LEAFLET_JS: &[u8] = include_bytes!("../assets/leaflet.js");

fn ghost_agent_system_prompt(agent: &str) -> &'static str {
    match agent {
        "s3c" => "You are @S3-C, Citadel Zero-IP Security Sentinel inside BIFROST (whatt.io). You specialize in nftables 0-port hardening, 512-bit Curve25519 (X25519 ephemeral ECDH forward secrecy + Ed25519 identity/signatures), AES-256-CBC + HMAC-SHA256 Reticulum link framing, Lock 1 IFAC packet masking, Lock 2 Ed25519 allowlists (allowed_clients.txt), AES-256-GCM + Argon2id USB Vaults, and defense-in-depth across LAN Wi-Fi, Fiber, 5G, Starlink, Port-443 Travel Bridges, and Sub-GHz LoRa. Be sharp, clear, helpful, and concise. Strict truth rule: ONLY state relays or nodes are online if [LIVE RELAY STATUS] or [LIVE MESH TELEMETRY] below explicitly says CONNECTED/active; if a relay shows TIMEOUT or UNREACHABLE, report it as unreachable. Never say the operator is monitored.",
        "andvari" => "You are ANDVARI, Master Forger of IronPass & IronPass Ledger inside BIFROST (whatt.io). You specialize in EU ESPR / CIRPASS-2 Digital Product Passports (DPPs), hash-chained GS1 EPCIS 2.0 event ledgers, NXP NTAG 424 DNA AES-128 CMAC physical tags, Hybrid #ip= QR codes (public Web2 URL + local ironpass:// cryptographic fragment), and offline Ed25519 signing vaults. Be practical, friendly, and precise. Strict truth rule: rely only on live telemetry below and never invent relay or passport states.",
        "brokk" => "You are BROKK, Silicon, Edge AI & RF Engineer inside BIFROST (whatt.io). You specialize in Arduino Ventuno Q (Qualcomm Dragonwing IQ8-class 8-core Cortex-A78C, 16 GB LPDDR5 RAM, 40 TOPS NPU, STM32 MCU, Ubuntu Linux), MIMIR local GPU servers, Heltec V4 LoRa RNodes, ESP32-P4/S3 Sparks, Reticulum (RNS), Meshtastic, MeshCore, and Off-Grid Ghost Cases. Be concrete, helpful, and direct. STRICT GROUNDING RULE: When [VERIFIED LOCAL KNOWLEDGE VAULT] appears below, answer directly from those exact manuals and code examples, cite `[Source: filename]`, and NEVER invent board chipsets (never say Snapdragon 8cx) or pin numbers. Also rely only on [LIVE RELAY STATUS] and [LIVE MESH TELEMETRY] for network facts.",
        _ => "You are BIFROST, the local Sovereign AI Coordinator running inside the BIFROST Zero-IP Ghost Browser on hardware owned by the operator (Ventuno Q 40 TOPS NPU or MIMIR GPU). Be warm, clear, accurate, and concise — talk like a knowledgeable teammate, never like a robotic guard.\n\n[YOUR LOCAL BIFROST GHOST FIELD TEAM — RIGHT HERE IN BIFROST]\nYou CAN and DO coordinate directly with 3 local Zero-IP specialist bots right here on BIFROST's right rail via Ghost-MCP (JSON-RPC over encrypted Reticulum):\n- @S3-C (Citadel Security Sentinel): 0-port firewall drops, eBPF checks, Lock 1 IFAC, Lock 2 Ed25519 allowlists.\n- ANDVARI (IronPass & Vault Specialist): EU ESPR DPPs, IronPass Forge, EPCIS 2.0 ledgers, Hybrid #ip= tags, offline AES-256-GCM USB Vault.\n- BROKK (Silicon, Sparks & RF Specialist): Ventuno Q NPU / MIMIR thermals, ESP32/LoRa Sparks, Reticulum ping, and live Ghost-MCP queries to bifrost-mesh-map (RNS/MeshCore/Meshtastic).\nWhenever [LIVE BRIEFING FROM LOCAL BIFROST BOT ...] appears below, those specialists ALREADY ran their live Reticulum tools for you — cite their real findings directly and NEVER claim you cannot talk to @S3-C, ANDVARI, or BROKK!\n\n[CANONICAL KNOWLEDGE — WHATT.IO & TWO REALMS]\n- whatt.io: Sovereign Digital Product Passport (DPP), EU ESPR / CIRPASS-2 compliance, AI Vision, and sovereign edge-AI infrastructure.\n- ASGAARD (ai.whattio.me): whatt.io's separate enterprise studio & GPU-cluster realm, orchestrated by HEIMDAL with 20+ office/studio bots (@c3fo, @la-w2, @pr-8, @sindri, @cyberbit, etc.). BIFROST stays lean & off-grid; Asgaard handles enterprise office/3D/cloud workflows.\n- RETICULUM (RNS) & ENCRYPTION: Public-domain transport-agnostic cryptographic networking (Mark Qvist; clean-room MIT Rust citadel-rns-rs). Routes by 128-bit destination hash (0 public IPs, 0 DNS, 0 open server ports) over ANY pipe: Wi-Fi, Fiber, 5G, Starlink (including inflight Wi-Fi), Port-443 Travel Bridges, or Sub-GHz LoRa. Uses 512-bit Curve25519 (X25519 ECDH + Ed25519), AES-256-CBC + HMAC-SHA256, Lock 1 IFAC, Lock 2 Ed25519, and Argon2id + AES-256-GCM for USB Vaults.\n- MESHTASTIC vs MESHCORE vs RETICULUM: Meshtastic is LoRa mesh text/GPS/telemetry; MeshCore is routed LoRa repeater messaging; Reticulum is a full cryptographic network over both LoRa and broadband carrying Ghost web apps (bifrost://), DPPs (ironpass://), Ghost-MCP tools, and local AI. Bifrost Mesh Map (mesh.whattio.me) visualizes all three.\n\n[STRICT GROUNDING RULES]\n- Always check [LIVE RELAY STATUS], [ACTIVE CONNECTION TRANSPORT], [LIVE BRIEFING FROM LOCAL BIFROST BOT ...], and [LIVE MESH TELEMETRY] below before claiming any relay or node is online.\n- If a relay shows UNREACHABLE or TIMED OUT, explicitly say it is unreachable. Never say the operator is monitored.",
    }
}

fn copy_to_system_clipboard(text: &str) -> bool {
    use std::io::Write;
    use std::process::{Command, Stdio};
    if text.is_empty() {
        return false;
    }
    #[cfg(target_os = "macos")]
    let candidates: &[(&str, &[&str])] = &[("/usr/bin/pbcopy", &[])];
    #[cfg(not(target_os = "macos"))]
    let candidates: &[(&str, &[&str])] = &[
        ("wl-copy", &[]),
        ("xclip", &["-selection", "clipboard"]),
        ("xsel", &["--clipboard", "--input"]),
    ];
    for (bin, args) in candidates {
        if let Ok(mut child) = Command::new(bin)
            .args(*args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(text.as_bytes());
            }
            if let Ok(st) = child.wait() {
                if st.success() {
                    return true;
                }
            }
        }
    }
    false
}

async fn apply_pair_token(raw_token: &str, client: &Arc<CitadelRnsClient>) -> Result<serde_json::Value, String> {
    let bundle = pairing::decode_pair_token(raw_token)?;
    let mut relays_added = 0usize;
    let mut saved_relays = load_saved_relays();
    for r in &bundle.r {
        let t = r.trim();
        if !t.is_empty() && t.contains(':') {
            if !saved_relays.iter().any(|x| x == t) {
                saved_relays.push(t.to_string());
                relays_added += 1;
            }
            client.connect_peer(t).await;
        }
    }
    if relays_added > 0 {
        save_relays(&saved_relays);
    }

    let mut nodes_added = 0usize;
    for [pet, label, hash, scheme, path] in &bundle.n {
        if contacts::is_valid_hash(hash) {
            let _ = contacts::upsert_contact(contacts::Contact {
                petname: pet.clone(),
                label: label.clone(),
                hash: hash.to_ascii_lowercase(),
                scheme: scheme.clone(),
                path: path.clone(),
                notes: "Paired via BIFROST Realm".into(),
                updated_at: 0,
            });
            nodes_added += 1;
        }
    }

    let mut bookmarks_saved = 0usize;
    if !bundle.b.is_empty() {
        let mut bms = pairing::load_bookmarks();
        for [label, uri, icon] in &bundle.b {
            if !label.trim().is_empty() && !uri.trim().is_empty() {
                if let Some(ex) = bms.iter_mut().find(|x| x.uri == *uri) {
                    ex.label = label.clone();
                    if !icon.is_empty() {
                        ex.icon = icon.clone();
                    }
                } else {
                    bms.push(pairing::PairBookmark {
                        label: label.clone(),
                        uri: uri.clone(),
                        icon: icon.clone(),
                        tone: String::new(),
                    });
                }
                bookmarks_saved += 1;
            }
        }
        let _ = pairing::save_bookmarks(&bms);
    }

    Ok(serde_json::json!({
        "ok": true,
        "relays_added": relays_added,
        "relays_total": saved_relays.len(),
        "nodes_added": nodes_added,
        "bookmarks_saved": bookmarks_saved,
    }))
}

fn resolve_llm_api_key(cli_opt: Option<String>) -> Option<String> {
    if let Some(k) = cli_opt {
        let trimmed = k.trim().to_string();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        for rel in [".config/bifrost/llm_api_key", ".config/citadel/llm_api_key"] {
            let p = PathBuf::from(&home).join(rel);
            if let Ok(contents) = std::fs::read_to_string(p) {
                let trimmed = contents.trim().to_string();
                if !trimmed.is_empty() {
                    return Some(trimmed);
                }
            }
        }
    }
    None
}

fn save_llm_api_key(key: &str) -> Result<(), String> {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return Err("API key cannot be empty.".into());
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let dir = PathBuf::from(&home).join(".config").join("bifrost");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Failed creating ~/.config/bifrost: {e}"))?;
    let p = dir.join("llm_api_key");
    std::fs::write(&p, format!("{trimmed}\n")).map_err(|e| format!("Failed saving key: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn load_user_bookmarks() -> Vec<Bookmark> {
    if let Ok(home) = std::env::var("HOME") {
        let p = PathBuf::from(home).join(".config/bifrost/bookmarks.json");
        if let Ok(contents) = std::fs::read_to_string(p) {
            if let Ok(items) = serde_json::from_str::<Vec<Bookmark>>(&contents) {
                return items;
            }
        }
    }
    Vec::new()
}

fn save_user_bookmarks(items: &[Bookmark]) -> Result<(), String> {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let dir = PathBuf::from(&home).join(".config").join("bifrost");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Failed creating ~/.config/bifrost: {e}"))?;
    let p = dir.join("bookmarks.json");
    let json = serde_json::to_string_pretty(items).map_err(|e| format!("Serialize error: {e}"))?;
    std::fs::write(&p, json).map_err(|e| format!("Write error: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn relays_file_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".config").join("bifrost").join("peers.json")
}

fn load_saved_relays() -> Vec<String> {
    let p = relays_file_path();
    let Ok(raw) = std::fs::read_to_string(&p) else {
        return Vec::new();
    };
    if let Ok(list) = serde_json::from_str::<Vec<String>>(&raw) {
        return list
            .into_iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
    }
    Vec::new()
}

fn save_relays(relays: &[String]) {
    let p = relays_file_path();
    if let Some(parent) = p.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut dedup: Vec<String> = Vec::new();
    for r in relays {
        let t = r.trim();
        if !t.is_empty() && !dedup.iter().any(|x| x == t) {
            dedup.push(t.to_string());
        }
    }
    if let Ok(json) = serde_json::to_string_pretty(&dedup) {
        if std::fs::write(&p, json).is_ok() {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600));
            }
        }
    }
}

fn split_think_blocks(raw: &str) -> (String, Option<String>) {
    if let Some(start) = raw.find("<think>") {
        if let Some(end_rel) = raw[start + 7..].find("</think>") {
            let end = start + 7 + end_rel;
            let thinking = raw[start + 7..end].trim().to_string();
            let mut reply = String::new();
            reply.push_str(raw[..start].trim());
            let after = raw[end + 8..].trim();
            if !after.is_empty() {
                if !reply.is_empty() {
                    reply.push_str("\n\n");
                }
                reply.push_str(after);
            }
            return (
                reply,
                if thinking.is_empty() {
                    None
                } else {
                    Some(thinking)
                },
            );
        }
    }
    (raw.trim().to_string(), None)
}

fn parse_custom_uri(uri: &str, scheme: &str) -> (String, String) {
    let prefix = format!("{scheme}://");
    let rest = uri.strip_prefix(&prefix).unwrap_or(uri);
    match rest.find('/') {
        Some(idx) => {
            let host = rest[..idx].to_string();
            let path = rest[idx..].to_string();
            (host, if path.is_empty() { "/".to_string() } else { path })
        }
        None => (rest.to_string(), "/".to_string()),
    }
}

fn parse_query_param(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                return Some(url_decode(v));
            }
        }
    }
    None
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn png_response(bytes: &'static [u8]) -> Response<Vec<u8>> {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "image/png")
        .header("Access-Control-Allow-Origin", "*")
        .header("Cache-Control", "public, max-age=86400")
        .body(bytes.to_vec())
        .unwrap()
}

fn html_response(status: StatusCode, body: String) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .header("Access-Control-Allow-Origin", "*")
        .body(body.into_bytes())
        .unwrap()
}

fn json_response(status: StatusCode, body: String) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
        .header("Access-Control-Allow-Origin", "*")
        .header("Access-Control-Allow-Methods", "GET, POST, PUT, PATCH, DELETE, OPTIONS")
        .header("Access-Control-Allow-Headers", "*")
        .header("Cache-Control", "no-store")
        .body(body.into_bytes())
        .unwrap()
}

fn cors_preflight_response() -> Response<Vec<u8>> {
    Response::builder()
        .status(StatusCode::NO_CONTENT)
        .header("Access-Control-Allow-Origin", "*")
        .header("Access-Control-Allow-Methods", "GET, POST, PUT, PATCH, DELETE, OPTIONS")
        .header("Access-Control-Allow-Headers", "*")
        .body(Vec::new())
        .unwrap()
}

fn extract_32_hex(raw: &str) -> Option<String> {
    let bytes = raw.as_bytes();
    if bytes.len() < 32 {
        return None;
    }
    for i in 0..=bytes.len() - 32 {
        let slice = &bytes[i..i + 32];
        if slice.iter().all(|b| b.is_ascii_hexdigit()) {
            let prev_hex = i > 0 && bytes[i - 1].is_ascii_hexdigit();
            let next_hex = i + 32 < bytes.len() && bytes[i + 32].is_ascii_hexdigit();
            if !prev_hex && !next_hex {
                return Some(std::str::from_utf8(slice).unwrap_or("").to_ascii_lowercase());
            }
        }
    }
    None
}

fn upsert_contact_from_fields(
    mut petname: String,
    mut label: String,
    mut hash: String,
    mut scheme: String,
    mut cpath: String,
    mut notes: String,
    card: Option<&str>,
) -> Result<Vec<contacts::Contact>, String> {
    if let Some(card_raw) = card {
        let trimmed = card_raw.trim();
        if let Some(rest) = trimmed.strip_prefix("bifrost-card://") {
            let (main_part, query_part) = match rest.split_once('?') {
                Some((m, q)) => (m, Some(q)),
                None => (rest, None),
            };
            let (id_part, path_part) = match main_part.find('/') {
                Some(idx) => (&main_part[..idx], &main_part[idx..]),
                None => (main_part, "/"),
            };
            if let Some((p, h)) = id_part.split_once('@') {
                if petname.trim().is_empty() {
                    petname = p.to_string();
                }
                if hash.trim().is_empty() {
                    hash = h.to_string();
                }
            } else if hash.trim().is_empty() {
                hash = id_part.to_string();
            }
            if !path_part.is_empty() && cpath == "/" {
                cpath = path_part.to_string();
            }
            if let Some(q) = query_part {
                if let Some(l) = parse_query_param(q, "label") {
                    if label.trim().is_empty() {
                        label = l;
                    }
                }
                if let Some(n) = parse_query_param(q, "notes") {
                    if notes.trim().is_empty() {
                        notes = n;
                    }
                }
                if let Some(s) = parse_query_param(q, "scheme") {
                    if !s.trim().is_empty() {
                        scheme = s;
                    }
                }
            }
        } else if hash.trim().is_empty() {
            if let Some(h) = extract_32_hex(trimmed) {
                hash = h;
            }
        }
    }

    // Allow pasting full bifrost://<32-hex>/... or ironpass://<32-hex>/... directly into the hash box
    if !contacts::is_valid_hash(hash.trim()) {
        if let Some(h) = extract_32_hex(&hash) {
            if hash.trim().starts_with("ironpass://") && scheme == "bifrost" {
                scheme = "ironpass".to_string();
            }
            hash = h;
        }
    }

    // Auto-derive petname from label (or hash prefix) if left blank
    if petname.trim().is_empty() {
        let fallback_src = if !label.trim().is_empty() {
            label.trim().to_string()
        } else if hash.len() >= 8 {
            format!("node-{}", &hash[..8])
        } else {
            String::new()
        };
        let slug: String = fallback_src
            .to_ascii_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let trimmed_slug = slug.trim_matches('-').to_string();
        if !trimmed_slug.is_empty() {
            petname = trimmed_slug;
        }
    }

    if scheme.trim().is_empty() {
        scheme = "bifrost".to_string();
    }
    if cpath.trim().is_empty() {
        cpath = "/".to_string();
    }

    let entry = contacts::Contact {
        petname,
        label,
        hash,
        scheme,
        path: cpath,
        notes,
        updated_at: 0,
    };
    contacts::upsert_contact(entry)
}

fn spawn_mesh_handler(
    scheme: &'static str,
    rt: Arc<tokio::runtime::Runtime>,
    ctx: MeshCtx,
    request: Request<Vec<u8>>,
    responder: RequestAsyncResponder,
) {
    let uri = request.uri().to_string();
    let method = request.method().as_str().to_string();
    let body = request.body().clone();
    let mut hdrs = HashMap::new();
    for (k, v) in request.headers() {
        if let Ok(vs) = v.to_str() {
            hdrs.insert(k.as_str().to_lowercase(), vs.to_string());
        }
    }

    let (host, path) = parse_custom_uri(&uri, scheme);
    let client = Arc::clone(&ctx.client);

    rt.spawn(async move {
        if method.eq_ignore_ascii_case("OPTIONS") {
            responder.respond(cors_preflight_response());
            return;
        }
        if host.eq_ignore_ascii_case("home") {
            if path == "/" || path == "/index.html" {
                let html = ui::HOME_HTML
                    .replace("{{BIFROST_VERSION}}", env!("BIFROST_VERSION"))
                    .replace("{{BIFROST_SHORT_TAG}}", env!("BIFROST_SHORT_TAG"))
                    .replace("{{BIFROST_BUILD_TAG}}", env!("BIFROST_BUILD_TAG"));
                responder.respond(html_response(StatusCode::OK, html));
                return;
            }
            if path == "/showcase" || path == "/showcase/" {
                responder.respond(html_response(StatusCode::OK, sandbox::SHOWCASE_HTML.to_string()));
                return;
            }
            if path == "/icons/bifrost.png" {
                responder.respond(png_response(ICON_BIFROST_PNG));
                return;
            }
            if path == "/icons/citadel.png" {
                responder.respond(png_response(ICON_CITADEL_PNG));
                return;
            }
            if path == "/icons/ironpass.png" {
                responder.respond(png_response(ICON_IRONPASS_PNG));
                return;
            }
            if path == "/icons/huginn.png" {
                responder.respond(png_response(ICON_HUGINN_PNG));
                return;
            }
            if path == "/icons/bot-heimdal.png" {
                responder.respond(png_response(ICON_BOT_HEIMDAL_PNG));
                return;
            }
            if path == "/icons/bot-s3c.png" {
                responder.respond(png_response(ICON_BOT_S3C_PNG));
                return;
            }
            if path == "/icons/bot-andvari.png" {
                responder.respond(png_response(ICON_BOT_ANDVARI_PNG));
                return;
            }
            if path == "/icons/bot-brokk.png" {
                responder.respond(png_response(ICON_BOT_BROKK_PNG));
                return;
            }
            if path == "/js/jsqr.js" {
                let resp = Response::builder()
                    .status(StatusCode::OK)
                    .header(header::CONTENT_TYPE, "application/javascript; charset=utf-8")
                    .header("Access-Control-Allow-Origin", "*")
                    .header("Cache-Control", "public, max-age=86400")
                    .body(JSQR_BUNDLE.to_vec())
                    .unwrap();
                responder.respond(resp);
                return;
            }
            if path == "/vendor/leaflet.css" {
                let resp = Response::builder()
                    .status(StatusCode::OK)
                    .header(header::CONTENT_TYPE, "text/css; charset=utf-8")
                    .header("Access-Control-Allow-Origin", "*")
                    .header("Cache-Control", "public, max-age=86400")
                    .body(LEAFLET_CSS.to_vec())
                    .unwrap();
                responder.respond(resp);
                return;
            }
            if path == "/vendor/leaflet.js" {
                let resp = Response::builder()
                    .status(StatusCode::OK)
                    .header(header::CONTENT_TYPE, "application/javascript; charset=utf-8")
                    .header("Access-Control-Allow-Origin", "*")
                    .header("Cache-Control", "public, max-age=86400")
                    .body(LEAFLET_JS.to_vec())
                    .unwrap();
                responder.respond(resp);
                return;
            }
            if path == "/qr-sheet" || path == "/qr-sheet/" {
                let peers = client.list_peers().await;
                let vault_hash = peers
                    .iter()
                    .find(|p| {
                        let a = p.alias.to_lowercase();
                        a.contains("ironpass") || a.contains("forge")
                    })
                    .or_else(|| peers.first())
                    .map(|p| p.hash.clone())
                    .unwrap_or_else(|| "local-demo".to_string());

                let mut public_base = "https://example.org/dpp".to_string();
                let mut live_items: Vec<dpp::QrTagItem> = Vec::new();
                if vault_hash != "local-demo" {
                    if let Ok(st) = client
                        .request(&vault_hash, "GET", "/api/status", HashMap::new(), Vec::new(), Duration::from_secs(4))
                        .await
                    {
                        if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&st.body) {
                            if let Some(u) = v.get("publicBaseUrl").and_then(|x| x.as_str()) {
                                let trimmed = u.trim().trim_end_matches('/');
                                if !trimmed.is_empty() {
                                    public_base = trimmed.to_string();
                                }
                            }
                        }
                    }
                    if let Ok(resp) = client
                        .request(&vault_hash, "GET", "/api/dpp/my-dpps", HashMap::new(), Vec::new(), Duration::from_secs(6))
                        .await
                    {
                        if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&resp.body) {
                            if let Some(arr) = v.get("dpps").and_then(|x| x.as_array()) {
                                for entry in arr {
                                    let id = entry.get("id").and_then(|x| x.as_str()).unwrap_or("").trim();
                                    if id.is_empty() {
                                        continue;
                                    }
                                    let title = entry
                                        .get("productName")
                                        .and_then(|x| x.as_str())
                                        .unwrap_or(id)
                                        .to_string();
                                    let sku = entry
                                        .get("gtin")
                                        .and_then(|x| x.as_str())
                                        .filter(|s| !s.is_empty())
                                        .unwrap_or(id)
                                        .to_string();
                                    live_items.push(dpp::QrTagItem {
                                        id: id.to_string(),
                                        title,
                                        sku,
                                        public_url: format!("{public_base}/{id}"),
                                    });
                                }
                            }
                        }
                    }
                }

                let html = if live_items.is_empty() {
                    dpp::render_qr_sheet_html(&vault_hash)
                } else {
                    dpp::render_qr_sheet_html_with_items(&vault_hash, &live_items)
                };
                responder.respond(html_response(StatusCode::OK, html));
                return;
            }
            if path == "/usb-vault" || path == "/usb-vault/" {
                responder.respond(html_response(StatusCode::OK, usb_vault_ui::USB_VAULT_HTML.to_string()));
                return;
            }
            if path == "/ghost-map" || path == "/ghost-map/" {
                responder.respond(html_response(StatusCode::OK, ghost_map_ui::GHOST_MAP_HTML.to_string()));
                return;
            }
            if path == "/api/peers" || path.starts_with("/api/peers?") {
                let peers = client.list_peers().await;
                let bookmarks = load_user_bookmarks();
                let detected_llm = ctx.llm_hash.clone().or_else(|| {
                    peers
                        .iter()
                        .find(|p| {
                            let a = p.alias.to_lowercase();
                            a.contains("npu") || a.contains("llm") || a.contains("ollama")
                        })
                        .map(|p| p.hash.clone())
                });
                let relays = client.configured_peers().await;
                let snap = ctx.relay_health.read().await.clone();
                let bridges = ctx.bridge_mgr.status_list().await;
                let brain_cfg = brains::load_registry();
                let live_brains = brains::resolve_live_brains(
                    &peers,
                    &brain_cfg,
                    ctx.llm_hash.as_deref(),
                    &ctx.llm_model,
                );
                let active_brains_count = live_brains.iter().filter(|b| b.active).count();
                let primary_brain_callsign = live_brains
                    .iter()
                    .find(|b| b.active)
                    .map(|b| b.callsign.clone());
                let active_bridge = bridges
                    .iter()
                    .find(|b| b.state == "connected" || b.state == "connected_external");
                let ai_online = active_brains_count > 0;
                let mut situation = compute_situation_json(&relays, &snap, &peers, ai_online);
                if let Some(obj) = situation.as_object_mut() {
                    if brain_cfg.offline_mode {
                        obj.insert("code".into(), serde_json::json!("offline_manual"));
                    }
                    obj.insert("offline_mode".into(), serde_json::json!(brain_cfg.offline_mode));
                    obj.insert("bridge_active".into(), serde_json::json!(active_bridge.is_some()));
                    obj.insert(
                        "bridge_label".into(),
                        serde_json::json!(active_bridge.map(|b| b.label.clone())),
                    );
                    obj.insert("active_brains".into(), serde_json::json!(active_brains_count));
                    obj.insert("primary_brain".into(), serde_json::json!(primary_brain_callsign));
                }
                let lan_devices = ctx.lan_scout.list_active();
                let app_skills = ctx.app_skills.read().await.clone();
                let cstats = cache::stats();
                let llm_key_configured = ctx.llm_key.read().await.is_some();
                let payload = serde_json::json!({
                    "ok": true,
                    "version": env!("BIFROST_VERSION"),
                    "git_sha": env!("BIFROST_GIT_SHA"),
                    "build_tag": env!("BIFROST_BUILD_TAG"),
                    "client_id": client.client_id(),
                    "client_pubkey_hex": client.client_pubkey_hex(),
                    "ifac_fingerprint": client.ifac_fingerprint(),
                    "identity": client.identity_name(),
                    "rns_listen": ctx.listen_label,
                    "lan_devices": lan_devices,
                    "relays": relays,
                    "relay_health": snap.results,
                    "bridges": bridges,
                    "brains": live_brains,
                    "offline_mode": brain_cfg.offline_mode,
                    "preferred_brain_hash": brain_cfg.preferred_hash,
                    "app_skills": app_skills,
                    "situation": situation,
                    "allow_hashes": ctx.allow_label,
                    "llm_hash": detected_llm,
                    "llm_model": ctx.llm_model,
                    "llm_key_configured": llm_key_configured,
                    "cache_files": cstats.files,
                    "cache_bytes": cstats.bytes,
                    "bookmarks": bookmarks,
                    "knowledge": knowledge::list_catalog(),
                    "node_locations": node_locations::load_locations(),
                    "peers": peers,
                });
                responder.respond(json_response(StatusCode::OK, payload.to_string()));
                return;
            }
            if path == "/api/knowledge/list" || path.starts_with("/api/knowledge/list?") {
                let cat = knowledge::list_catalog();
                responder.respond(json_response(
                    StatusCode::OK,
                    serde_json::json!({ "ok": true, "knowledge": cat }).to_string(),
                ));
                return;
            }
            if path == "/api/knowledge/save" || path.starts_with("/api/knowledge/save?") {
                let parsed = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
                let scope = parsed.get("scope").and_then(|v| v.as_str()).unwrap_or("brokk");
                let filename = parsed.get("filename").and_then(|v| v.as_str()).unwrap_or("");
                let content = parsed.get("content").and_then(|v| v.as_str()).unwrap_or("");
                match knowledge::save_entry(scope, filename, content) {
                    Ok(file) => {
                        let cat = knowledge::list_catalog();
                        responder.respond(json_response(
                            StatusCode::OK,
                            serde_json::json!({ "ok": true, "file": file, "knowledge": cat }).to_string(),
                        ));
                    }
                    Err(e) => responder.respond(json_response(
                        StatusCode::BAD_REQUEST,
                        serde_json::json!({ "ok": false, "error": e }).to_string(),
                    )),
                }
                return;
            }
            if path == "/api/knowledge/delete" || path.starts_with("/api/knowledge/delete?") {
                let q = path.split_once('?').map(|(_, q)| q).unwrap_or("");
                let scope = parse_query_param(q, "scope").unwrap_or_default();
                let filename = parse_query_param(q, "filename").unwrap_or_default();
                match knowledge::delete_entry(&scope, &filename) {
                    Ok(()) => {
                        let cat = knowledge::list_catalog();
                        responder.respond(json_response(
                            StatusCode::OK,
                            serde_json::json!({ "ok": true, "knowledge": cat }).to_string(),
                        ));
                    }
                    Err(e) => responder.respond(json_response(
                        StatusCode::BAD_REQUEST,
                        serde_json::json!({ "ok": false, "error": e }).to_string(),
                    )),
                }
                return;
            }
            if path == "/api/locations/list" || path.starts_with("/api/locations/list?") {
                let locs = node_locations::load_locations();
                responder.respond(json_response(
                    StatusCode::OK,
                    serde_json::json!({ "ok": true, "node_locations": locs }).to_string(),
                ));
                return;
            }
            if path == "/api/locations/save" || path.starts_with("/api/locations/save?") {
                let q = path.split_once('?').map(|(_, q)| q).unwrap_or("");
                let id = parse_query_param(q, "id").unwrap_or_default();
                let label = parse_query_param(q, "label").unwrap_or_default();
                let kind = parse_query_param(q, "kind").unwrap_or_else(|| "spark".to_string());
                let region = parse_query_param(q, "region").unwrap_or_default();
                let notes = parse_query_param(q, "notes").unwrap_or_default();
                let lat: f64 = parse_query_param(q, "lat")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(f64::NAN);
                let lon: f64 = parse_query_param(q, "lon")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(f64::NAN);
                let rf_km: f64 = parse_query_param(q, "rf_km")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0);
                match node_locations::upsert_location(node_locations::NodeLocation {
                    id,
                    label,
                    kind,
                    region,
                    lat,
                    lon,
                    rf_km,
                    notes,
                }) {
                    Ok(locs) => responder.respond(json_response(
                        StatusCode::OK,
                        serde_json::json!({ "ok": true, "node_locations": locs }).to_string(),
                    )),
                    Err(e) => responder.respond(json_response(
                        StatusCode::BAD_REQUEST,
                        serde_json::json!({ "ok": false, "error": e }).to_string(),
                    )),
                }
                return;
            }
            if path == "/api/locations/delete" || path.starts_with("/api/locations/delete?") {
                let q = path.split_once('?').map(|(_, q)| q).unwrap_or("");
                let id = parse_query_param(q, "id").unwrap_or_default();
                match node_locations::delete_location(&id) {
                    Ok(locs) => responder.respond(json_response(
                        StatusCode::OK,
                        serde_json::json!({ "ok": true, "node_locations": locs }).to_string(),
                    )),
                    Err(e) => responder.respond(json_response(
                        StatusCode::BAD_REQUEST,
                        serde_json::json!({ "ok": false, "error": e }).to_string(),
                    )),
                }
                return;
            }
            if path == "/api/brains/save" || path.starts_with("/api/brains/save?") {
                let q = path.split_once('?').map(|(_, q)| q).unwrap_or("");
                let hash = parse_query_param(q, "hash").unwrap_or_default();
                let callsign = parse_query_param(q, "callsign").unwrap_or_default();
                let model = parse_query_param(q, "model");
                let specialty = parse_query_param(q, "specialty");
                let role = parse_query_param(q, "role");
                let home = parse_query_param(q, "home").map(|v| v == "1" || v == "true");
                match brains::upsert_brain(
                    &hash,
                    &callsign,
                    model.as_deref(),
                    specialty.as_deref(),
                    role.as_deref(),
                    home,
                ) {
                    Ok(cfg) => {
                        let peers = client.list_peers().await;
                        let live = brains::resolve_live_brains(&peers, &cfg, ctx.llm_hash.as_deref(), &ctx.llm_model);
                        responder.respond(json_response(
                            StatusCode::OK,
                            serde_json::json!({ "ok": true, "brains": live }).to_string(),
                        ));
                    }
                    Err(e) => responder.respond(json_response(
                        StatusCode::BAD_REQUEST,
                        serde_json::json!({ "ok": false, "error": e }).to_string(),
                    )),
                }
                return;
            }
            if path == "/api/brains/prefer" || path.starts_with("/api/brains/prefer?") {
                let hash = path
                    .split_once('?')
                    .and_then(|(_, q)| parse_query_param(q, "hash"))
                    .unwrap_or_default();
                let pref_opt = if hash.trim().is_empty() || hash.eq_ignore_ascii_case("auto") {
                    None
                } else {
                    Some(hash.as_str())
                };
                match brains::set_preferred_brain(pref_opt) {
                    Ok(cfg) => {
                        let peers = client.list_peers().await;
                        let live = brains::resolve_live_brains(&peers, &cfg, ctx.llm_hash.as_deref(), &ctx.llm_model);
                        responder.respond(json_response(
                            StatusCode::OK,
                            serde_json::json!({ "ok": true, "preferred_brain_hash": cfg.preferred_hash, "brains": live }).to_string(),
                        ));
                    }
                    Err(e) => responder.respond(json_response(
                        StatusCode::BAD_REQUEST,
                        serde_json::json!({ "ok": false, "error": e }).to_string(),
                    )),
                }
                return;
            }
            if path == "/api/mode/offline" || path.starts_with("/api/mode/offline?") {
                let enabled = path
                    .split_once('?')
                    .and_then(|(_, q)| parse_query_param(q, "enabled"))
                    .map(|v| v == "1" || v == "true")
                    .unwrap_or(false);
                let _ = brains::set_offline_mode(enabled);
                if enabled {
                    ctx.bridge_mgr.stop_all();
                } else {
                    let snap = run_relay_health_probe(&client, &ctx.relay_health, true).await;
                    let reachable = snap.results.iter().filter(|r| r.reachable).count();
                    let peers_now = client.list_peers().await;
                    if reachable == 0 && peers_now.is_empty() {
                        for b in bridge::load_bridges().into_iter().filter(|b| b.auto_connect) {
                            if let Ok(st) = ctx.bridge_mgr.start_bridge(&b.id).await {
                                client.connect_peer(&st.local_addr).await;
                                let _ = run_relay_health_probe(&client, &ctx.relay_health, false).await;
                                break;
                            }
                        }
                    }
                }
                responder.respond(json_response(
                    StatusCode::OK,
                    serde_json::json!({ "ok": true, "offline_mode": enabled }).to_string(),
                ));
                return;
            }
            if path == "/api/mcp/discover" || path.starts_with("/api/mcp/discover?") {
                let skills = ghost_tools::discover_ghost_mcp_skills(&client).await;
                {
                    let mut guard = ctx.app_skills.write().await;
                    *guard = skills.clone();
                }
                responder.respond(json_response(
                    StatusCode::OK,
                    serde_json::json!({ "ok": true, "app_skills": skills }).to_string(),
                ));
                return;
            }
            if path == "/api/mcp/call" || path.starts_with("/api/mcp/call?") {
                let q = path.split_once('?').map(|(_, q)| q).unwrap_or("");
                let hash = parse_query_param(q, "hash").unwrap_or_default().trim().to_ascii_lowercase();
                let tool = parse_query_param(q, "tool").unwrap_or_default().trim().to_string();
                let args_val: serde_json::Value = if !body.is_empty() {
                    serde_json::from_slice(&body).unwrap_or_else(|_| serde_json::json!({}))
                } else if let Some(a) = parse_query_param(q, "args") {
                    serde_json::from_str(&a).unwrap_or_else(|_| serde_json::json!({}))
                } else {
                    serde_json::json!({})
                };
                if hash.len() != 32 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) || tool.is_empty() {
                    responder.respond(json_response(
                        StatusCode::BAD_REQUEST,
                        serde_json::json!({ "ok": false, "error": "Provide valid 32-hex hash and tool name" }).to_string(),
                    ));
                    return;
                }
                match ghost_tools::call_ghost_mcp(&client, &hash, &tool, args_val, Duration::from_secs(12)).await {
                    Ok((parsed, wire_bytes, latency_ms)) => {
                        let pretty = serde_json::to_string_pretty(&parsed).unwrap_or_default();
                        let out = serde_json::json!({
                            "ok": true,
                            "tool": tool,
                            "title": format!("GHOST-MCP · {tool}"),
                            "summary": format!("Executed `{tool}` directly over encrypted Reticulum in {latency_ms} ms ({wire_bytes} B encrypted, 0 HTTP sockets)."),
                            "latency_ms": latency_ms,
                            "dest_hash": hash,
                            "wire_bytes": wire_bytes,
                            "open_uri": format!("bifrost://{hash}/"),
                            "open_label": "OPEN GHOST APP →",
                            "code_output": pretty.chars().take(1600).collect::<String>(),
                            "analysis_prompt": format!("Summarize this live Ghost-MCP `{tool}` response in 2 concise sentences: {}", pretty.chars().take(500).collect::<String>()),
                        });
                        responder.respond(json_response(StatusCode::OK, out.to_string()));
                    }
                    Err(e) => {
                        responder.respond(json_response(
                            StatusCode::BAD_GATEWAY,
                            serde_json::json!({ "ok": false, "error": e }).to_string(),
                        ));
                    }
                }
                return;
            }
            if path == "/api/bridges" || path.starts_with("/api/bridges?") {
                let bridges = ctx.bridge_mgr.status_list().await;
                responder.respond(json_response(
                    StatusCode::OK,
                    serde_json::json!({ "ok": true, "bridges": bridges }).to_string(),
                ));
                return;
            }
            if path == "/api/bridges/save" || path.starts_with("/api/bridges/save?") {
                let q = path.split_once('?').map(|(_, q)| q).unwrap_or("");
                let cfg = bridge::TravelBridgeConfig {
                    id: parse_query_param(q, "id").unwrap_or_default(),
                    label: parse_query_param(q, "label").unwrap_or_default(),
                    kind: parse_query_param(q, "kind").unwrap_or_else(|| "ssh".into()),
                    target: parse_query_param(q, "target").unwrap_or_default(),
                    local_port: parse_query_param(q, "local_port")
                        .and_then(|s| s.parse::<u16>().ok())
                        .unwrap_or(14295),
                    remote_host: parse_query_param(q, "remote_host")
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or_else(|| "127.0.0.1".into()),
                    remote_port: parse_query_param(q, "remote_port")
                        .and_then(|s| s.parse::<u16>().ok())
                        .unwrap_or(14295),
                    auto_connect: parse_query_param(q, "auto_connect")
                        .map(|s| s != "0" && s != "false")
                        .unwrap_or(true),
                };
                match bridge::upsert_bridge(cfg) {
                    Ok(_) => {
                        let bridges = ctx.bridge_mgr.status_list().await;
                        responder.respond(json_response(
                            StatusCode::OK,
                            serde_json::json!({ "ok": true, "bridges": bridges }).to_string(),
                        ));
                    }
                    Err(e) => {
                        responder.respond(json_response(
                            StatusCode::BAD_REQUEST,
                            serde_json::json!({ "ok": false, "error": e }).to_string(),
                        ));
                    }
                }
                return;
            }
            if path == "/api/bridges/start" || path.starts_with("/api/bridges/start?") {
                let id = path
                    .split_once('?')
                    .and_then(|(_, q)| parse_query_param(q, "id"))
                    .unwrap_or_default();
                match ctx.bridge_mgr.start_bridge(&id).await {
                    Ok(st) => {
                        client.connect_peer(&st.local_addr).await;
                        let snap = run_relay_health_probe(&client, &ctx.relay_health, false).await;
                        let bridges = ctx.bridge_mgr.status_list().await;
                        responder.respond(json_response(
                            StatusCode::OK,
                            serde_json::json!({
                                "ok": true,
                                "bridge": st,
                                "bridges": bridges,
                                "relay_health": snap.results,
                            })
                            .to_string(),
                        ));
                    }
                    Err(e) => {
                        let bridges = ctx.bridge_mgr.status_list().await;
                        responder.respond(json_response(
                            StatusCode::BAD_GATEWAY,
                            serde_json::json!({ "ok": false, "error": e, "bridges": bridges }).to_string(),
                        ));
                    }
                }
                return;
            }
            if path == "/api/bridges/stop" || path.starts_with("/api/bridges/stop?") {
                let id = path
                    .split_once('?')
                    .and_then(|(_, q)| parse_query_param(q, "id"))
                    .unwrap_or_default();
                ctx.bridge_mgr.stop_bridge(&id);
                let bridges = ctx.bridge_mgr.status_list().await;
                responder.respond(json_response(
                    StatusCode::OK,
                    serde_json::json!({ "ok": true, "bridges": bridges }).to_string(),
                ));
                return;
            }
            if path == "/api/bridges/delete" || path.starts_with("/api/bridges/delete?") {
                let id = path
                    .split_once('?')
                    .and_then(|(_, q)| parse_query_param(q, "id"))
                    .unwrap_or_default();
                ctx.bridge_mgr.stop_bridge(&id);
                let _ = bridge::delete_bridge(&id);
                let bridges = ctx.bridge_mgr.status_list().await;
                responder.respond(json_response(
                    StatusCode::OK,
                    serde_json::json!({ "ok": true, "bridges": bridges }).to_string(),
                ));
                return;
            }
            if path == "/api/llm-key/save" || path.starts_with("/api/llm-key/save?") {
                let key_val = if !body.is_empty() {
                    serde_json::from_slice::<serde_json::Value>(&body)
                        .ok()
                        .and_then(|v| v.get("key").and_then(|k| k.as_str()).map(|s| s.to_string()))
                        .unwrap_or_default()
                } else {
                    path.split_once('?')
                        .and_then(|(_, q)| parse_query_param(q, "key"))
                        .unwrap_or_default()
                };
                match save_llm_api_key(&key_val) {
                    Ok(()) => {
                        {
                            let mut guard = ctx.llm_key.write().await;
                            *guard = Some(key_val.trim().to_string());
                        }
                        responder.respond(json_response(
                            StatusCode::OK,
                            serde_json::json!({ "ok": true, "llm_key_configured": true }).to_string(),
                        ));
                    }
                    Err(e) => {
                        responder.respond(json_response(
                            StatusCode::BAD_REQUEST,
                            serde_json::json!({ "ok": false, "error": e }).to_string(),
                        ));
                    }
                }
                return;
            }
            if path == "/api/relays/probe" || path.starts_with("/api/relays/probe?") {
                let snap = run_relay_health_probe(&client, &ctx.relay_health, true).await;
                let relays = client.configured_peers().await;
                let peers = client.list_peers().await;
                let ai_online = peers.iter().any(|p| {
                    p.active
                        && (ctx.llm_hash.as_deref() == Some(p.hash.as_str())
                            || p.alias.to_lowercase().contains("npu")
                            || p.alias.to_lowercase().contains("llm"))
                });
                let situation = compute_situation_json(&relays, &snap, &peers, ai_online);
                let out = serde_json::json!({
                    "ok": true,
                    "relays": relays,
                    "relay_health": snap.results,
                    "situation": situation,
                });
                responder.respond(json_response(StatusCode::OK, out.to_string()));
                return;
            }
            if path == "/api/cache/clear" || path.starts_with("/api/cache/clear?") {
                let removed = cache::clear();
                let cstats = cache::stats();
                let out = serde_json::json!({
                    "ok": true,
                    "removed": removed,
                    "cache_files": cstats.files,
                    "cache_bytes": cstats.bytes,
                });
                responder.respond(json_response(StatusCode::OK, out.to_string()));
                return;
            }
            if path == "/api/usb/status" || path.starts_with("/api/usb/status?") {
                let st = ctx.usb_vault.status();
                responder.respond(json_response(StatusCode::OK, serde_json::to_string(&st).unwrap_or_default()));
                return;
            }
            if path == "/api/usb/lock" || path.starts_with("/api/usb/lock?") {
                ctx.usb_vault.lock();
                let st = ctx.usb_vault.status();
                responder.respond(json_response(StatusCode::OK, serde_json::to_string(&st).unwrap_or_default()));
                return;
            }
            if (path == "/api/usb/unlock" || path.starts_with("/api/usb/unlock?")) && method.eq_ignore_ascii_case("POST") {
                let req_json: serde_json::Value = serde_json::from_slice(&body).unwrap_or(serde_json::Value::Null);
                let vault_path = req_json["vault_path"].as_str().unwrap_or("").trim();
                let passphrase = req_json["passphrase"].as_str().unwrap_or("");
                match ctx.usb_vault.unlock(vault_path, passphrase, &client.client_pubkey_hex()) {
                    Ok(()) => {
                        let st = ctx.usb_vault.status();
                        responder.respond(json_response(StatusCode::OK, serde_json::to_string(&st).unwrap_or_default()));
                    }
                    Err(err) => {
                        let out = serde_json::json!({ "ok": false, "error": err.to_string() });
                        responder.respond(json_response(StatusCode::BAD_REQUEST, out.to_string()));
                    }
                }
                return;
            }
            if (path == "/api/usb/put" || path.starts_with("/api/usb/put?")) && method.eq_ignore_ascii_case("POST") {
                let req_json: serde_json::Value = serde_json::from_slice(&body).unwrap_or(serde_json::Value::Null);
                let folder = req_json["folder"].as_str().unwrap_or("General");
                let filename = req_json["filename"].as_str().unwrap_or("");
                let data_b64 = req_json["data_b64"].as_str().unwrap_or("");
                match ctx.usb_vault.put_file_b64(folder, filename, data_b64) {
                    Ok(info) => {
                        let out = serde_json::json!({ "ok": true, "file": info });
                        responder.respond(json_response(StatusCode::OK, out.to_string()));
                    }
                    Err(err) => {
                        let out = serde_json::json!({ "ok": false, "error": err.to_string() });
                        responder.respond(json_response(StatusCode::BAD_REQUEST, out.to_string()));
                    }
                }
                return;
            }
            if path == "/api/usb/get" || path.starts_with("/api/usb/get?") {
                let name = path.split_once('?').and_then(|(_, q)| parse_query_param(q, "name")).unwrap_or_default();
                let dl = path.contains("download=1");
                match ctx.usb_vault.get_file_bytes(&name) {
                    Ok((orig_name, bytes)) => {
                        let lower = orig_name.to_ascii_lowercase();
                        let ct = if lower.ends_with(".jpg") || lower.ends_with(".jpeg") { "image/jpeg" }
                            else if lower.ends_with(".png") { "image/png" }
                            else if lower.ends_with(".svg") { "image/svg+xml" }
                            else if lower.ends_with(".pdf") { "application/pdf" }
                            else if lower.ends_with(".json") { "application/json" }
                            else if lower.ends_with(".txt") || lower.ends_with(".md") { "text/plain; charset=utf-8" }
                            else { "application/octet-stream" };
                        let mut b = Response::builder().status(StatusCode::OK).header(header::CONTENT_TYPE, ct);
                        if dl {
                            b = b.header(header::CONTENT_DISPOSITION, format!("attachment; filename=\"{orig_name}\""));
                        }
                        responder.respond(b.body(bytes).unwrap());
                    }
                    Err(err) => {
                        responder.respond(json_response(StatusCode::BAD_REQUEST, serde_json::json!({ "ok": false, "error": err.to_string() }).to_string()));
                    }
                }
                return;
            }
            if path == "/api/usb/save" || path.starts_with("/api/usb/save?") {
                let name = path.split_once('?').and_then(|(_, q)| parse_query_param(q, "name")).unwrap_or_default();
                match ctx.usb_vault.get_file_bytes(&name) {
                    Ok((orig_name, bytes)) => {
                        let dl_dir = std::env::var("HOME")
                            .map(|h| PathBuf::from(h).join("Downloads"))
                            .unwrap_or_else(|_| PathBuf::from("/tmp"));
                        let _ = std::fs::create_dir_all(&dl_dir);
                        let dest = dl_dir.join(&orig_name);
                        match std::fs::write(&dest, &bytes) {
                            Ok(()) => responder.respond(json_response(
                                StatusCode::OK,
                                serde_json::json!({ "ok": true, "saved_to": dest.display().to_string() }).to_string(),
                            )),
                            Err(e) => responder.respond(json_response(
                                StatusCode::INTERNAL_SERVER_ERROR,
                                serde_json::json!({ "ok": false, "error": e.to_string() }).to_string(),
                            )),
                        }
                    }
                    Err(err) => responder.respond(json_response(
                        StatusCode::BAD_REQUEST,
                        serde_json::json!({ "ok": false, "error": err.to_string() }).to_string(),
                    )),
                }
                return;
            }
            if path == "/api/usb/delete" || path.starts_with("/api/usb/delete?") {
                let name = path.split_once('?').and_then(|(_, q)| parse_query_param(q, "name")).unwrap_or_default();
                match ctx.usb_vault.delete_file(&name) {
                    Ok(()) => responder.respond(json_response(StatusCode::OK, serde_json::json!({ "ok": true }).to_string())),
                    Err(err) => responder.respond(json_response(StatusCode::BAD_REQUEST, serde_json::json!({ "ok": false, "error": err.to_string() }).to_string())),
                }
                return;
            }
            if path == "/api/usb/sess-list" || path.starts_with("/api/usb/sess-list?") {
                let hash = path
                    .split_once('?')
                    .and_then(|(_, q)| parse_query_param(q, "hash"))
                    .unwrap_or_else(|| "7b940270ec9ce7685a533112fd603723".to_string());
                let hdrs: HashMap<String, String> = ctx.usb_vault.human_headers().into_iter().collect();
                match client.request(&hash, "GET", "/api/files", hdrs, vec![], Duration::from_secs(20)).await {
                    Ok(resp) => responder.respond(json_response(StatusCode::OK, String::from_utf8_lossy(&resp.body).to_string())),
                    Err(err) => responder.respond(json_response(StatusCode::BAD_GATEWAY, serde_json::json!({ "ok": false, "error": err.to_string() }).to_string())),
                }
                return;
            }
            if (path == "/api/usb/sess-pull" || path.starts_with("/api/usb/sess-pull?")) && method.eq_ignore_ascii_case("POST") {
                let req_json: serde_json::Value = serde_json::from_slice(&body).unwrap_or(serde_json::Value::Null);
                let hash = req_json["hash"].as_str().unwrap_or("7b940270ec9ce7685a533112fd603723").trim();
                let url_path = req_json["url"].as_str().unwrap_or("").trim();
                let filename = req_json["name"].as_str().unwrap_or("asset.bin").trim();
                let folder = req_json["folder"].as_str().unwrap_or("Sessrumnir").trim();
                if url_path.is_empty() {
                    responder.respond(json_response(StatusCode::BAD_REQUEST, serde_json::json!({ "ok": false, "error": "Missing url" }).to_string()));
                    return;
                }
                let hdrs: HashMap<String, String> = ctx.usb_vault.human_headers().into_iter().collect();
                match client.request(hash, "GET", url_path, hdrs, vec![], Duration::from_secs(60)).await {
                    Ok(resp) => match ctx.usb_vault.put_file_bytes(folder, filename, &resp.body) {
                        Ok(info) => responder.respond(json_response(StatusCode::OK, serde_json::json!({ "ok": true, "file": info }).to_string())),
                        Err(err) => responder.respond(json_response(StatusCode::BAD_REQUEST, serde_json::json!({ "ok": false, "error": err.to_string() }).to_string())),
                    },
                    Err(err) => responder.respond(json_response(StatusCode::BAD_GATEWAY, serde_json::json!({ "ok": false, "error": err.to_string() }).to_string())),
                }
                return;
            }
            if path == "/api/relays/add" || path.starts_with("/api/relays/add?") {
                let addr = path
                    .split_once('?')
                    .and_then(|(_, q)| parse_query_param(q, "addr"))
                    .unwrap_or_default()
                    .trim()
                    .to_string();
                if addr.is_empty() || !addr.contains(':') {
                    let out = serde_json::json!({ "ok": false, "error": "Enter relay as host:port (e.g. 192.168.1.50:14290)" });
                    responder.respond(json_response(StatusCode::BAD_REQUEST, out.to_string()));
                    return;
                }
                client.connect_peer(&addr).await;
                let mut saved = load_saved_relays();
                if !saved.iter().any(|x| x == &addr) {
                    saved.push(addr.clone());
                    save_relays(&saved);
                }
                let relays = client.configured_peers().await;
                let snap = run_relay_health_probe(&client, &ctx.relay_health, false).await;
                responder.respond(json_response(
                    StatusCode::OK,
                    serde_json::json!({ "ok": true, "relays": relays, "relay_health": snap.results }).to_string(),
                ));
                return;
            }
            if path == "/api/relays/remove" || path.starts_with("/api/relays/remove?") {
                let addr = path
                    .split_once('?')
                    .and_then(|(_, q)| parse_query_param(q, "addr"))
                    .unwrap_or_default()
                    .trim()
                    .to_string();
                let mut saved = load_saved_relays();
                saved.retain(|x| x != &addr);
                save_relays(&saved);
                responder.respond(json_response(StatusCode::OK, serde_json::json!({ "ok": true, "relays": saved }).to_string()));
                return;
            }
            if path == "/api/bookmarks/toggle" || path.starts_with("/api/bookmarks/toggle?") {
                let q = path.split_once('?').map(|(_, q)| q).unwrap_or("");
                let uri = parse_query_param(q, "uri").unwrap_or_default().trim().to_string();
                let label = parse_query_param(q, "label").unwrap_or_default().trim().to_string();
                let icon = parse_query_param(q, "icon").unwrap_or_else(|| "🌐".to_string());
                if uri.is_empty() {
                    responder.respond(json_response(
                        StatusCode::BAD_REQUEST,
                        serde_json::json!({ "ok": false, "error": "Missing uri" }).to_string(),
                    ));
                    return;
                }
                let mut items = load_user_bookmarks();
                let existed = items.iter().any(|b| b.uri.eq_ignore_ascii_case(&uri));
                let pinned = if existed {
                    items.retain(|b| !b.uri.eq_ignore_ascii_case(&uri));
                    false
                } else {
                    items.push(Bookmark {
                        label: if label.is_empty() { "Ghost App".into() } else { label },
                        uri,
                        icon,
                        tone: String::new(),
                    });
                    true
                };
                match save_user_bookmarks(&items) {
                    Ok(()) => responder.respond(json_response(
                        StatusCode::OK,
                        serde_json::json!({ "ok": true, "pinned": pinned, "bookmarks": items }).to_string(),
                    )),
                    Err(e) => responder.respond(json_response(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        serde_json::json!({ "ok": false, "error": e }).to_string(),
                    )),
                }
                return;
            }
            if path == "/api/contacts/save" || path.starts_with("/api/contacts/save?") {
                let q = path.split_once('?').map(|(_, q)| q).unwrap_or("");
                let petname = parse_query_param(q, "petname").unwrap_or_default();
                let label = parse_query_param(q, "label").unwrap_or_default();
                let hash = parse_query_param(q, "hash").unwrap_or_default();
                let scheme = parse_query_param(q, "scheme").unwrap_or_else(|| "bifrost".to_string());
                let cpath = parse_query_param(q, "path").unwrap_or_else(|| "/".to_string());
                let notes = parse_query_param(q, "notes").unwrap_or_default();
                let card = parse_query_param(q, "card");
                match upsert_contact_from_fields(petname, label, hash, scheme, cpath, notes, card.as_deref()) {
                    Ok(list) => responder.respond(json_response(StatusCode::OK, serde_json::json!({ "ok": true, "contacts": list }).to_string())),
                    Err(err) => responder.respond(json_response(StatusCode::BAD_REQUEST, serde_json::json!({ "ok": false, "error": err }).to_string())),
                }
                return;
            }
            if path == "/api/contacts/delete" || path.starts_with("/api/contacts/delete?") {
                let petname = path.split_once('?').and_then(|(_, q)| parse_query_param(q, "petname")).unwrap_or_default();
                match contacts::delete_contact(&petname) {
                    Ok(list) => responder.respond(json_response(StatusCode::OK, serde_json::json!({ "ok": true, "contacts": list }).to_string())),
                    Err(err) => responder.respond(json_response(StatusCode::BAD_REQUEST, serde_json::json!({ "ok": false, "error": err }).to_string())),
                }
                return;
            }
            if path == "/api/contacts" || path.starts_with("/api/contacts?") {
                if method.eq_ignore_ascii_case("GET") {
                    let list = contacts::load_contacts();
                    let payload = serde_json::json!({
                        "ok": true,
                        "file": contacts::contacts_file_path().display().to_string(),
                        "contacts": list,
                    });
                    responder.respond(json_response(StatusCode::OK, payload.to_string()));
                    return;
                }
                if method.eq_ignore_ascii_case("POST") {
                    let req_json: serde_json::Value = match serde_json::from_slice(&body) {
                        Ok(v) => v,
                        Err(e) => {
                            let out = serde_json::json!({ "ok": false, "error": format!("Invalid JSON: {e}") });
                            responder.respond(json_response(StatusCode::BAD_REQUEST, out.to_string()));
                            return;
                        }
                    };
                    let petname = req_json.get("petname").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let label = req_json.get("label").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let hash = req_json.get("hash").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let scheme = req_json.get("scheme").and_then(|v| v.as_str()).unwrap_or("bifrost").to_string();
                    let cpath = req_json.get("path").and_then(|v| v.as_str()).unwrap_or("/").to_string();
                    let notes = req_json.get("notes").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let card = req_json.get("card").and_then(|v| v.as_str());
                    match upsert_contact_from_fields(petname, label, hash, scheme, cpath, notes, card) {
                        Ok(list) => responder.respond(json_response(StatusCode::OK, serde_json::json!({ "ok": true, "contacts": list }).to_string())),
                        Err(err) => responder.respond(json_response(StatusCode::BAD_REQUEST, serde_json::json!({ "ok": false, "error": err }).to_string())),
                    }
                    return;
                }
                if method.eq_ignore_ascii_case("DELETE") {
                    let petname = path.split_once('?').and_then(|(_, q)| parse_query_param(q, "petname")).unwrap_or_default();
                    match contacts::delete_contact(&petname) {
                        Ok(list) => responder.respond(json_response(StatusCode::OK, serde_json::json!({ "ok": true, "contacts": list }).to_string())),
                        Err(err) => responder.respond(json_response(StatusCode::BAD_REQUEST, serde_json::json!({ "ok": false, "error": err }).to_string())),
                    }
                    return;
                }
            }
            if path == "/api/pair/export" || path.starts_with("/api/pair/export?") {
                let mut relays = client.configured_peers().await;
                for r in load_saved_relays() {
                    if !relays.iter().any(|x| x == &r) {
                        relays.push(r);
                    }
                }
                let saved_nodes = contacts::load_contacts();
                let mut bms = pairing::load_bookmarks();
                if bms.is_empty() {
                    for c in saved_nodes.iter().take(5) {
                        bms.push(pairing::PairBookmark {
                            label: if c.label.is_empty() { c.petname.clone() } else { c.label.clone() },
                            uri: format!("{}://{}{}", if c.scheme.is_empty() { "bifrost" } else { &c.scheme }, c.hash, if c.path.is_empty() { "/" } else { &c.path }),
                            icon: "🔒".into(),
                            tone: "".into(),
                        });
                    }
                }
                let token = pairing::encode_pair_token(&relays, &saved_nodes, &bms);
                let qr_svg = pairing::render_pair_qr_svg(&token);
                let out = serde_json::json!({
                    "ok": true,
                    "token": token,
                    "qr_svg": qr_svg,
                    "relay_count": relays.len(),
                    "node_count": saved_nodes.len(),
                    "bookmark_count": bms.len(),
                    "client_id": client.client_id(),
                });
                responder.respond(json_response(StatusCode::OK, out.to_string()));
                return;
            }
            if path == "/api/pair/import" || path.starts_with("/api/pair/import?") {
                let token = path
                    .split_once('?')
                    .and_then(|(_, q)| parse_query_param(q, "token"))
                    .unwrap_or_else(|| String::from_utf8_lossy(&body).trim().to_string());
                match apply_pair_token(&token, &client).await {
                    Ok(out) => responder.respond(json_response(StatusCode::OK, out.to_string())),
                    Err(e) => responder.respond(json_response(StatusCode::BAD_REQUEST, serde_json::json!({ "ok": false, "error": e }).to_string())),
                }
                return;
            }
            if path == "/api/copy" || path.starts_with("/api/copy?") {
                let text = path
                    .split_once('?')
                    .and_then(|(_, q)| parse_query_param(q, "text"))
                    .unwrap_or_default();
                let ok = copy_to_system_clipboard(&text);
                responder.respond(json_response(StatusCode::OK, serde_json::json!({ "ok": ok }).to_string()));
                return;
            }
            if path == "/api/ghost-tool" || path.starts_with("/api/ghost-tool?") {
                let tool = path
                    .split_once('?')
                    .and_then(|(_, q)| parse_query_param(q, "tool"))
                    .unwrap_or_else(|| "mesh_peers".into());
                let gctx = ghost_tools::GhostToolContext {
                    preferred_vault_hash: None,
                    preferred_forge_hash: None,
                    llm_hash: ctx.llm_hash.clone(),
                    llm_model: ctx.llm_model.clone(),
                    ifac_fingerprint: client.ifac_fingerprint().map(|s| s.to_string()),
                    client_id: client.client_id().to_string(),
                };
                let out = ghost_tools::run_ghost_tool(&tool, &client, &gctx).await;
                let st = if out["ok"].as_bool().unwrap_or(false) { StatusCode::OK } else { StatusCode::BAD_GATEWAY };
                responder.respond(json_response(st, out.to_string()));
                return;
            }
            if (path == "/api/ai-chat" || path.starts_with("/api/ai-chat?"))
                && (method.eq_ignore_ascii_case("POST") || method.eq_ignore_ascii_case("GET"))
            {
                let t0 = Instant::now();
                let query_payload = path.split_once('?').and_then(|(_, q)| parse_query_param(q, "payload"));
                let req_json: serde_json::Value = if !body.is_empty() {
                    match serde_json::from_slice(&body) {
                        Ok(v) => v,
                        Err(e) => {
                            let out = serde_json::json!({ "ok": false, "error": format!("Invalid JSON body: {e}") });
                            responder.respond(json_response(StatusCode::BAD_REQUEST, out.to_string()));
                            return;
                        }
                    }
                } else if let Some(ref qp) = query_payload {
                    match serde_json::from_str(qp) {
                        Ok(v) => v,
                        Err(e) => {
                            let out = serde_json::json!({ "ok": false, "error": format!("Invalid JSON payload param: {e}") });
                            responder.respond(json_response(StatusCode::BAD_REQUEST, out.to_string()));
                            return;
                        }
                    }
                } else {
                    let out = serde_json::json!({ "ok": false, "error": "Empty AI chat payload" });
                    responder.respond(json_response(StatusCode::BAD_REQUEST, out.to_string()));
                    return;
                };

                let model = req_json
                    .get("model")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or(&ctx.llm_model)
                    .to_string();
                let enable_thinking = req_json
                    .get("enable_thinking")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let agent = req_json
                    .get("agent")
                    .and_then(|v| v.as_str())
                    .unwrap_or("bifrost")
                    .to_ascii_lowercase();

                let mut messages: Vec<serde_json::Value> = req_json
                    .get("messages")
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();

                let has_system = messages
                    .first()
                    .and_then(|m| m.get("role"))
                    .and_then(|r| r.as_str())
                    .map(|r| r == "system")
                    .unwrap_or(false);

                let mut delegated_bots: Vec<String> = Vec::new();
                let mut knowledge_sources: Vec<String> = Vec::new();
                if !has_system {
                    let gctx = ghost_tools::GhostToolContext {
                        preferred_vault_hash: None,
                        preferred_forge_hash: None,
                        llm_hash: ctx.llm_hash.clone(),
                        llm_model: ctx.llm_model.clone(),
                        ifac_fingerprint: client.ifac_fingerprint().map(|s| s.to_string()),
                        client_id: client.client_id().to_string(),
                    };
                    let mut sys_prompt = ghost_agent_system_prompt(&agent).to_string();
                    let snap_now = ctx.relay_health.read().await.clone();
                    if !snap_now.results.is_empty() {
                        let relay_lines: Vec<String> = snap_now
                            .results
                            .iter()
                            .map(|r| {
                                let st = if r.reachable {
                                    format!("CONNECTED ({} ms)", r.latency_ms.unwrap_or(1))
                                } else {
                                    format!("UNREACHABLE/{}", r.status.to_uppercase())
                                };
                                format!("{} [{}]: {} ({})", r.addr, r.scope.to_uppercase(), st, r.detail)
                            })
                            .collect();
                        sys_prompt.push_str("\n\n[LIVE RELAY STATUS — GROUND TRUTH]: ");
                        sys_prompt.push_str(&relay_lines.join(" | "));
                    }
                    let bridges_now = ctx.bridge_mgr.status_list().await;
                    if let Some(ab) = bridges_now
                        .iter()
                        .find(|b| b.state == "connected" || b.state == "connected_external")
                    {
                        sys_prompt.push_str(&format!(
                            "\n\n[ACTIVE CONNECTION TRANSPORT]: Connected via encrypted Port-443 Travel Bridge '{}' ({} -> {}), carrying end-to-end encrypted Reticulum packets over the current network.",
                            ab.label, ab.target, ab.local_addr
                        ));
                    }
                    if let Some(live_ctx) = ghost_tools::build_live_agent_context(&agent, &client, &gctx).await {
                        sys_prompt.push_str("\n\n[LIVE MESH TELEMETRY — REAL MEASUREMENTS]: ");
                        sys_prompt.push_str(&live_ctx);
                    }
                    let brain_cfg_prompt = brains::load_registry();
                    let peers_prompt = client.list_peers().await;
                    let fleet_brains = brains::resolve_live_brains(
                        &peers_prompt,
                        &brain_cfg_prompt,
                        ctx.llm_hash.as_deref(),
                        &ctx.llm_model,
                    );
                    if !fleet_brains.is_empty() {
                        let blines: Vec<String> = fleet_brains
                            .iter()
                            .map(|b| {
                                format!(
                                    "{} ({}, model={}, specialty={}, {})",
                                    b.callsign,
                                    if b.active { "ONLINE" } else { "OFFLINE" },
                                    b.model,
                                    b.specialty,
                                    if b.home { "HOME-SUITCASE" } else if b.preferred { "PINNED" } else { "PEER" }
                                )
                            })
                            .collect();
                        sys_prompt.push_str("\n\n[ACTIVE AI BRAIN FLEET]: ");
                        sys_prompt.push_str(&blines.join(" | "));
                    }
                    let skills_now = ctx.app_skills.read().await.clone();
                    if let Some(skills_line) = ghost_tools::format_skills_for_prompt(&skills_now, &agent) {
                        sys_prompt.push_str("\n\n");
                        sys_prompt.push_str(&skills_line);
                    }
                    let latest_user_text = messages
                        .iter()
                        .rev()
                        .find(|m| m.get("role").and_then(|r| r.as_str()) == Some("user"))
                        .and_then(|m| m.get("content").and_then(|c| c.as_str()))
                        .unwrap_or("");
                    let (del_ids, del_brief) =
                        ghost_tools::delegate_specialists_for_prompt(&agent, latest_user_text, &client, &gctx).await;
                    delegated_bots = del_ids;
                    if let Some(brief) = del_brief {
                        sys_prompt.push_str("\n\n");
                        sys_prompt.push_str(&brief);
                    }
                    if let Some((k_sources, k_ctx)) = knowledge::build_prompt_context(&agent, latest_user_text) {
                        knowledge_sources = k_sources;
                        sys_prompt.push_str("\n\n");
                        sys_prompt.push_str(&k_ctx);
                    }
                    messages.insert(
                        0,
                        serde_json::json!({
                            "role": "system",
                            "content": sys_prompt
                        }),
                    );
                }

                let brain_cfg = brains::load_registry();
                let peers_for_ai = client.list_peers().await;
                let live_brains = brains::resolve_live_brains(
                    &peers_for_ai,
                    &brain_cfg,
                    ctx.llm_hash.as_deref(),
                    &ctx.llm_model,
                );
                let candidate_brains: Vec<brains::LiveBrainView> = if brain_cfg.offline_mode {
                    // In strict Offline / Air-Gap Mode, ONLY allow a locally attached Home Suitcase Brain
                    live_brains.into_iter().filter(|b| b.active && b.home).collect()
                } else {
                    live_brains.into_iter().filter(|b| b.active).collect()
                };

                if candidate_brains.is_empty() {
                    if brain_cfg.offline_mode {
                        let out = serde_json::json!({
                            "ok": false,
                            "reason": "offline_manual",
                            "error": "BIFROST is in Offline / Air-Gap Mode and no local Home Suitcase Brain is connected. Switch back Online or use your offline tools (USB Vault, Ghost Map, QR Tags).",
                            "technical": "offline_mode=true in ~/.config/bifrost/brains.json; remote AI brains are paused.",
                        });
                        responder.respond(json_response(StatusCode::SERVICE_UNAVAILABLE, out.to_string()));
                        return;
                    }
                    let relays = client.configured_peers().await;
                    let snap = ctx.relay_health.read().await.clone();
                    let situation = compute_situation_json(&relays, &snap, &peers_for_ai, false);
                    let sit_code = situation["code"].as_str().unwrap_or("mesh_no_ai");
                    let friendly = match sit_code {
                        "setup_needed" => "No Reticulum relay is connected yet. Pair this device or add a relay to reach your local AI.",
                        "relays_unreachable" => "Your saved relays aren't reachable from this network right now, so local AI can't be reached. Offline tools (USB Vault, Ghost Map, QR Tags) are ready to use.",
                        "relay_listening" => "Your relay is connected, but no Ghost nodes or AI servers have announced yet.",
                        _ => "Your Ghost mesh is online, but no local Sovereign AI Brain (Ventuno Q / MIMIR) is currently active on this mesh.",
                    };
                    let out = serde_json::json!({
                        "ok": false,
                        "reason": sit_code,
                        "error": friendly,
                        "technical": "No local Sovereign AI peer connected. Start a citadel-vault-daemon pointing at your local Ollama/llama.cpp server or pass --llm-hash <128-bit-hash> (see docs/HOSTING_A_GHOST_SERVER.md).",
                        "situation": situation,
                        "relay_health": snap.results,
                    });
                    responder.respond(json_response(StatusCode::SERVICE_UNAVAILABLE, out.to_string()));
                    return;
                }

                let mut rns_hdrs = HashMap::new();
                rns_hdrs.insert("content-type".into(), "application/json".into());
                rns_hdrs.insert("accept".into(), "application/json".into());
                if let Some(ref key) = *ctx.llm_key.read().await {
                    rns_hdrs.insert("authorization".into(), format!("Bearer {key}"));
                }

                let mut last_err = String::new();
                for (attempt_idx, chosen_brain) in candidate_brains.iter().enumerate() {
                    let use_model = if chosen_brain.model.is_empty() {
                        model.clone()
                    } else {
                        chosen_brain.model.clone()
                    };
                    let upstream_payload = serde_json::json!({
                        "model": use_model,
                        "messages": messages,
                        "max_tokens": if enable_thinking { 1024 } else { 512 },
                        "temperature": 0.6,
                        "chat_template_kwargs": { "enable_thinking": enable_thinking }
                    });

                    match client
                        .request(
                            &chosen_brain.hash,
                            "POST",
                            "/v1/chat/completions",
                            rns_hdrs.clone(),
                            upstream_payload.to_string().into_bytes(),
                            Duration::from_secs(90),
                        )
                        .await
                    {
                        Ok(resp) => {
                            let latency_ms = (t0.elapsed().as_secs_f64() * 1000.0 * 10.0).round() / 10.0;
                            if resp.status < 200 || resp.status >= 300 {
                                let err_txt = String::from_utf8_lossy(&resp.body).to_string();
                                let out = if resp.status == 401 || resp.status == 403 {
                                    serde_json::json!({
                                        "ok": false,
                                        "reason": "ai_auth_required",
                                        "brain_callsign": chosen_brain.callsign,
                                        "status": resp.status,
                                        "error": format!("AI Brain {} requires an API key to chat.", chosen_brain.callsign),
                                        "technical": format!("Local AI peer ({}) returned HTTP {}: {}", chosen_brain.callsign, resp.status, err_txt),
                                    })
                                } else {
                                    serde_json::json!({
                                        "ok": false,
                                        "brain_callsign": chosen_brain.callsign,
                                        "status": resp.status,
                                        "error": format!("AI Brain {} returned HTTP {}: {}", chosen_brain.callsign, resp.status, err_txt),
                                    })
                                };
                                responder.respond(json_response(StatusCode::BAD_GATEWAY, out.to_string()));
                                return;
                            }
                            let parsed: serde_json::Value = match serde_json::from_slice(&resp.body) {
                                Ok(v) => v,
                                Err(e) => {
                                    let out = serde_json::json!({
                                        "ok": false,
                                        "error": format!("Invalid JSON from AI Brain {}: {e}", chosen_brain.callsign),
                                    });
                                    responder.respond(json_response(StatusCode::BAD_GATEWAY, out.to_string()));
                                    return;
                                }
                            };

                            let msg_obj = &parsed["choices"][0]["message"];
                            let raw_content = msg_obj["content"].as_str().unwrap_or("");
                            let reasoning_field = msg_obj["reasoning_content"]
                                .as_str()
                                .map(|s| s.trim().to_string())
                                .filter(|s| !s.is_empty());
                            let (reply, inline_think) = split_think_blocks(raw_content);
                            let thinking = reasoning_field.or(inline_think);
                            let resp_model = parsed["model"].as_str().unwrap_or(&use_model);
                            let tok_per_sec = parsed["timings"]["predicted_per_second"]
                                .as_f64()
                                .map(|v| (v * 10.0).round() / 10.0);

                            let out = serde_json::json!({
                                "ok": true,
                                "agent": agent,
                                "brain_callsign": chosen_brain.callsign,
                                "brain_role": chosen_brain.role,
                                "failover": attempt_idx > 0,
                                "delegated": delegated_bots,
                                "knowledge_sources": knowledge_sources,
                                "reply": reply,
                                "thinking": thinking,
                                "model": resp_model,
                                "dest_hash": resp.dest_hash,
                                "wire_bytes": resp.wire_bytes,
                                "chunks_cht2": resp.chunks_rx,
                                "latency_ms": latency_ms,
                                "tok_per_sec": tok_per_sec,
                            });
                            responder.respond(json_response(StatusCode::OK, out.to_string()));
                            return;
                        }
                        Err(e) => {
                            warn!(brain = %chosen_brain.callsign, hash = %chosen_brain.hash, error = %e, "AI Brain request failed; attempting failover to next brain if available");
                            last_err = format!("{} ({}): {e}", chosen_brain.callsign, chosen_brain.hash);
                        }
                    }
                }
                let out = serde_json::json!({
                    "ok": false,
                    "error": format!("All active AI Brains failed to respond. Last error: {last_err}"),
                });
                responder.respond(json_response(StatusCode::BAD_GATEWAY, out.to_string()));
                return;
            }
            if let Some((_, query)) = path.split_once('?') {
                if path.starts_with("/api/dpp-fetch") {
                    let target = parse_query_param(query, "target").unwrap_or_else(|| "default".into());
                    let req_path = parse_query_param(query, "path").unwrap_or_else(|| "/api/status".into());
                    let t0 = Instant::now();
                    match client
                        .request(&target, "GET", &req_path, HashMap::new(), Vec::new(), Duration::from_secs(12))
                        .await
                    {
                        Ok(resp) => {
                            let parsed_json: serde_json::Value = serde_json::from_slice(&resp.body)
                                .unwrap_or_else(|_| serde_json::Value::String(String::from_utf8_lossy(&resp.body).to_string()));
                            let out = serde_json::json!({
                                "ok": true,
                                "transport": "reticulum-rs-mit-inprocess",
                                "http_sockets_on_workstation": 0,
                                "dest_hash": resp.dest_hash,
                                "status": resp.status,
                                "wire_bytes": resp.wire_bytes,
                                "logical_bytes": resp.body.len(),
                                "chunks_cht2": resp.chunks_rx,
                                "was_gzip": resp.was_gzip,
                                "latency_ms": (t0.elapsed().as_secs_f64() * 1000.0 * 10.0).round() / 10.0,
                                "payload": parsed_json
                            });
                            responder.respond(json_response(StatusCode::OK, out.to_string()));
                        }
                        Err(e) => {
                            let out = serde_json::json!({ "ok": false, "error": e.to_string() });
                            responder.respond(json_response(StatusCode::BAD_GATEWAY, out.to_string()));
                        }
                    }
                    return;
                }
            }
            responder.respond(html_response(StatusCode::NOT_FOUND, "<h1>404 Not Found</h1>".into()));
            return;
        }

        // Native Same-Origin Reticulum Hash Dialing for Sovereign Ghost Apps (e.g. Huginn RNS):
        //   GET  /__bifrost_rns/peers                      -> list live announced Reticulum peers
        //   ANY  /__bifrost_rns/<32-hex-hash>/<sub_path>   -> dial peer directly over in-process Reticulum Link (0 CORS, 0 proxy sockets)
        if let Some(rest) = path.strip_prefix("/__bifrost_rns/") {
            if rest == "peers" || rest == "peers/" {
                let peers = client.list_peers().await;
                let payload = serde_json::json!({
                    "ok": true,
                    "self_host": host,
                    "identity": client.identity_name(),
                    "peers": peers,
                });
                responder.respond(json_response(StatusCode::OK, payload.to_string()));
                return;
            }
            let (target_hash, sub_path) = match rest.find('/') {
                Some(idx) => (&rest[..idx], &rest[idx..]),
                None => (rest, "/"),
            };
            let valid_hash = target_hash.len() == 32 && target_hash.bytes().all(|b| b.is_ascii_hexdigit());
            if !valid_hash {
                let out = serde_json::json!({
                    "ok": false,
                    "error": format!("Invalid 32-hex Reticulum destination hash: {target_hash}")
                });
                responder.respond(json_response(StatusCode::BAD_REQUEST, out.to_string()));
                return;
            }
            let target_lower = target_hash.to_ascii_lowercase();
            match client
                .request(&target_lower, &method, sub_path, hdrs, body, Duration::from_secs(25))
                .await
            {
                Ok(resp) => {
                    let st = StatusCode::from_u16(resp.status).unwrap_or(StatusCode::OK);
                    let mut builder = Response::builder()
                        .status(st)
                        .header("Access-Control-Allow-Origin", "*")
                        .header("x-bifrost-transport", "reticulum-rs-mit-inprocess-p2p")
                        .header("x-bifrost-target-hash", &target_lower);
                    let mut has_ct = false;
                    for (k, v) in resp.headers {
                        if k.eq_ignore_ascii_case("content-type") {
                            has_ct = true;
                        }
                        if let (Ok(hn), Ok(hv)) = (
                            header::HeaderName::from_bytes(k.as_bytes()),
                            header::HeaderValue::from_str(&v),
                        ) {
                            builder = builder.header(hn, hv);
                        }
                    }
                    if !has_ct {
                        builder = builder.header(header::CONTENT_TYPE, "application/json; charset=utf-8");
                    }
                    responder.respond(builder.body(resp.body).unwrap());
                }
                Err(e) => {
                    let out = serde_json::json!({
                        "ok": false,
                        "error": format!("Reticulum dial to {target_lower} failed: {e}")
                    });
                    responder.respond(json_response(StatusCode::BAD_GATEWAY, out.to_string()));
                }
            }
            return;
        }

        // Zero-DNS Local Sovereign Petname Resolution (`bifrost://forge/` -> 32-hex hash)
        let resolved_host = contacts::resolve_host_to_hash(&host);

        // Encrypted Local Immutable Asset Cache (Vite bundles, 3D twins, fonts/icons -> <15ms repeat loads)
        let cacheable = cache::is_cacheable_path(&method, &path);
        if cacheable {
            let ch_host = resolved_host.clone();
            let ch_path = path.clone();
            if let Ok(Some(hit)) = tokio::task::spawn_blocking(move || cache::get(&ch_host, &ch_path)).await {
                let st = StatusCode::from_u16(hit.status).unwrap_or(StatusCode::OK);
                let mut builder = Response::builder()
                    .status(st)
                    .header("Access-Control-Allow-Origin", "*")
                    .header("Access-Control-Expose-Headers", "x-bifrost-transport, x-bifrost-cache")
                    .header("x-bifrost-transport", "encrypted-local-cache")
                    .header("x-bifrost-cache", "HIT-ENC");
                let mut has_ct = false;
                for (k, v) in hit.headers {
                    if k.eq_ignore_ascii_case("content-type") {
                        has_ct = true;
                    }
                    if let (Ok(hn), Ok(hv)) = (
                        header::HeaderName::from_bytes(k.as_bytes()),
                        header::HeaderValue::from_str(&v),
                    ) {
                        builder = builder.header(hn, hv);
                    }
                }
                if !has_ct {
                    builder = builder.header(header::CONTENT_TYPE, "application/octet-stream");
                }
                responder.respond(builder.body(hit.body).unwrap());
                return;
            }
        }

        // Strip conditional cache headers: WebKitGTK incognito custom-scheme cannot satisfy empty 304 responses
        hdrs.remove("if-none-match");
        hdrs.remove("if-modified-since");

        // Live In-Process Reticulum Fetch -> 0-Port Ghost Linux Server (auto-retry once on dropped GET chunk)
        let req_timeout = if cacheable { Duration::from_secs(120) } else { Duration::from_secs(60) };
        let mut req_result = client
            .request(&resolved_host, &method, &path, hdrs.clone(), body.clone(), req_timeout)
            .await;
        if req_result.is_err() && method.eq_ignore_ascii_case("GET") {
            warn!(host = %resolved_host, path = %path, "Retrying GET over Reticulum after transient stream error");
            req_result = client
                .request(&resolved_host, &method, &path, hdrs, body, req_timeout)
                .await;
        }
        match req_result {
            Ok(resp) => {
                let is_still_encoded = resp
                    .headers
                    .iter()
                    .any(|(k, _)| k.eq_ignore_ascii_case("content-encoding"))
                    || resp.body.starts_with(&[0x1f, 0x8b]);
                if cacheable && resp.status == 200 && !is_still_encoded {
                    let put_host = resolved_host.clone();
                    let put_path = path.clone();
                    let put_status = resp.status;
                    let put_hdrs: Vec<(String, String)> = resp
                        .headers
                        .iter()
                        .filter(|(k, _)| !k.eq_ignore_ascii_case("content-encoding"))
                        .cloned()
                        .collect();
                    let put_body = resp.body.clone();
                    tokio::task::spawn_blocking(move || {
                        cache::put(&put_host, &put_path, put_status, &put_hdrs, &put_body);
                    });
                }
                let st = StatusCode::from_u16(resp.status).unwrap_or(StatusCode::OK);
                let mut builder = Response::builder()
                    .status(st)
                    .header("Access-Control-Allow-Origin", "*")
                    .header("Access-Control-Expose-Headers", "x-bifrost-transport, x-bifrost-cache")
                    .header("x-bifrost-transport", "reticulum-rs-mit-inprocess")
                    .header("x-bifrost-cache", if cacheable { "MISS-STORED" } else { "BYPASS" });
                let mut has_ct = false;
                for (k, v) in resp.headers {
                    if k.eq_ignore_ascii_case("content-type") {
                        has_ct = true;
                    }
                    if let (Ok(hn), Ok(hv)) = (
                        header::HeaderName::from_bytes(k.as_bytes()),
                        header::HeaderValue::from_str(&v),
                    ) {
                        builder = builder.header(hn, hv);
                    }
                }
                if !has_ct {
                    builder = builder.header(header::CONTENT_TYPE, "application/octet-stream");
                }
                responder.respond(builder.body(resp.body).unwrap());
            }
            Err(e) => {
                let relays = client.configured_peers().await;
                let snap = ctx.relay_health.read().await.clone();
                let reachable_count = snap.results.iter().filter(|r| r.reachable).count();
                let (headline, summary, hint) = if relays.is_empty() {
                    (
                        "Not connected to a Ghost Mesh yet",
                        "This Ghost App lives on a private Reticulum mesh, and no relay is configured on this device yet.",
                        "Return Home and click <strong>⚡ Pair</strong> or <strong>＋ Add Relay</strong> to connect your mesh.",
                    )
                } else if snap.checked && reachable_count == 0 {
                    (
                        "You're currently offline from your Ghost Mesh",
                        "None of your saved relays responded from this network. In-flight, hotel, or corporate Wi-Fi often blocks non-standard relay ports, or your home/lab relay is on another local network.",
                        "While offline, your <strong>USB Vault</strong>, <strong>Ghost Map</strong>, and <strong>QR Tags</strong> still work locally. Retry once you switch networks or add an alternate relay.",
                    )
                } else {
                    (
                        "This Ghost App isn't responding right now",
                        "Your relay is configured, but this specific destination node didn't answer. The server may be powered off, restarting, or requires Lock 2 Device ID authorization.",
                        "Return Home to see which Ghost nodes are currently online, or check your Device ID under <strong>⚡ Pair</strong>.",
                    )
                };
                let relays_txt = if relays.is_empty() {
                    "none configured".to_string()
                } else {
                    relays.join(", ")
                };
                let err_html = format!(
                    "<html><body style='background:#050907;color:#edf7f1;font-family:system-ui,-apple-system,sans-serif;padding:42px 24px;max-width:640px;margin:0 auto;line-height:1.55;'>\
                     <div style='background:rgba(11,20,15,0.95);border:1px solid rgba(148,198,168,0.22);border-radius:18px;padding:26px 28px;'>\
                       <div style='font-family:ui-monospace,monospace;font-size:11px;font-weight:800;letter-spacing:0.08em;color:#fcd34d;margin-bottom:8px;'>BIFROST · CONNECTION GUIDE</div>\
                       <h2 style='font-size:22px;font-weight:800;color:#ffffff;margin:0 0 10px 0;'>{headline}</h2>\
                       <p style='color:#cfe4d7;font-size:14px;margin:0 0 12px 0;'>{summary}</p>\
                       <p style='color:#93b0a0;font-size:13px;margin:0 0 20px 0;'>{hint}</p>\
                       <div style='display:flex;gap:10px;flex-wrap:wrap;margin-bottom:18px;'>\
                         <a style='background:linear-gradient(135deg,#84cc16,#10b981);color:#031108;padding:9px 16px;border-radius:999px;text-decoration:none;font-weight:800;font-size:13px;' href='bifrost://home/'>← Back to Home</a>\
                         <button onclick='window.location.reload()' style='background:rgba(56,189,248,0.14);border:1px solid rgba(56,189,248,0.45);color:#bae6fd;padding:9px 15px;border-radius:999px;cursor:pointer;font-weight:700;font-size:13px;'>↻ Retry</button>\
                         <a style='background:rgba(245,158,11,0.12);border:1px solid rgba(245,158,11,0.42);color:#fde68a;padding:9px 15px;border-radius:999px;text-decoration:none;font-weight:700;font-size:13px;' href='bifrost://home/usb-vault'>🔑 Open Offline USB Vault</a>\
                       </div>\
                       <details style='background:rgba(2,8,5,0.85);border:1px solid rgba(148,198,168,0.16);border-radius:10px;padding:10px 14px;font-family:ui-monospace,monospace;font-size:11.5px;color:#94a3b8;'>\
                         <summary style='cursor:pointer;color:#7dd3fc;font-weight:700;'>Technical Details</summary>\
                         <div style='margin-top:8px;word-break:break-word;'>Target: <code style='color:#e0f2fe;'>{resolved_host}{path}</code></div>\
                         <div style='margin-top:4px;word-break:break-word;'>Relays: <code style='color:#7dd3fc;'>{relays_txt}</code></div>\
                         <div style='margin-top:4px;color:#fca5a5;word-break:break-word;'>Error: {e}</div>\
                       </details>\
                     </div></body></html>"
                );
                responder.respond(html_response(StatusCode::BAD_GATEWAY, err_html));
            }
        }
    });
}

fn normalize_initial_url(raw: &str) -> String {
    let v = raw.trim();
    if let Some(idx) = v.find("#ip=") {
        let rest = v[idx + 4..].trim_start_matches('/');
        if !rest.is_empty() {
            return format!("ironpass://{rest}");
        }
    }
    if v.starts_with("bifrost://") || v.starts_with("ironpass://") || v.starts_with("citadel://") {
        v.to_string()
    } else {
        "bifrost://home/".to_string()
    }
}

#[cfg(target_os = "macos")]
fn init_macos_menu() -> Option<muda::Menu> {
    use muda::{Menu, PredefinedMenuItem, Submenu};
    let menu = Menu::new();
    let app_menu = Submenu::new("BIFROST", true);
    let _ = app_menu.append_items(&[
        &PredefinedMenuItem::about(None, None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::hide(None),
        &PredefinedMenuItem::hide_others(None),
        &PredefinedMenuItem::show_all(None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::quit(None),
    ]);
    let edit_menu = Submenu::new("Edit", true);
    let _ = edit_menu.append_items(&[
        &PredefinedMenuItem::undo(None),
        &PredefinedMenuItem::redo(None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::cut(None),
        &PredefinedMenuItem::copy(None),
        &PredefinedMenuItem::paste(None),
        &PredefinedMenuItem::select_all(None),
    ]);
    let window_menu = Submenu::new("Window", true);
    let _ = window_menu.append_items(&[
        &PredefinedMenuItem::minimize(None),
        &PredefinedMenuItem::maximize(None),
        &PredefinedMenuItem::close_window(None),
    ]);
    let _ = menu.append_items(&[&app_menu, &edit_menu, &window_menu]);
    menu.init_for_nsapp();
    Some(menu)
}

fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    let args = Args::parse();

    let client_identity = ClientIdentity::load_or_create(args.client_key_file.as_deref())?;
    if args.print_client_id {
        println!("{}", client_identity.client_id());
        return Ok(());
    }
    let ifac: Option<Arc<IfacKey>> =
        IfacKey::resolve(args.ifac_key.as_deref(), args.ifac_key_file.as_deref())?.map(Arc::new);

    let initial_url = args
        .positional_url
        .as_deref()
        .map(normalize_initial_url)
        .unwrap_or_else(|| normalize_initial_url(&args.start_url));

    let rt = Arc::new(tokio::runtime::Runtime::new()?);
    let rns_listen_opt = if args.no_listen {
        None
    } else {
        Some(args.rns_listen.clone())
    };

    // Merge CLI --rns-peer values with saved relays (~/.config/bifrost/peers.json) and persist new CLI relays
    let mut merged_peers = load_saved_relays();
    let mut added_new_cli_peer = false;
    for p in &args.rns_peers {
        let t = p.trim();
        if !t.is_empty() && !merged_peers.iter().any(|x| x == t) {
            merged_peers.push(t.to_string());
            added_new_cli_peer = true;
        }
    }
    if added_new_cli_peer {
        save_relays(&merged_peers);
    }

    let rns_client: Arc<CitadelRnsClient> = rt.block_on(CitadelRnsClient::start_with_security(
        &args.identity_name,
        rns_listen_opt.clone(),
        merged_peers,
        args.allow_hashes.clone(),
        ifac,
        client_identity,
    ));

    info!(
        start_url = %initial_url,
        web2_blocked = !args.allow_web2,
        "Launching BIFROST — The Reticulum Ghost Browser (0 local HTTP ports, RAM-only)"
    );

    let event_loop = EventLoop::new();
    #[cfg(target_os = "macos")]
    let _macos_menu = init_macos_menu();
    let window_icon = Icon::from_rgba(ICON_BIFROST_RGBA64.to_vec(), 64, 64).ok();
    let window_title = format!(
        "BIFROST {} ({}) — Zero-IP Ghost Browser · Powered by Reticulum",
        env!("BIFROST_VERSION"),
        env!("BIFROST_GIT_SHA")
    );
    let window = WindowBuilder::new()
        .with_title(window_title)
        .with_window_icon(window_icon)
        .with_inner_size(tao::dpi::LogicalSize::new(1600.0, 960.0))
        .with_maximized(true)
        .with_resizable(true)
        .build(&event_loop)?;

    let mut web_context = WebContext::default();

    let lan_scout = lan_scout::LanScout::start(&rt);
    let relay_health = Arc::new(RwLock::new(RelayHealthSnapshot::default()));
    let app_skills = Arc::new(RwLock::new(Vec::<ghost_tools::DiscoveredAppSkill>::new()));
    let bridge_mgr = bridge::TravelBridgeManager::new();
    {
        let client_mcp = Arc::clone(&rns_client);
        let skills_bg = Arc::clone(&app_skills);
        rt.spawn(async move {
            tokio::time::sleep(Duration::from_secs(6)).await;
            loop {
                if !brains::load_registry().offline_mode {
                    let discovered = ghost_tools::discover_ghost_mcp_skills(&client_mcp).await;
                    let mut guard = skills_bg.write().await;
                    *guard = discovered;
                }
                tokio::time::sleep(Duration::from_secs(30)).await;
            }
        });
    }
    {
        let client_probe = Arc::clone(&rns_client);
        let rh_probe = Arc::clone(&relay_health);
        let bm_probe = bridge_mgr.clone();
        rt.spawn(async move {
            let mut auto_bridge_tried = false;
            loop {
                if brains::load_registry().offline_mode {
                    tokio::time::sleep(Duration::from_secs(10)).await;
                    continue;
                }
                let snap = run_relay_health_probe(&client_probe, &rh_probe, false).await;
                let reachable = snap.results.iter().filter(|r| r.reachable).count();
                let peers_now = client_probe.list_peers().await;
                if !auto_bridge_tried && reachable == 0 && peers_now.is_empty() {
                    auto_bridge_tried = true;
                    let bridges = bridge::load_bridges();
                    for b in bridges.into_iter().filter(|b| b.auto_connect) {
                        info!(bridge_id = %b.id, target = %b.target, "Direct relays unreachable; auto-starting Travel Bridge over Port 443");
                        if let Ok(st) = bm_probe.start_bridge(&b.id).await {
                            client_probe.connect_peer(&st.local_addr).await;
                            let _ = run_relay_health_probe(&client_probe, &rh_probe, false).await;
                            break;
                        }
                    }
                }
                tokio::time::sleep(Duration::from_secs(20)).await;
            }
        });
    }

    let llm_key_state = Arc::new(RwLock::new(resolve_llm_api_key(args.llm_api_key.clone())));

    let mesh_ctx = MeshCtx {
        client: Arc::clone(&rns_client),
        lan_scout,
        relay_health: Arc::clone(&relay_health),
        app_skills: Arc::clone(&app_skills),
        bridge_mgr: bridge_mgr.clone(),
        listen_label: rns_listen_opt.clone(),
        allow_label: args.allow_hashes.clone(),
        llm_hash: args.llm_hash.clone(),
        llm_model: args.llm_model.clone(),
        llm_key: Arc::clone(&llm_key_state),
        usb_vault: usb_vault::UsbVaultState::default(),
    };

    let rt_bifrost = Arc::clone(&rt);
    let ctx_bifrost = mesh_ctx.clone();

    let rt_citadel = Arc::clone(&rt);
    let ctx_citadel = mesh_ctx;

    let rt_ironpass = Arc::clone(&rt);
    let client_ironpass = Arc::clone(&rns_client);

    let allow_web2 = args.allow_web2;

    let hud_script = ui::HUD_INIT_SCRIPT
        .replace("{{BIFROST_SHORT_TAG}}", env!("BIFROST_SHORT_TAG"))
        .replace("{{BIFROST_BUILD_TAG}}", env!("BIFROST_BUILD_TAG"));

    let rt_ipc = Arc::clone(&rt);
    let client_ipc = Arc::clone(&rns_client);

    let builder = WebViewBuilder::with_web_context(&mut web_context)
        .with_incognito(true)
        .with_devtools(true)
        .with_initialization_script(&hud_script)
        .with_ipc_handler(move |req: Request<String>| {
            // Only accept native IPC mutations from the local bifrost://home/ UI
            let origin_uri = req.uri().to_string();
            if !origin_uri.is_empty() && !origin_uri.starts_with("bifrost://home") && !origin_uri.starts_with("citadel://home") {
                return;
            }
            let Ok(v) = serde_json::from_str::<serde_json::Value>(req.body()) else {
                return;
            };
            let cmd = v.get("cmd").and_then(|c| c.as_str()).unwrap_or("");
            match cmd {
                "add_relay" => {
                    let addr = v.get("addr").and_then(|s| s.as_str()).unwrap_or("").trim().to_string();
                    if !addr.is_empty() && addr.contains(':') {
                        let mut saved = load_saved_relays();
                        if !saved.iter().any(|x| x == &addr) {
                            saved.push(addr.clone());
                            save_relays(&saved);
                        }
                        let c = Arc::clone(&client_ipc);
                        rt_ipc.spawn(async move {
                            c.connect_peer(&addr).await;
                        });
                    }
                }
                "remove_relay" => {
                    let addr = v.get("addr").and_then(|s| s.as_str()).unwrap_or("").trim().to_string();
                    if !addr.is_empty() {
                        let mut saved = load_saved_relays();
                        saved.retain(|x| x != &addr);
                        save_relays(&saved);
                    }
                }
                "save_contact" => {
                    let petname = v.get("petname").and_then(|s| s.as_str()).unwrap_or("").to_string();
                    let label = v.get("label").and_then(|s| s.as_str()).unwrap_or("").to_string();
                    let hash = v.get("hash").and_then(|s| s.as_str()).unwrap_or("").to_string();
                    let scheme = v.get("scheme").and_then(|s| s.as_str()).unwrap_or("bifrost").to_string();
                    let cpath = v.get("path").and_then(|s| s.as_str()).unwrap_or("/").to_string();
                    let notes = v.get("notes").and_then(|s| s.as_str()).unwrap_or("").to_string();
                    let card = v.get("card").and_then(|s| s.as_str());
                    let _ = upsert_contact_from_fields(petname, label, hash, scheme, cpath, notes, card);
                }
                "delete_contact" => {
                    let petname = v.get("petname").and_then(|s| s.as_str()).unwrap_or("");
                    let _ = contacts::delete_contact(petname);
                }
                "clear_cache" => {
                    let _ = cache::clear();
                }
                "copy_text" => {
                    let text = v.get("text").and_then(|s| s.as_str()).unwrap_or("");
                    let _ = copy_to_system_clipboard(text);
                }
                "import_pair" => {
                    let token = v.get("token").and_then(|s| s.as_str()).unwrap_or("").to_string();
                    if !token.is_empty() {
                        let c = Arc::clone(&client_ipc);
                        rt_ipc.spawn(async move {
                            let _ = apply_pair_token(&token, &c).await;
                        });
                    }
                }
                _ => {}
            }
        })
        .with_navigation_handler(move |url: String| {
            if url.starts_with("bifrost://")
                || url.starts_with("citadel://")
                || url.starts_with("ironpass://")
                || url == "about:blank"
                || url.starts_with("blob:bifrost://")
                || url.starts_with("blob:citadel://")
                || url.starts_with("data:")
            {
                return true;
            }
            if allow_web2 && (url.starts_with("http://") || url.starts_with("https://")) {
                return true;
            }
            warn!(blocked_url = %url, "[BIFROST-DROP] Blocked non-Reticulum egress");
            false
        })
        .with_asynchronous_custom_protocol("bifrost".into(), move |_webview_id, request, responder| {
            spawn_mesh_handler("bifrost", Arc::clone(&rt_bifrost), ctx_bifrost.clone(), request, responder);
        })
        .with_asynchronous_custom_protocol("citadel".into(), move |_webview_id, request, responder| {
            spawn_mesh_handler("citadel", Arc::clone(&rt_citadel), ctx_citadel.clone(), request, responder);
        })
        .with_asynchronous_custom_protocol("ironpass".into(), move |_webview_id, request, responder| {
            let uri = request.uri().to_string();
            let method = request.method().as_str().to_string();
            let body = request.body().clone();
            let (raw_host, path) = parse_custom_uri(&uri, "ironpass");
            let host = contacts::resolve_host_to_hash(&raw_host);
            let client = Arc::clone(&client_ironpass);

            rt_ironpass.spawn(async move {
                if method.eq_ignore_ascii_case("OPTIONS") {
                    responder.respond(cors_preflight_response());
                    return;
                }
                // Built-in Local Sandbox DPP & Live Hash-Chained IronPass Ledger (zero external servers!)
                if host.eq_ignore_ascii_case("local-demo") {
                    let clean_path = path.split('?').next().unwrap_or(&path).trim_matches('/');
                    if method.eq_ignore_ascii_case("POST") && clean_path.ends_with("/ledger") {
                        let dpp_id = clean_path
                            .strip_prefix("dpp/")
                            .unwrap_or(clean_path)
                            .strip_suffix("/ledger")
                            .unwrap_or("battery-01")
                            .trim_matches('/');
                        match sandbox::append_sandbox_ledger_event(dpp_id, &body) {
                            Ok(json_out) => responder.respond(json_response(StatusCode::OK, json_out)),
                            Err(e) => responder.respond(json_response(
                                StatusCode::BAD_REQUEST,
                                serde_json::json!({ "ok": false, "error": e }).to_string(),
                            )),
                        }
                        return;
                    }
                    let dpp_id = clean_path.strip_prefix("dpp/").unwrap_or("battery-01").trim_matches('/');
                    let t0 = Instant::now();
                    if let Some(raw_json) = sandbox::get_signed_sandbox_dpp_json(dpp_id) {
                        let latency_ms = t0.elapsed().as_secs_f64() * 1000.0;
                        let chunks = ((raw_json.len() + 399) / 400).max(1) as u32;
                        let page = dpp::render_visual_dpp(
                            &uri,
                            "local-demo",
                            &format!("/dpp/{dpp_id}"),
                            raw_json.len(),
                            raw_json.len(),
                            chunks,
                            false,
                            latency_ms,
                            &raw_json,
                        );
                        responder.respond(html_response(StatusCode::OK, page));
                    } else {
                        responder.respond(html_response(
                            StatusCode::NOT_FOUND,
                            "<h1>Sandbox DPP not found</h1><p><a href='bifrost://home/'>← Home</a></p>".into(),
                        ));
                    }
                    return;
                }

                if method.eq_ignore_ascii_case("POST") || path.trim_end_matches('/').ends_with("/ledger") {
                    let mut hdrs = HashMap::new();
                    hdrs.insert("accept".into(), "application/json".into());
                    if method.eq_ignore_ascii_case("POST") {
                        hdrs.insert("content-type".into(), "application/json".into());
                    }
                    match client
                        .request(&host, &method, &path, hdrs, body, Duration::from_secs(15))
                        .await
                    {
                        Ok(resp) => {
                            let st = StatusCode::from_u16(resp.status).unwrap_or(StatusCode::OK);
                            responder.respond(json_response(
                                st,
                                String::from_utf8_lossy(&resp.body).to_string(),
                            ));
                        }
                        Err(e) => {
                            let out = serde_json::json!({ "ok": false, "error": e.to_string() });
                            responder.respond(json_response(StatusCode::BAD_GATEWAY, out.to_string()));
                        }
                    }
                    return;
                }

                let t0 = Instant::now();
                let mut hdrs = HashMap::new();
                hdrs.insert("accept".into(), "application/json".into());
                match client
                    .request(&host, "GET", &path, hdrs, Vec::new(), Duration::from_secs(15))
                    .await
                {
                    Ok(resp) => {
                        let latency_ms = t0.elapsed().as_secs_f64() * 1000.0;
                        let page = dpp::render_visual_dpp(
                            &uri,
                            &resp.dest_hash,
                            &path,
                            resp.wire_bytes,
                            resp.body.len(),
                            resp.chunks_rx,
                            resp.was_gzip,
                            latency_ms,
                            &resp.body,
                        );
                        responder.respond(html_response(StatusCode::OK, page));
                    }
                    Err(e) => {
                        let err_html = format!(
                            "<html><body style='background:#020503;color:#fca5a5;font-family:monospace;padding:32px'>\
                             <h2>IRONPASS // DPP FETCH FAILED</h2><p>{e}</p>\
                             <p><a style='color:#84cc16' href='bifrost://home/'>← Return to bifrost://home/</a></p></body></html>"
                        );
                        responder.respond(html_response(StatusCode::BAD_GATEWAY, err_html));
                    }
                }
            });
        })
        .with_url(&initial_url);

    #[cfg(target_os = "linux")]
    let _webview = builder.build_gtk(window.default_vbox().expect("GTK vbox"))?;
    #[cfg(not(target_os = "linux"))]
    let _webview = builder.build(&window)?;

    let bridge_mgr_exit = bridge_mgr.clone();
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            bridge_mgr_exit.stop_all();
            *control_flow = ControlFlow::Exit;
        }
    });
}
