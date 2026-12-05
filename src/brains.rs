//! BIFROST Multi-Brain Registry & Offline Mode State
//!
//! Manages multiple local Sovereign AI Brains (Arduino Ventuno Q 40 TOPS NPUs,
//! MIMIR GPU servers, or Field Suitcase enclaves) using clean NATO phonetic
//! callsigns (`ALPHA`, `BRAVO`, `CHARLIE`, `DELTA`, ...) saved in
//! `~/.config/bifrost/brains.json` (`chmod 600`).

use citadel_rns_rs::client::PeerSummary;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const NATO_CALLSIGNS: &[&str] = &[
    "ALPHA", "BRAVO", "CHARLIE", "DELTA", "ECHO", "FOXTROT", "GOLF", "HOTEL",
];

fn default_specialty() -> String {
    "general".to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BrainEntry {
    pub callsign: String,
    pub hash: String,
    #[serde(default)]
    pub model: String,
    #[serde(default = "default_specialty")]
    pub specialty: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub home: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct BrainRegistryConfig {
    /// Optional pinned 32-hex brain hash; `None` means Auto-Route (Home -> Active -> Failover).
    #[serde(default)]
    pub preferred_hash: Option<String>,
    /// Strict local-only Offline / Air-Gap Mode (disables WAN travel bridges & remote probing).
    #[serde(default)]
    pub offline_mode: bool,
    #[serde(default)]
    pub brains: Vec<BrainEntry>,
}

#[derive(Clone, Debug, Serialize)]
pub struct LiveBrainView {
    pub callsign: String,
    pub hash: String,
    pub alias: String,
    pub model: String,
    pub specialty: String,
    pub role: String,
    pub home: bool,
    pub active: bool,
    pub preferred: bool,
    pub requests: u64,
    pub wire_bytes: u64,
}

pub fn brains_file_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home)
        .join(".config")
        .join("bifrost")
        .join("brains.json")
}

pub fn load_registry() -> BrainRegistryConfig {
    let p = brains_file_path();
    let Ok(raw) = std::fs::read_to_string(&p) else {
        return BrainRegistryConfig::default();
    };
    serde_json::from_str::<BrainRegistryConfig>(&raw).unwrap_or_default()
}

pub fn save_registry(cfg: &BrainRegistryConfig) -> Result<(), String> {
    let p = brains_file_path();
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Failed creating config dir: {e}"))?;
    }
    let json = serde_json::to_string_pretty(cfg).map_err(|e| format!("Serialize error: {e}"))?;
    std::fs::write(&p, json).map_err(|e| format!("Write error: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn is_ai_peer(p: &PeerSummary, known_hashes: &[String], cli_llm_hash: Option<&str>) -> bool {
    let h = p.hash.to_ascii_lowercase();
    if let Some(cli) = cli_llm_hash {
        if h == cli.to_ascii_lowercase() {
            return true;
        }
    }
    if known_hashes.iter().any(|k| k.eq_ignore_ascii_case(&h)) {
        return true;
    }
    let a = p.alias.to_ascii_lowercase();
    a.contains("npu")
        || a.contains("llm")
        || a.contains("ollama")
        || a.contains("mimir")
        || a.contains("brain")
}

fn next_free_callsign(used: &[String]) -> String {
    for c in NATO_CALLSIGNS {
        if !used.iter().any(|u| u.eq_ignore_ascii_case(c)) {
            return (*c).to_string();
        }
    }
    format!("BRAIN-{}", used.len() + 1)
}

/// Combines saved `brains.json` metadata with live discovered Reticulum AI peers,
/// ordered by routing priority: Preferred -> Home Suitcase Brain -> Active -> Standby.
pub fn resolve_live_brains(
    peers: &[PeerSummary],
    cfg: &BrainRegistryConfig,
    cli_llm_hash: Option<&str>,
    default_model: &str,
) -> Vec<LiveBrainView> {
    let known_hashes: Vec<String> = cfg.brains.iter().map(|b| b.hash.to_ascii_lowercase()).collect();
    let mut used_callsigns: Vec<String> = cfg.brains.iter().map(|b| b.callsign.clone()).collect();
    let mut views: Vec<LiveBrainView> = Vec::new();
    let mut seen: Vec<String> = Vec::new();

    // 1. Live discovered AI peers first
    for p in peers {
        if !is_ai_peer(p, &known_hashes, cli_llm_hash) {
            continue;
        }
        let h = p.hash.to_ascii_lowercase();
        seen.push(h.clone());
        let saved = cfg.brains.iter().find(|b| b.hash.eq_ignore_ascii_case(&h));
        let callsign = if let Some(s) = saved {
            s.callsign.clone()
        } else {
            let c = next_free_callsign(&used_callsigns);
            used_callsigns.push(c.clone());
            c
        };
        let preferred = cfg
            .preferred_hash
            .as_deref()
            .map(|ph| ph.eq_ignore_ascii_case(&h))
            .unwrap_or(false);
        views.push(LiveBrainView {
            callsign,
            hash: h,
            alias: p.alias.clone(),
            model: saved
                .filter(|s| !s.model.trim().is_empty())
                .map(|s| s.model.clone())
                .unwrap_or_else(|| default_model.to_string()),
            specialty: saved
                .map(|s| s.specialty.clone())
                .unwrap_or_else(default_specialty),
            role: saved
                .filter(|s| !s.role.trim().is_empty())
                .map(|s| s.role.clone())
                .unwrap_or_else(|| "Ventuno Q 40 TOPS NPU".into()),
            home: saved.map(|s| s.home).unwrap_or(false),
            active: p.active,
            preferred,
            requests: p.requests,
            wire_bytes: p.wire_bytes,
        });
    }

    // 2. Also list offline registered brains so the operator sees their full fleet (e.g. ALPHA, BRAVO, DELTA)
    for b in &cfg.brains {
        let h = b.hash.to_ascii_lowercase();
        if seen.iter().any(|x| x == &h) {
            continue;
        }
        let preferred = cfg
            .preferred_hash
            .as_deref()
            .map(|ph| ph.eq_ignore_ascii_case(&h))
            .unwrap_or(false);
        views.push(LiveBrainView {
            callsign: b.callsign.clone(),
            hash: h,
            alias: b.callsign.clone(),
            model: if b.model.trim().is_empty() {
                default_model.to_string()
            } else {
                b.model.clone()
            },
            specialty: b.specialty.clone(),
            role: if b.role.trim().is_empty() {
                "Ventuno Q 40 TOPS NPU".into()
            } else {
                b.role.clone()
            },
            home: b.home,
            active: false,
            preferred,
            requests: 0,
            wire_bytes: 0,
        });
    }

    // Sort: active first -> preferred -> home -> callsign
    views.sort_by(|a, b| {
        b.active
            .cmp(&a.active)
            .then_with(|| b.preferred.cmp(&a.preferred))
            .then_with(|| b.home.cmp(&a.home))
            .then_with(|| a.callsign.cmp(&b.callsign))
    });
    views
}

pub fn upsert_brain(
    hash: &str,
    callsign: &str,
    model: Option<&str>,
    specialty: Option<&str>,
    role: Option<&str>,
    home: Option<bool>,
) -> Result<BrainRegistryConfig, String> {
    let clean_hash = hash.trim().to_ascii_lowercase();
    if clean_hash.len() != 32 || !clean_hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Brain hash must be a 32-character hex Reticulum address.".into());
    }
    let clean_callsign = callsign.trim().to_ascii_uppercase();
    if clean_callsign.is_empty() || clean_callsign.len() > 24 {
        return Err("Callsign must be 1–24 characters (e.g. ALPHA, BRAVO, CHARLIE, DELTA).".into());
    }
    let mut cfg = load_registry();
    if let Some(existing) = cfg
        .brains
        .iter_mut()
        .find(|b| b.hash.eq_ignore_ascii_case(&clean_hash))
    {
        existing.callsign = clean_callsign;
        if let Some(m) = model.filter(|s| !s.trim().is_empty()) {
            existing.model = m.trim().to_string();
        }
        if let Some(sp) = specialty.filter(|s| !s.trim().is_empty()) {
            existing.specialty = sp.trim().to_ascii_lowercase();
        }
        if let Some(r) = role.filter(|s| !s.trim().is_empty()) {
            existing.role = r.trim().to_string();
        }
        if let Some(hm) = home {
            existing.home = hm;
        }
    } else {
        cfg.brains.push(BrainEntry {
            callsign: clean_callsign,
            hash: clean_hash,
            model: model.unwrap_or("").trim().to_string(),
            specialty: specialty
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("general")
                .trim()
                .to_ascii_lowercase(),
            role: role
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("Ventuno Q 40 TOPS NPU")
                .trim()
                .to_string(),
            home: home.unwrap_or(false),
        });
    }
    save_registry(&cfg)?;
    Ok(cfg)
}

pub fn set_preferred_brain(hash: Option<&str>) -> Result<BrainRegistryConfig, String> {
    let mut cfg = load_registry();
    cfg.preferred_hash = hash
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit()));
    save_registry(&cfg)?;
    Ok(cfg)
}

pub fn set_offline_mode(enabled: bool) -> Result<BrainRegistryConfig, String> {
    let mut cfg = load_registry();
    cfg.offline_mode = enabled;
    save_registry(&cfg)?;
    Ok(cfg)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_peer(hash: &str, alias: &str, active: bool) -> PeerSummary {
        PeerSummary {
            hash: hash.into(),
            alias: alias.into(),
            active,
            requests: 0,
            wire_bytes: 0,
            logical_bytes: 0,
            chunks_rx: 0,
            last_seen_ts: 0,
        }
    }

    #[test]
    fn resolves_preferred_and_home_brain_priority() {
        let cfg = BrainRegistryConfig {
            preferred_hash: Some("22222222222222222222222222222222".into()),
            offline_mode: false,
            brains: vec![
                BrainEntry {
                    callsign: "DELTA".into(),
                    hash: "11111111111111111111111111111111".into(),
                    model: "qwen3-4b-npu".into(),
                    specialty: "general".into(),
                    role: "Ventuno Q".into(),
                    home: false,
                },
                BrainEntry {
                    callsign: "BRAVO".into(),
                    hash: "22222222222222222222222222222222".into(),
                    model: "qwen3-4b-npu".into(),
                    specialty: "general".into(),
                    role: "Ventuno Q".into(),
                    home: true,
                },
            ],
        };
        let peers = vec![
            fake_peer("11111111111111111111111111111111", "ventuno-npu-llm", true),
            fake_peer("22222222222222222222222222222222", "ventuno-bravo-npu", true),
        ];
        let live = resolve_live_brains(&peers, &cfg, None, "qwen3-4b-npu");
        assert_eq!(live.len(), 2);
        assert_eq!(live[0].callsign, "BRAVO");
        assert!(live[0].preferred);
        assert_eq!(live[1].callsign, "DELTA");
    }
}
