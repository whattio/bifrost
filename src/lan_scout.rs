//! BIFROST Passive LAN ESP32-S3 Hardware Scout (`UDP 14299`)
//!
//! Zero-DNS, zero-cloud passive UDP listener that automatically detects any
//! SINDRI-forged ESP32-S3 board (`BifrostNode.h`, `proto == "bifrost-esp32-v1"`)
//! announcing on the local LAN so it appears live inside BIFROST's `📡 NODES`
//! drawer and Brokk's `⚡ Silicon & Thermal` telemetry tool.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::net::UdpSocket;
use tracing::{info, warn};

pub const DISCOVERY_UDP_PORT: u16 = 14299;
const STALE_AFTER_SECS: u64 = 35;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LanEsp32Device {
    pub name: String,
    pub board: String,
    pub ip: String,
    pub port: u16,
    pub mac: String,
    pub rssi: i32,
    pub temp_c: Option<f64>,
    pub has_camera: bool,
    pub last_seen_ts: u64,
}

#[derive(Deserialize)]
struct BeaconPacket {
    proto: String,
    name: String,
    #[serde(default)]
    board: String,
    #[serde(default)]
    ip: String,
    #[serde(default = "default_port")]
    port: u16,
    #[serde(default)]
    mac: String,
    #[serde(default)]
    rssi: i32,
    #[serde(rename = "tempC")]
    temp_c: Option<f64>,
    #[serde(rename = "hasCamera", default)]
    has_camera: bool,
}

fn default_port() -> u16 {
    80
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[derive(Clone, Default)]
pub struct LanScout {
    devices: Arc<RwLock<HashMap<String, LanEsp32Device>>>,
}

impl LanScout {
    pub fn start(rt: &tokio::runtime::Runtime) -> Self {
        let scout = Self::default();
        let store = Arc::clone(&scout.devices);
        rt.spawn(async move {
            let bind_addr = format!("0.0.0.0:{DISCOVERY_UDP_PORT}");
            match UdpSocket::bind(&bind_addr).await {
                Ok(sock) => {
                    let _ = sock.set_broadcast(true);
                    info!(addr = %bind_addr, "LAN ESP32-S3 Scout listening (UDP bifrost-esp32-v1)");
                    let mut buf = [0u8; 2048];
                    loop {
                        match sock.recv_from(&mut buf).await {
                            Ok((n, src)) => {
                                if let Some(dev) = parse_beacon(&buf[..n], src) {
                                    let key = if !dev.mac.is_empty() {
                                        dev.mac.clone()
                                    } else {
                                        format!("{}:{}", dev.name, dev.ip)
                                    };
                                    if let Ok(mut map) = store.write() {
                                        map.insert(key, dev);
                                    }
                                }
                            }
                            Err(e) => {
                                warn!(error = %e, "LAN scout recv_from error");
                                tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                            }
                        }
                    }
                }
                Err(e) => {
                    warn!(addr = %bind_addr, error = %e, "LAN ESP32-S3 Scout port already bound (another listener active)");
                }
            }
        });
        scout
    }

    pub fn list_active(&self) -> Vec<LanEsp32Device> {
        let cutoff = now_secs().saturating_sub(STALE_AFTER_SECS);
        let mut out: Vec<LanEsp32Device> = Vec::new();
        if let Ok(mut map) = self.devices.write() {
            map.retain(|_, d| d.last_seen_ts >= cutoff);
            out.extend(map.values().cloned());
        }
        out.sort_by(|a, b| a.name.cmp(&b.name));
        out
    }
}

pub fn parse_beacon(raw: &[u8], src: SocketAddr) -> Option<LanEsp32Device> {
    let pkt: BeaconPacket = serde_json::from_slice(raw).ok()?;
    if pkt.proto != "bifrost-esp32-v1" || pkt.name.trim().is_empty() {
        return None;
    }
    let ip = if pkt.ip.trim().is_empty() {
        src.ip().to_string()
    } else {
        pkt.ip.trim().to_string()
    };
    Some(LanEsp32Device {
        name: pkt.name.trim().chars().take(48).collect(),
        board: if pkt.board.trim().is_empty() {
            "esp32-s3".into()
        } else {
            pkt.board.trim().chars().take(40).collect()
        },
        ip,
        port: pkt.port,
        mac: pkt.mac.trim().to_ascii_uppercase(),
        rssi: pkt.rssi,
        temp_c: pkt.temp_c,
        has_camera: pkt.has_camera,
        last_seen_ts: now_secs(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{IpAddr, Ipv4Addr};

    #[test]
    fn parses_valid_esp32_beacon() {
        let raw = br#"{"proto":"bifrost-esp32-v1","name":"nano-esp32-lab","board":"arduino_nano_esp32","ip":"10.0.0.42","port":80,"mac":"aa:bb:cc:11:22:33","rssi":-52,"tempC":41.5,"hasCamera":false}"#;
        let src = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 42)), 14299);
        let dev = parse_beacon(raw, src).expect("valid beacon");
        assert_eq!(dev.name, "nano-esp32-lab");
        assert_eq!(dev.board, "arduino_nano_esp32");
        assert_eq!(dev.mac, "AA:BB:CC:11:22:33");
        assert_eq!(dev.temp_c, Some(41.5));
        assert!(!dev.has_camera);
    }

    #[test]
    fn rejects_wrong_proto() {
        let raw = br#"{"proto":"other","name":"foo"}"#;
        let src = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)), 14299);
        assert!(parse_beacon(raw, src).is_none());
    }
}
