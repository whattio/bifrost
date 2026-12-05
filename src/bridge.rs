//! BIFROST Travel Bridge Manager — Zero-Port Encrypted Relays over Port 443
//!
//! Manages optional user-configured local bridge tunnels (`ssh -N -L` or
//! `cloudflared access tcp`) saved in `~/.config/bifrost/bridges.json`.
//! All Reticulum traffic inside the bridge remains end-to-end encrypted
//! (512-bit Curve25519 + AES-256-CBC + HMAC-SHA256).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tracing::{info, warn};

fn default_true() -> bool {
    true
}

fn default_remote_host() -> String {
    "127.0.0.1".to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TravelBridgeConfig {
    pub id: String,
    pub label: String,
    /// "ssh" or "cloudflared"
    pub kind: String,
    /// SSH host alias (from ~/.ssh/config) or Cloudflare Access TCP hostname
    pub target: String,
    pub local_port: u16,
    #[serde(default = "default_remote_host")]
    pub remote_host: String,
    #[serde(default)]
    pub remote_port: u16,
    #[serde(default = "default_true")]
    pub auto_connect: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct TravelBridgeStatus {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub target: String,
    pub local_addr: String,
    pub local_port: u16,
    pub remote_host: String,
    pub remote_port: u16,
    pub auto_connect: bool,
    /// "standby" | "connecting" | "connected" | "connected_external" | "error"
    pub state: String,
    pub detail: String,
    pub managed: bool,
}

struct RunningBridge {
    child: Option<Child>,
    state: String,
    detail: String,
    started_at: u64,
}

#[derive(Clone, Default)]
pub struct TravelBridgeManager {
    running: Arc<Mutex<HashMap<String, RunningBridge>>>,
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn bridges_file_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".config").join("bifrost").join("bridges.json")
}

pub fn load_bridges() -> Vec<TravelBridgeConfig> {
    let p = bridges_file_path();
    let Ok(raw) = std::fs::read_to_string(&p) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<TravelBridgeConfig>>(&raw).unwrap_or_default()
}

pub fn save_bridges(list: &[TravelBridgeConfig]) -> Result<(), String> {
    let p = bridges_file_path();
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Failed creating config dir: {e}"))?;
    }
    let json = serde_json::to_string_pretty(list).map_err(|e| format!("Serialize error: {e}"))?;
    std::fs::write(&p, json).map_err(|e| format!("Write error: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn is_safe_target(s: &str) -> bool {
    let t = s.trim();
    if t.is_empty() || t.len() > 160 || t.starts_with('-') {
        return false;
    }
    t.chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '@'))
}

fn is_safe_host(s: &str) -> bool {
    let t = s.trim();
    if t.is_empty() || t.len() > 128 || t.starts_with('-') {
        return false;
    }
    t.chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':'))
}

fn slug_id(raw: &str) -> String {
    let s: String = raw
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let trimmed = s.trim_matches('-').to_string();
    if trimmed.is_empty() {
        format!("bridge-{}", unix_now() % 100_000)
    } else {
        trimmed.chars().take(32).collect()
    }
}

pub fn upsert_bridge(mut cfg: TravelBridgeConfig) -> Result<Vec<TravelBridgeConfig>, String> {
    cfg.kind = cfg.kind.trim().to_ascii_lowercase();
    if cfg.kind != "ssh" && cfg.kind != "cloudflared" {
        return Err("Bridge type must be 'ssh' or 'cloudflared'.".into());
    }
    cfg.target = cfg.target.trim().to_string();
    if !is_safe_target(&cfg.target) {
        return Err("Invalid host/hostname. Use letters, numbers, dots, dashes, or underscores.".into());
    }
    if cfg.local_port < 1024 {
        return Err("Local port must be between 1024 and 65535 (e.g. 14295).".into());
    }
    if cfg.remote_host.trim().is_empty() {
        cfg.remote_host = "127.0.0.1".into();
    } else if !is_safe_host(&cfg.remote_host) {
        return Err("Invalid remote host.".into());
    }
    if cfg.remote_port == 0 {
        cfg.remote_port = cfg.local_port;
    }
    if cfg.label.trim().is_empty() {
        cfg.label = format!("{} (Port 443)", cfg.target);
    } else {
        cfg.label = cfg.label.trim().to_string();
    }
    if cfg.id.trim().is_empty() {
        cfg.id = slug_id(&cfg.label);
    } else {
        cfg.id = slug_id(&cfg.id);
    }

    let mut list = load_bridges();
    if let Some(existing) = list.iter_mut().find(|b| b.id == cfg.id) {
        *existing = cfg;
    } else {
        list.push(cfg);
    }
    save_bridges(&list)?;
    Ok(list)
}

pub fn delete_bridge(id: &str) -> Result<Vec<TravelBridgeConfig>, String> {
    let mut list = load_bridges();
    list.retain(|b| b.id != id);
    save_bridges(&list)?;
    Ok(list)
}

fn find_binary(candidates: &[&str], fallback: &str) -> String {
    for c in candidates {
        if std::path::Path::new(c).exists() {
            return (*c).to_string();
        }
    }
    fallback.to_string()
}

async fn is_local_port_open(port: u16) -> bool {
    let addr = format!("127.0.0.1:{port}");
    matches!(
        tokio::time::timeout(Duration::from_millis(250), tokio::net::TcpStream::connect(&addr)).await,
        Ok(Ok(_))
    )
}

impl TravelBridgeManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reap any exited children and return live status for all saved bridges.
    pub async fn status_list(&self) -> Vec<TravelBridgeStatus> {
        let configs = load_bridges();
        let mut out = Vec::with_capacity(configs.len());

        for cfg in configs {
            let local_addr = format!("127.0.0.1:{}", cfg.local_port);
            let port_open = is_local_port_open(cfg.local_port).await;

            let (state, detail, managed) = {
                let mut map = self.running.lock().unwrap();
                if let Some(entry) = map.get_mut(&cfg.id) {
                    if let Some(ref mut child) = entry.child {
                        match child.try_wait() {
                            Ok(Some(status)) => {
                                entry.child = None;
                                entry.state = "error".into();
                                entry.detail = format!("Bridge process exited ({status})");
                            }
                            Ok(None) => {
                                if port_open {
                                    entry.state = "connected".into();
                                    entry.detail = format!("Active over Port 443 → {local_addr}");
                                } else if unix_now().saturating_sub(entry.started_at) > 12 {
                                    entry.state = "connecting".into();
                                    entry.detail = "Still opening port-443 tunnel...".into();
                                }
                            }
                            Err(e) => {
                                entry.state = "error".into();
                                entry.detail = format!("Process error: {e}");
                            }
                        }
                    } else if port_open {
                        entry.state = "connected_external".into();
                        entry.detail = format!("Using active tunnel on {local_addr}");
                    }
                    (entry.state.clone(), entry.detail.clone(), entry.child.is_some())
                } else if port_open {
                    (
                        "connected_external".into(),
                        format!("Already active on {local_addr} (external tunnel)"),
                        false,
                    )
                } else {
                    (
                        "standby".into(),
                        format!("Ready · bridges {} over Port 443", cfg.target),
                        false,
                    )
                }
            };

            out.push(TravelBridgeStatus {
                id: cfg.id,
                label: cfg.label,
                kind: cfg.kind,
                target: cfg.target,
                local_addr,
                local_port: cfg.local_port,
                remote_host: cfg.remote_host,
                remote_port: cfg.remote_port,
                auto_connect: cfg.auto_connect,
                state,
                detail,
                managed,
            });
        }

        out
    }

    pub async fn start_bridge(&self, id: &str) -> Result<TravelBridgeStatus, String> {
        let configs = load_bridges();
        let cfg = configs
            .into_iter()
            .find(|b| b.id == id)
            .ok_or_else(|| format!("Travel bridge '{id}' not found."))?;

        let local_addr = format!("127.0.0.1:{}", cfg.local_port);

        // If an external tunnel is already forwarding this exact local port, reuse it cleanly!
        if is_local_port_open(cfg.local_port).await {
            {
                let mut map = self.running.lock().unwrap();
                let already_managed = map
                    .get(&cfg.id)
                    .map(|e| e.child.is_some())
                    .unwrap_or(false);
                if !already_managed {
                    map.insert(
                        cfg.id.clone(),
                        RunningBridge {
                            child: None,
                            state: "connected_external".into(),
                            detail: format!("Connected via active tunnel on {local_addr}"),
                            started_at: unix_now(),
                        },
                    );
                }
            }
            return self
                .status_list()
                .await
                .into_iter()
                .find(|s| s.id == id)
                .ok_or_else(|| "Bridge status unavailable".into());
        }

        // Stop any stale child for this bridge id first
        self.stop_bridge(id);

        let mut cmd = if cfg.kind == "cloudflared" {
            let bin = find_binary(
                &[
                    "/opt/homebrew/bin/cloudflared",
                    "/usr/local/bin/cloudflared",
                    "/usr/bin/cloudflared",
                ],
                "cloudflared",
            );
            let mut c = Command::new(bin);
            c.args([
                "access",
                "tcp",
                "--hostname",
                &cfg.target,
                "--url",
                &local_addr,
            ]);
            c
        } else {
            let bin = find_binary(&["/usr/bin/ssh", "/usr/local/bin/ssh"], "ssh");
            let forward = format!(
                "127.0.0.1:{}:{}:{}",
                cfg.local_port,
                cfg.remote_host,
                if cfg.remote_port == 0 { cfg.local_port } else { cfg.remote_port }
            );
            let mut c = Command::new(bin);
            c.args([
                "-N",
                "-o",
                "BatchMode=yes",
                "-o",
                "ExitOnForwardFailure=yes",
                "-o",
                "ServerAliveInterval=15",
                "-o",
                "ServerAliveCountMax=3",
                "-o",
                "ConnectTimeout=10",
                "-L",
                &forward,
                &cfg.target,
            ]);
            c
        };

        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());

        let child = cmd
            .spawn()
            .map_err(|e| format!("Failed launching {} bridge: {e}", cfg.kind))?;

        info!(bridge_id = %cfg.id, kind = %cfg.kind, target = %cfg.target, local_addr = %local_addr, "Started BIFROST Travel Bridge");

        {
            let mut map = self.running.lock().unwrap();
            map.insert(
                cfg.id.clone(),
                RunningBridge {
                    child: Some(child),
                    state: "connecting".into(),
                    detail: format!("Opening encrypted Port 443 tunnel to {}...", cfg.target),
                    started_at: unix_now(),
                },
            );
        }

        // Wait up to 8s for local port to open or child to exit
        for _ in 0..32 {
            if is_local_port_open(cfg.local_port).await {
                let mut map = self.running.lock().unwrap();
                if let Some(entry) = map.get_mut(&cfg.id) {
                    entry.state = "connected".into();
                    entry.detail = format!("Active over Port 443 → {local_addr}");
                }
                break;
            }
            let exited_msg = {
                let mut map = self.running.lock().unwrap();
                if let Some(entry) = map.get_mut(&cfg.id) {
                    if let Some(ref mut ch) = entry.child {
                        match ch.try_wait() {
                            Ok(Some(st)) => {
                                let mut err_buf = String::new();
                                if let Some(mut se) = ch.stderr.take() {
                                    use std::io::Read;
                                    let _ = se.read_to_string(&mut err_buf);
                                }
                                let clean = err_buf
                                    .lines()
                                    .rev()
                                    .find(|l| !l.trim().is_empty())
                                    .unwrap_or("")
                                    .trim()
                                    .chars()
                                    .take(180)
                                    .collect::<String>();
                                entry.child = None;
                                entry.state = "error".into();
                                entry.detail = if clean.is_empty() {
                                    format!("Tunnel exited ({st})")
                                } else {
                                    clean
                                };
                                Some(entry.detail.clone())
                            }
                            _ => None,
                        }
                    } else {
                        None
                    }
                } else {
                    None
                }
            };
            if let Some(msg) = exited_msg {
                warn!(bridge_id = %cfg.id, error = %msg, "Travel Bridge exited during startup");
                return Err(msg);
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }

        self.status_list()
            .await
            .into_iter()
            .find(|s| s.id == id)
            .ok_or_else(|| "Bridge status unavailable".into())
    }

    pub fn stop_bridge(&self, id: &str) {
        let mut map = self.running.lock().unwrap();
        if let Some(mut entry) = map.remove(id) {
            if let Some(ref mut ch) = entry.child {
                let _ = ch.kill();
                let _ = ch.wait();
                info!(bridge_id = %id, "Stopped BIFROST Travel Bridge");
            }
        }
    }

    pub fn stop_all(&self) {
        let mut map = self.running.lock().unwrap();
        for (id, mut entry) in map.drain() {
            if let Some(ref mut ch) = entry.child {
                let _ = ch.kill();
                let _ = ch.wait();
                info!(bridge_id = %id, "Cleaned up Travel Bridge on exit");
            }
        }
    }
}
