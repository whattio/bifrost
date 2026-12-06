//! Private Local Geographic Pin Registry for BIFROST Ghost Nodes, Relays & LoRa Sparks
//!
//! Stores operator-assigned coordinates strictly on the local machine in
//! `~/.config/bifrost/node_locations.json` (`chmod 600`).
//! Zero cloud sync, zero external tile calls required, never committed to git.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct NodeLocation {
    /// Node identifier: 32-hex Reticulum hash, relay `host:port`, or custom slug (e.g. `lora-gw-01`)
    pub id: String,
    /// Optional human-friendly label shown on the map
    #[serde(default)]
    pub label: String,
    /// Category: `spark` | `ai` | `relay` | `site` | `app` | `workstation`
    #[serde(default = "default_kind")]
    pub kind: String,
    /// Region badge (e.g. `Skåne`, `Nordic`, `Gulf`, `Field Kit`)
    #[serde(default)]
    pub region: String,
    pub lat: f64,
    pub lon: f64,
    /// Optional LoRa / RF coverage ring radius in km (`0.0` = no ring)
    #[serde(default)]
    pub rf_km: f64,
    /// Optional hardware / antenna / role notes
    #[serde(default)]
    pub notes: String,
}

fn default_kind() -> String {
    "spark".to_string()
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NodeLocationsFile {
    #[serde(default)]
    pub nodes: Vec<NodeLocation>,
}

pub fn locations_file_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home)
        .join(".config")
        .join("bifrost")
        .join("node_locations.json")
}

pub fn load_locations() -> Vec<NodeLocation> {
    load_locations_from(&locations_file_path())
}

pub fn load_locations_from(path: &Path) -> Vec<NodeLocation> {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str::<NodeLocationsFile>(&raw)
        .map(|f| f.nodes)
        .unwrap_or_default()
}

pub fn save_locations_to(path: &Path, nodes: &[NodeLocation]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed creating config dir: {e}"))?;
    }
    let payload = NodeLocationsFile {
        nodes: nodes.to_vec(),
    };
    let json =
        serde_json::to_string_pretty(&payload).map_err(|e| format!("Serialize error: {e}"))?;
    std::fs::write(path, json).map_err(|e| format!("Write error: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn upsert_location(entry: NodeLocation) -> Result<Vec<NodeLocation>, String> {
    upsert_location_in(&locations_file_path(), entry)
}

pub fn upsert_location_in(path: &Path, mut entry: NodeLocation) -> Result<Vec<NodeLocation>, String> {
    entry.id = entry.id.trim().to_string();
    if entry.id.is_empty() || entry.id.len() > 128 {
        return Err("Node ID must be 1–128 characters.".into());
    }
    if !entry.lat.is_finite() || entry.lat < -90.0 || entry.lat > 90.0 {
        return Err("Latitude must be between -90 and 90.".into());
    }
    if !entry.lon.is_finite() || entry.lon < -180.0 || entry.lon > 180.0 {
        return Err("Longitude must be between -180 and 180.".into());
    }
    if !entry.rf_km.is_finite() || entry.rf_km < 0.0 {
        entry.rf_km = 0.0;
    }
    if entry.rf_km > 250.0 {
        entry.rf_km = 250.0;
    }
    entry.label = entry.label.trim().chars().take(80).collect();
    entry.region = entry.region.trim().chars().take(48).collect();
    entry.notes = entry.notes.trim().chars().take(200).collect();
    entry.kind = match entry.kind.trim().to_ascii_lowercase().as_str() {
        "spark" | "lora" => "spark".into(),
        "ai" | "npu" | "brain" => "ai".into(),
        "relay" | "backbone" => "relay".into(),
        "site" | "vault" => "site".into(),
        "workstation" | "you" => "workstation".into(),
        _ => "app".into(),
    };

    let mut list = load_locations_from(path);
    if let Some(existing) = list
        .iter_mut()
        .find(|n| n.id.eq_ignore_ascii_case(&entry.id))
    {
        *existing = entry;
    } else {
        list.push(entry);
    }
    save_locations_to(path, &list)?;
    Ok(list)
}

pub fn delete_location(id: &str) -> Result<Vec<NodeLocation>, String> {
    delete_location_in(&locations_file_path(), id)
}

pub fn delete_location_in(path: &Path, id: &str) -> Result<Vec<NodeLocation>, String> {
    let target = id.trim();
    if target.is_empty() {
        return Err("Node ID is required.".into());
    }
    let mut list = load_locations_from(path);
    list.retain(|n| !n.id.eq_ignore_ascii_case(target));
    save_locations_to(path, &list)?;
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tmp_path(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("bifrost_loc_test_{tag}_{nanos}.json"))
    }

    #[test]
    fn upsert_load_and_delete_private_locations() {
        let p = tmp_path("roundtrip");
        let saved = upsert_location_in(
            &p,
            NodeLocation {
                id: "2eabb41c6e706f7a046a0f7574478ef3".into(),
                label: "LoRa Field 01".into(),
                kind: "lora".into(),
                region: "Skåne".into(),
                lat: 55.72,
                lon: 13.02,
                rf_km: 15.0,
                notes: "Heltec V4 868 MHz".into(),
            },
        )
        .expect("save should succeed");
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].kind, "spark");

        // Update existing id
        let updated = upsert_location_in(
            &p,
            NodeLocation {
                id: "2eabb41c6e706f7a046a0f7574478ef3".into(),
                label: "LoRa Field 01 Roof".into(),
                kind: "spark".into(),
                region: "Nordic".into(),
                lat: 55.73,
                lon: 13.03,
                rf_km: 22.0,
                notes: "868 MHz external antenna".into(),
            },
        )
        .expect("update should succeed");
        assert_eq!(updated.len(), 1);
        assert_eq!(updated[0].label, "LoRa Field 01 Roof");
        assert_eq!(updated[0].rf_km, 22.0);

        let after_del =
            delete_location_in(&p, "2eabb41c6e706f7a046a0f7574478ef3").expect("delete ok");
        assert!(after_del.is_empty());
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn rejects_invalid_coordinates() {
        let p = tmp_path("invalid");
        let err = upsert_location_in(
            &p,
            NodeLocation {
                id: "bad-node".into(),
                label: "Bad".into(),
                kind: "spark".into(),
                region: "".into(),
                lat: 120.0,
                lon: 13.0,
                rf_km: 5.0,
                notes: "".into(),
            },
        );
        assert!(err.is_err());
        let _ = std::fs::remove_file(&p);
    }
}
