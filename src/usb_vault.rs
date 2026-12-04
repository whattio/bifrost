//! BIFROST RAM-Only USB Vault (`IPK1`) & Encrypted Drive (`IPF1`) Manager
//!
//! - Auto-detects mounted USB drives containing `vault.ironpass` (`/media/<user>/*`,
//!   `/run/media/<user>/*`, `/Volumes/*`).
//! - Decrypts `vault.ironpass` strictly in `Zeroizing` RAM, signs a short-lived
//!   `HumanSessionCert`, extracts only the `drive_key` (`Zeroizing<[u8; 32]>`),
//!   and immediately drops the root Ed25519 signing seed from memory.
//! - Encrypts/decrypts files in `<usb>/ironpass-drive/*.ipf1` on the fly in RAM.

use anyhow::{anyhow, bail, Result};
use citadel_rns_rs::auth_v2::{
    open_drive_file, seal_drive_file_in_folder, EncryptedUsbSigner, HumanSessionCert, HumanSigner,
};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

#[derive(Clone, Serialize)]
pub struct DetectedUsbDrive {
    pub mount_name: String,
    pub vault_path: String,
}

#[derive(Clone, Serialize)]
pub struct EncryptedDriveFileInfo {
    pub ipf1_name: String,
    pub filename: String,
    pub folder: String,
    pub size_bytes: usize,
    pub sha256_short: String,
    pub created_at: u64,
}

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct UnlockedUsbSession {
    pub label: String,
    pub site: String,
    pub is_root: bool,
    pub vault_path: String,
    pub drive_dir: String,
    #[zeroize(skip)]
    pub cert: HumanSessionCert,
    pub drive_key: Zeroizing<[u8; 32]>,
}

#[derive(Clone, Default)]
pub struct UsbVaultState {
    inner: Arc<RwLock<Option<UnlockedUsbSession>>>,
}

#[derive(Serialize)]
pub struct UsbStatusResponse {
    pub ok: bool,
    pub detected: Vec<DetectedUsbDrive>,
    pub unlocked: bool,
    pub label: Option<String>,
    pub site: Option<String>,
    pub is_root: bool,
    pub vault_path: Option<String>,
    pub human_pub: Option<String>,
    pub role_id: Option<String>,
    pub espr_tier: Option<String>,
    pub tier2_physics: bool,
    pub files: Vec<EncryptedDriveFileInfo>,
}

pub fn scan_usb_vaults() -> Vec<DetectedUsbDrive> {
    let mut found = Vec::new();
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(user) = std::env::var("USER") {
        roots.push(PathBuf::from(format!("/media/{user}")));
        roots.push(PathBuf::from(format!("/run/media/{user}")));
    }
    roots.push(PathBuf::from("/Volumes"));

    for root in roots {
        let Ok(entries) = fs::read_dir(&root) else { continue };
        for entry in entries.flatten() {
            let p = entry.path();
            let v = p.join("vault.ironpass");
            if v.is_file() {
                let mount_name = p
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("USB")
                    .to_string();
                found.push(DetectedUsbDrive {
                    mount_name,
                    vault_path: v.to_string_lossy().to_string(),
                });
            }
        }
    }
    found
}

fn decode_base64_simple(input: &str) -> Result<Vec<u8>> {
    let clean: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if clean.len() % 4 != 0 {
        bail!("Invalid base64 length");
    }
    fn val(c: u8) -> Result<u8> {
        match c {
            b'A'..=b'Z' => Ok(c - b'A'),
            b'a'..=b'z' => Ok(c - b'a' + 26),
            b'0'..=b'9' => Ok(c - b'0' + 52),
            b'+' => Ok(62),
            b'/' => Ok(63),
            _ => bail!("Invalid base64 char"),
        }
    }
    let mut out = Vec::with_capacity((clean.len() / 4) * 3);
    for chunk in clean.chunks_exact(4) {
        let a = val(chunk[0])?;
        let b = val(chunk[1])?;
        out.push((a << 2) | (b >> 4));
        if chunk[2] != b'=' {
            let c = val(chunk[2])?;
            out.push((b << 4) | (c >> 2));
            if chunk[3] != b'=' {
                let d = val(chunk[3])?;
                out.push((c << 6) | d);
            }
        }
    }
    Ok(out)
}

impl UsbVaultState {
    pub fn unlock(&self, vault_path: &str, passphrase: &str, device_pub: &str) -> Result<()> {
        let vp = PathBuf::from(vault_path);
        let signer = EncryptedUsbSigner { vault_path: vp.clone() };
        let mut payload = signer.read_vault(passphrase)?;
        if payload.ensure_drive_key() {
            signer.write_vault(&payload, passphrase)?;
        }
        let drive_key = payload.drive_key_bytes()?;
        let label = payload.label.clone();
        let site = payload.site.clone();
        let is_root = payload.is_root_issuer;
        // Root signing seed is dropped & zeroized immediately after signing the session cert.
        drop(payload);

        let (cert, _) = signer.sign_session_cert(passphrase, device_pub, 8 * 3600)?;
        let drive_dir = vp
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("ironpass-drive");

        let session = UnlockedUsbSession {
            label,
            site,
            is_root,
            vault_path: vault_path.to_string(),
            drive_dir: drive_dir.to_string_lossy().to_string(),
            cert,
            drive_key,
        };
        if let Ok(mut guard) = self.inner.write() {
            *guard = Some(session);
        }
        Ok(())
    }

    pub fn lock(&self) {
        if let Ok(mut guard) = self.inner.write() {
            *guard = None; // ZeroizeOnDrop wipes drive_key in RAM
        }
    }

    pub fn status(&self) -> UsbStatusResponse {
        let detected = scan_usb_vaults();
        if let Ok(guard) = self.inner.read() {
            if let Some(s) = guard.as_ref() {
                let files = self.list_files_locked(s);
                return UsbStatusResponse {
                    ok: true,
                    detected,
                    unlocked: true,
                    label: Some(s.label.clone()),
                    site: Some(s.site.clone()),
                    is_root: s.is_root,
                    vault_path: Some(s.vault_path.clone()),
                    human_pub: Some(s.cert.human_pub.clone()),
                    role_id: Some(s.cert.role_id.clone()),
                    espr_tier: Some(s.cert.espr_tier.clone()),
                    tier2_physics: s.cert.tier2_physics,
                    files,
                };
            }
        }
        UsbStatusResponse {
            ok: true,
            detected,
            unlocked: false,
            label: None,
            site: None,
            is_root: false,
            vault_path: None,
            human_pub: None,
            role_id: None,
            espr_tier: None,
            tier2_physics: false,
            files: Vec::new(),
        }
    }

    fn list_files_locked(&self, s: &UnlockedUsbSession) -> Vec<EncryptedDriveFileInfo> {
        let mut out = Vec::new();
        let dir = Path::new(&s.drive_dir);
        let Ok(entries) = fs::read_dir(dir) else { return out };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("ipf1") {
                if let Ok(blob) = fs::read(&path) {
                    if let Ok(env) = open_drive_file(&s.drive_key, &blob) {
                        out.push(EncryptedDriveFileInfo {
                            ipf1_name: path
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("")
                                .to_string(),
                            filename: env.filename.clone(),
                            folder: env.folder.clone(),
                            size_bytes: env.size_bytes,
                            sha256_short: env.sha256_hex.chars().take(16).collect(),
                            created_at: env.created_at,
                        });
                    }
                }
            }
        }
        out.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        out
    }

    pub fn put_file_b64(
        &self,
        folder: &str,
        filename: &str,
        data_b64: &str,
    ) -> Result<EncryptedDriveFileInfo> {
        let raw = Zeroizing::new(decode_base64_simple(data_b64)?);
        self.put_file_bytes(folder, filename, &raw)
    }

    pub fn put_file_bytes(
        &self,
        folder: &str,
        filename: &str,
        raw: &[u8],
    ) -> Result<EncryptedDriveFileInfo> {
        let guard = self
            .inner
            .read()
            .map_err(|_| anyhow!("USB vault lock poisoned"))?;
        let s = guard
            .as_ref()
            .ok_or_else(|| anyhow!("USB Key is locked. Unlock it first."))?;
        let clean_name = Path::new(filename)
            .file_name()
            .and_then(|n| n.to_str())
            .filter(|n| !n.is_empty())
            .ok_or_else(|| anyhow!("Invalid filename"))?;
        let sealed = seal_drive_file_in_folder(&s.drive_key, folder, clean_name, raw)?;
        fs::create_dir_all(&s.drive_dir)?;
        let ipf1_name = format!("{clean_name}.ipf1");
        let out_path = Path::new(&s.drive_dir).join(&ipf1_name);
        fs::write(&out_path, sealed)?;
        let env = open_drive_file(&s.drive_key, &fs::read(&out_path)?)?;
        Ok(EncryptedDriveFileInfo {
            ipf1_name,
            filename: env.filename.clone(),
            folder: env.folder.clone(),
            size_bytes: env.size_bytes,
            sha256_short: env.sha256_hex.chars().take(16).collect(),
            created_at: env.created_at,
        })
    }

    pub fn human_headers(&self) -> Vec<(String, String)> {
        let Ok(guard) = self.inner.read() else { return Vec::new() };
        let Some(s) = guard.as_ref() else { return Vec::new() };
        vec![
            ("x-citadel-human-pub".to_string(), s.cert.human_pub.clone()),
            ("x-citadel-human-role".to_string(), s.cert.role_id.clone()),
            ("x-citadel-human-tier".to_string(), s.cert.espr_tier.clone()),
            ("x-citadel-human-physics".to_string(), s.cert.tier2_physics.to_string()),
            ("x-citadel-human-label".to_string(), s.label.clone()),
        ]
    }

    pub fn get_file_bytes(&self, ipf1_name: &str) -> Result<(String, Vec<u8>)> {
        let guard = self
            .inner
            .read()
            .map_err(|_| anyhow!("USB vault lock poisoned"))?;
        let s = guard
            .as_ref()
            .ok_or_else(|| anyhow!("USB Key is locked. Unlock it first."))?;
        let safe_name = Path::new(ipf1_name)
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| anyhow!("Invalid file name"))?;
        let path = Path::new(&s.drive_dir).join(safe_name);
        let blob = fs::read(&path)?;
        let env = open_drive_file(&s.drive_key, &blob)?;
        Ok((env.filename.clone(), env.data.clone()))
    }

    pub fn delete_file(&self, ipf1_name: &str) -> Result<()> {
        let guard = self
            .inner
            .read()
            .map_err(|_| anyhow!("USB vault lock poisoned"))?;
        let s = guard
            .as_ref()
            .ok_or_else(|| anyhow!("USB Key is locked. Unlock it first."))?;
        let safe_name = Path::new(ipf1_name)
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| anyhow!("Invalid file name"))?;
        let path = Path::new(&s.drive_dir).join(safe_name);
        if path.exists() {
            fs::remove_file(path)?;
        }
        Ok(())
    }
}
