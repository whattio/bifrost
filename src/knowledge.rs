//! Local Sovereign Bot Knowledge Vault (Offline RAG for BROKK, @S3-C, ANDVARI & BIFROST)
//!
//! Stores human-readable manuals, pinouts, schematics, and verified code examples in:
//!   `~/.config/bifrost/knowledge/{brokk,s3c,andvari,shared}/`
//!
//! Zero cloud dependencies, zero external vector DB required:
//! - Auto-seeds verified hardware & Ghost Case manuals on first run (non-destructive).
//! - Splits markdown/code documents by headings so code blocks stay intact.
//! - Fast local token + heading + code-symbol retrieval (<5 ms) injects exact grounded
//!   excerpts into the bot's prompt so small local NPU models (4B/8B) cite real specs
//!   and never hallucinate chipsets or pin numbers.

use serde::Serialize;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

const VALID_SCOPES: &[&str] = &["brokk", "s3c", "andvari", "shared"];
const ALLOWED_EXTS: &[&str] = &[
    "md", "txt", "ino", "c", "h", "cpp", "hpp", "rs", "py", "js", "ts", "json", "toml", "yaml",
    "yml", "sh", "cfg",
];

#[derive(Clone, Debug, Serialize)]
pub struct KnowledgeFileInfo {
    pub scope: String,
    pub name: String,
    pub rel_path: String,
    pub bytes: usize,
    pub chunks: usize,
    pub preview: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct KnowledgeCatalog {
    pub root_dir: String,
    pub total_files: usize,
    pub total_chunks: usize,
    pub files: Vec<KnowledgeFileInfo>,
}

#[derive(Clone, Debug)]
struct KnowledgeChunk {
    scope: String,
    rel_path: String,
    heading: String,
    body: String,
    tokens: HashSet<String>,
    heading_tokens: HashSet<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct RetrievedExcerpt {
    pub rel_path: String,
    pub heading: String,
    pub score: f32,
    pub body: String,
}

pub fn knowledge_root_dir() -> PathBuf {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home)
        .join(".config")
        .join("bifrost")
        .join("knowledge")
}

/// Ensures the `~/.config/bifrost/knowledge/{brokk,s3c,andvari,shared}` directories exist
/// and seeds verified starter manuals if not yet present (never overwrites user edits).
pub fn ensure_seeded() -> PathBuf {
    let root = knowledge_root_dir();
    ensure_seeded_in(&root);
    root
}

pub fn ensure_seeded_in(root: &Path) {
    for scope in VALID_SCOPES {
        let _ = fs::create_dir_all(root.join(scope));
    }
    for (scope, name, content) in starter_documents() {
        let path = root.join(scope).join(name);
        if !path.exists() {
            let _ = fs::write(&path, content);
        }
    }
}

fn sanitize_scope(scope: &str) -> Result<&'static str, String> {
    let s = scope.trim().to_ascii_lowercase();
    match s.as_str() {
        "brokk" => Ok("brokk"),
        "s3c" | "s3-c" | "@s3-c" => Ok("s3c"),
        "andvari" => Ok("andvari"),
        "shared" | "all" | "bifrost" => Ok("shared"),
        _ => Err(format!(
            "Invalid knowledge scope '{}'. Use brokk, s3c, andvari, or shared.",
            scope
        )),
    }
}

fn sanitize_filename(name: &str) -> Result<String, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("Filename cannot be empty.".to_string());
    }
    let clean: String = trimmed
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if clean.contains("..") || clean.starts_with('.') {
        return Err("Invalid filename.".to_string());
    }
    let final_name = if clean.contains('.') {
        clean
    } else {
        format!("{}.md", clean)
    };
    let ext = Path::new(&final_name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();
    if !ALLOWED_EXTS.contains(&ext.as_str()) {
        return Err(format!(
            "Unsupported extension '.{}'. Allowed: .md, .txt, .ino, .c, .h, .cpp, .rs, .py, .json, .toml, .yaml",
            ext
        ));
    }
    Ok(final_name)
}

pub fn save_entry(scope: &str, filename: &str, content: &str) -> Result<KnowledgeFileInfo, String> {
    let root = ensure_seeded();
    save_entry_in(&root, scope, filename, content)
}

pub fn save_entry_in(
    root: &Path,
    scope: &str,
    filename: &str,
    content: &str,
) -> Result<KnowledgeFileInfo, String> {
    let sc = sanitize_scope(scope)?;
    let fname = sanitize_filename(filename)?;
    if content.trim().is_empty() {
        return Err("Manual/code content cannot be empty.".to_string());
    }
    if content.len() > 2 * 1024 * 1024 {
        return Err("File exceeds 2 MB limit.".to_string());
    }
    let dir = root.join(sc);
    fs::create_dir_all(&dir).map_err(|e| format!("Could not create directory: {}", e))?;
    let path = dir.join(&fname);
    fs::write(&path, content).map_err(|e| format!("Could not write file: {}", e))?;
    let chunks = chunk_document(sc, &format!("{}/{}", sc, fname), content).len();
    Ok(KnowledgeFileInfo {
        scope: sc.to_string(),
        name: fname.clone(),
        rel_path: format!("{}/{}", sc, fname),
        bytes: content.len(),
        chunks,
        preview: make_preview(content),
    })
}

pub fn delete_entry(scope: &str, filename: &str) -> Result<(), String> {
    let root = ensure_seeded();
    let sc = sanitize_scope(scope)?;
    let fname = sanitize_filename(filename)?;
    let path = root.join(sc).join(&fname);
    if !path.exists() {
        return Err(format!("File {}/{} not found.", sc, fname));
    }
    fs::remove_file(&path).map_err(|e| format!("Could not delete file: {}", e))
}

pub fn list_catalog() -> KnowledgeCatalog {
    let root = ensure_seeded();
    list_catalog_in(&root)
}

pub fn list_catalog_in(root: &Path) -> KnowledgeCatalog {
    let mut files = Vec::new();
    let mut total_chunks = 0usize;
    for scope in VALID_SCOPES {
        let dir = root.join(scope);
        let mut collected = Vec::new();
        collect_files_recursive(&dir, &dir, scope, &mut collected);
        collected.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
        for info in collected {
            total_chunks += info.chunks;
            files.push(info);
        }
    }
    KnowledgeCatalog {
        root_dir: root.to_string_lossy().to_string(),
        total_files: files.len(),
        total_chunks,
        files,
    }
}

fn collect_files_recursive(base: &Path, cur: &Path, scope: &str, out: &mut Vec<KnowledgeFileInfo>) {
    let Ok(entries) = fs::read_dir(cur) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files_recursive(base, &path, scope, out);
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        if !ALLOWED_EXTS.contains(&ext.as_str()) {
            continue;
        }
        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };
        let sub = path
            .strip_prefix(base)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let rel_path = format!("{}/{}", scope, sub);
        let chunks = chunk_document(scope, &rel_path, &content).len();
        out.push(KnowledgeFileInfo {
            scope: scope.to_string(),
            name: sub,
            rel_path,
            bytes: content.len(),
            chunks,
            preview: make_preview(&content),
        });
    }
}

fn make_preview(content: &str) -> String {
    let first = content
        .lines()
        .map(|l| l.trim())
        .find(|l| !l.is_empty() && !l.starts_with("```"))
        .unwrap_or("")
        .trim_start_matches('#')
        .trim();
    if first.chars().count() > 110 {
        format!("{}…", first.chars().take(109).collect::<String>())
    } else {
        first.to_string()
    }
}

fn tokenize(text: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    let mut cur = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            cur.push(ch.to_ascii_lowercase());
        } else if !cur.is_empty() {
            push_token(&mut out, &cur);
            cur.clear();
        }
    }
    if !cur.is_empty() {
        push_token(&mut out, &cur);
    }
    out
}

fn push_token(out: &mut HashSet<String>, raw: &str) {
    let tok = raw.trim_matches(|c| c == '-' || c == '_');
    if tok.len() < 2 || is_stopword(tok) {
        return;
    }
    out.insert(tok.to_string());
    // Also index sub-parts split on '-' or '_' (e.g. "esp32-p4" -> "esp32", "p4")
    if tok.contains('-') || tok.contains('_') {
        for part in tok.split(|c| c == '-' || c == '_') {
            if part.len() >= 2 && !is_stopword(part) {
                out.insert(part.to_string());
            }
        }
    }
}

fn is_stopword(w: &str) -> bool {
    matches!(
        w,
        "the" | "and" | "for" | "with" | "from" | "that" | "this" | "have" | "what" | "how"
            | "can" | "you" | "your" | "are" | "was" | "were" | "will" | "would" | "could"
            | "should" | "into" | "about" | "just" | "more" | "some" | "give" | "make" | "does"
            | "there" | "their" | "they" | "them" | "then" | "than" | "also" | "only" | "very"
    )
}

fn chunk_document(scope: &str, rel_path: &str, content: &str) -> Vec<KnowledgeChunk> {
    let mut chunks = Vec::new();
    let mut cur_heading = rel_path.to_string();
    let mut cur_body = String::new();
    let mut in_fence = false;

    for line in content.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
        }
        let is_heading = !in_fence && (trimmed.starts_with("## ") || trimmed.starts_with("### "));
        if is_heading && !cur_body.trim().is_empty() {
            push_chunk(&mut chunks, scope, rel_path, &cur_heading, &cur_body);
            cur_body.clear();
            cur_heading = trimmed.trim_start_matches('#').trim().to_string();
        } else if is_heading {
            cur_heading = trimmed.trim_start_matches('#').trim().to_string();
        }
        cur_body.push_str(line);
        cur_body.push('\n');

        if !in_fence && cur_body.len() >= 1500 {
            push_chunk(&mut chunks, scope, rel_path, &cur_heading, &cur_body);
            cur_body.clear();
        }
    }
    if !cur_body.trim().is_empty() {
        push_chunk(&mut chunks, scope, rel_path, &cur_heading, &cur_body);
    }
    chunks
}

fn push_chunk(
    out: &mut Vec<KnowledgeChunk>,
    scope: &str,
    rel_path: &str,
    heading: &str,
    body: &str,
) {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return;
    }
    let heading_tokens = tokenize(&format!("{} {}", rel_path, heading));
    let mut tokens = tokenize(trimmed);
    tokens.extend(heading_tokens.iter().cloned());
    out.push(KnowledgeChunk {
        scope: scope.to_string(),
        rel_path: rel_path.to_string(),
        heading: heading.to_string(),
        body: trimmed.to_string(),
        tokens,
        heading_tokens,
    });
}

fn scopes_for_agent(agent: &str) -> Vec<&'static str> {
    match agent.to_ascii_lowercase().as_str() {
        "brokk" => vec!["brokk", "shared"],
        "s3c" | "s3-c" | "@s3-c" => vec!["s3c", "shared"],
        "andvari" => vec!["andvari", "shared"],
        _ => vec!["brokk", "s3c", "andvari", "shared"],
    }
}

pub fn retrieve_for_bot(agent: &str, query: &str, top_k: usize) -> Vec<RetrievedExcerpt> {
    let root = ensure_seeded();
    retrieve_for_bot_in(&root, agent, query, top_k)
}

pub fn retrieve_for_bot_in(
    root: &Path,
    agent: &str,
    query: &str,
    top_k: usize,
) -> Vec<RetrievedExcerpt> {
    let q_tokens = tokenize(query);
    if q_tokens.is_empty() || top_k == 0 {
        return Vec::new();
    }
    let allowed_scopes = scopes_for_agent(agent);
    let primary_scope = allowed_scopes.first().copied().unwrap_or("shared");

    let mut all_chunks = Vec::new();
    for scope in &allowed_scopes {
        let dir = root.join(scope);
        let mut files = Vec::new();
        collect_files_recursive(&dir, &dir, scope, &mut files);
        for f in files {
            let full = root.join(&f.rel_path);
            if let Ok(content) = fs::read_to_string(&full) {
                all_chunks.extend(chunk_document(scope, &f.rel_path, &content));
            }
        }
    }

    let mut scored: Vec<RetrievedExcerpt> = all_chunks
        .into_iter()
        .filter_map(|c| {
            let mut score = 0.0f32;
            let mut matched = 0usize;
            for qt in &q_tokens {
                if c.heading_tokens.contains(qt) {
                    score += 3.2;
                    matched += 1;
                } else if c.tokens.contains(qt) {
                    score += 1.25;
                    matched += 1;
                }
            }
            if matched == 0 {
                return None;
            }
            // Boost code-heavy chunks when the user asks for code/examples/sketches
            let asks_code = q_tokens.contains("code")
                || q_tokens.contains("example")
                || q_tokens.contains("examples")
                || q_tokens.contains("sketch")
                || q_tokens.contains("firmware")
                || q_tokens.contains("config");
            if asks_code && c.body.contains("```") {
                score += 1.8;
            }
            if c.scope == primary_scope && primary_scope != "shared" {
                score *= 1.25;
            }
            // Slight normalization for multi-token overlap
            score += (matched as f32 / q_tokens.len().max(1) as f32) * 2.0;
            Some(RetrievedExcerpt {
                rel_path: c.rel_path,
                heading: c.heading,
                score,
                body: c.body,
            })
        })
        .collect();

    scored.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    scored.truncate(top_k);
    scored
}

/// Formats top matching local manuals & code examples for direct injection into the LLM system prompt.
pub fn build_prompt_context(agent: &str, query: &str) -> Option<(Vec<String>, String)> {
    let hits = retrieve_for_bot(agent, query, 3);
    if hits.is_empty() {
        return None;
    }
    let mut sources = Vec::new();
    let mut out = String::from(
        "[VERIFIED LOCAL KNOWLEDGE VAULT — USE THESE EXACT MANUALS & CODE EXAMPLES. CITE `[Source: filename]` AND NEVER INVENT BOARD CHIPSETS OR PINOUTS.]\n",
    );
    let mut budget = 3800usize;
    for h in hits {
        if !sources.contains(&h.rel_path) {
            sources.push(h.rel_path.clone());
        }
        let header = format!("\n--- [Source: {} | Section: {}] ---\n", h.rel_path, h.heading);
        if budget <= header.len() + 80 {
            break;
        }
        out.push_str(&header);
        budget = budget.saturating_sub(header.len());
        let snippet: String = if h.body.len() > budget {
            format!("{}…", h.body.chars().take(budget.saturating_sub(1)).collect::<String>())
        } else {
            h.body.clone()
        };
        budget = budget.saturating_sub(snippet.len());
        out.push_str(&snippet);
        out.push('\n');
    }
    Some((sources, out))
}

fn starter_documents() -> Vec<(&'static str, &'static str, &'static str)> {
    vec![
        (
            "brokk",
            "ventuno_q_manual.md",
            r#"# Arduino Ventuno Q — Official Citadel & BIFROST Reference Manual

## Hardware Specifications (Verified — Never Guess Snapdragon 8cx)
- **Board:** Arduino Ventuno Q (Canonical primary Edge AI board for Citadel, BIFROST Ghost Cases, and Magic Mirror).
- **SoC / CPU:** Qualcomm Dragonwing IQ8-class 8-core ARM Cortex-A78C.
- **AI Accelerator:** 40 TOPS integrated Qualcomm NPU (runs quantized local LLMs like Qwen3-4B / Qwen2.5 / Gemma via QNN / Ollama with zero cloud calls).
- **Memory & Storage:** 16 GB LPDDR5 RAM + NVMe / UFS high-speed storage.
- **Real-Time MCU & I/O:** On-board STM32 real-time microcontroller + Linux GPIO, I2C, SPI, UART, Gigabit Ethernet (RJ45), Wi-Fi 6, Bluetooth, and USB-C / USB-A host ports.
- **OS:** Full hardened Ubuntu Linux (aarch64) — runs Node.js, Rust (`citadel-rns-rs`), local NPU LLM (`ventuno-npu-llm`), kiosks, cameras, NFC, and LoRa RNodes directly on one board.
- **Power Draw:** ~12–18W average (~25W peak under heavy NPU inference).
- **Legacy Warning:** Do NOT choose Arduino UNO Q (4 cores, ~1.7 GB RAM) for new Magic Mirror or heavy Citadel AI work; UNO Q swaps at load > 5. Always use **Arduino Ventuno Q**.

## Core Services & Systemd Commands on Ventuno Q
```bash
# Check local NPU AI engine and Reticulum Zero-IP relay status
sudo systemctl status ventuno-npu-llm citadel-rns-relay

# Enable both services on boot for unattended Off-Grid Ghost Case operation
sudo systemctl enable --now ventuno-npu-llm citadel-rns-relay

# Check live CPU/NPU temperature and memory pressure
vcgencmd measure_temp 2>/dev/null || cat /sys/class/thermal/thermal_zone*/temp
free -h && uptime
```

## Ventuno Q Suitcase Role (No Separate Router Needed)
- Plug one powered **USB-C PD Hub (65–100W)** directly into the Ventuno Q.
- Attach **Heltec V4 LoRa RNode** (`/dev/ttyUSB0`) and **Android 4G/5G Phone** (USB Tethering `usb0`) to the Ventuno Q hub.
- Connect the Ubuntu Ghost Laptop via a short **Ethernet cable** (wired air-gap) or the Ventuno Q's built-in **Wi-Fi 6 hotspot** (`CITADEL-ALPHA`).
- Assign a clean NATO callsign (`ALPHA`, `BRAVO`, `CHARLIE`, or `DELTA`) in BIFROST (`~/.config/bifrost/brains.json`).
"#,
        ),
        (
            "brokk",
            "heltec_v4_lora_rnode.md",
            r#"# Heltec WiFi LoRa 32 V4 — Off-Grid Reticulum RNode Manual

## Safety & Hardware Overview
- **CRITICAL RF SAFETY RULE:** Always screw on the Sub-GHz antenna (868 MHz or 915 MHz) **BEFORE** connecting USB-C power. Transmitting without an antenna can permanently damage the SX1262 power amplifier.
- **Radio Chipset:** Semtech SX1262 Sub-GHz LoRa transceiver + ESP32-S3 MCU + OLED display + USB-C.
- **Power Draw:** ~1–2W over USB-C from the Ventuno Q hub.
- **Regional Bands:** EU 868 MHz (ETSI 1% duty cycle, ~1.7 kbps @ SF9) | US/Americas 915 MHz | APAC 433 / 923 MHz.
- **Best Traffic Scope:** Emergency C2, coordinates, key rotation, IronPass offline DPP proofs, and **Ventuno Q AI-compressed 120-byte sensor briefs** (never stream raw video over LoRa).

## Flash Heltec V4 as a Reticulum RNode
```bash
# Install rnodeconf on Ubuntu / Ventuno Q
pip install rns

# Flash Heltec V4 over USB-C (connect antenna first!)
rnodeconf /dev/ttyUSB0 --autoinstall
```

## Reticulum `~/.reticulum/config` Snippet (EU 868 MHz)
```ini
[[LoRa Off-Grid Radio]]
  type = RNodeInterface
  enabled = yes
  port = /dev/ttyUSB0
  frequency = 867500000
  bandwidth = 125000
  txpower = 14
  spreadingfactor = 9
  codingrate = 5
```

## Dual-Heltec Suitcase Pattern
- **Heltec V4 #1:** Plugged via USB-C directly into the suitcase Arduino Ventuno Q as its primary off-grid `RNodeInterface`.
- **Heltec V4 #2:** Elevated window/rooftop repeater or pocket patrol node for extending range in urban canyons or steel factory buildings.
"#,
        ),
        (
            "brokk",
            "esp32_p4_s3_code_examples.md",
            r#"# ESP32-P4 & ESP32-S3 Verified Firmware Rules & Code Examples

## Mandatory ESP32-P4 Display & Framebuffer Cache Rules
Whenever writing firmware for any **ESP32-P4** board using a DPI / MIPI DSI display with a PSRAM-backed framebuffer:
1. **ALWAYS flush CPU cache to PSRAM** after any CPU draw/memset (`#include "esp_cache.h"`):
   `esp_cache_msync(fb, fb_size, ESP_CACHE_MSYNC_FLAG_DIR_C2M);`
   Without this call, DPI DMA reads stale PSRAM and rows render black.
2. **ALWAYS pre-fill the framebuffer BEFORE calling `esp_lcd_panel_reset()` / `esp_lcd_panel_init()`.**
3. **ESP-IDF v5.5.2+ is mandatory** for ESP32-P4 v1.3 silicon (v5.3.x hangs after `cpu_start: Multicore app`).
4. **Waveshare ESP32-P4 Backlight (GPIO26) is active-LOW:** `gpio_set_level(26, 0)` = ON, `gpio_set_level(26, 1)` = OFF.

```c
#include "esp_cache.h"
#include "driver/gpio.h"

// 1. Pre-fill PSRAM framebuffer BEFORE panel init
memset(fb, 0x00, fb_size);
esp_cache_msync(fb, fb_size, ESP_CACHE_MSYNC_FLAG_DIR_C2M);

// 2. Initialize panel, then turn ON active-LOW backlight (GPIO26)
ESP_ERROR_CHECK(esp_lcd_panel_reset(panel));
ESP_ERROR_CHECK(esp_lcd_panel_init(panel));
gpio_set_direction(GPIO_NUM_26, GPIO_MODE_OUTPUT);
gpio_set_level(GPIO_NUM_26, 0); // Active-LOW: 0 = Backlight ON
```

## Enclosed Factory ESP32-S3 Sensor → Ventuno Q Edge Compression Example
Inside a sealed factory, cheap ESP32-S3 Spark nodes send raw telemetry locally to the **Arduino Ventuno Q** over isolated LAN/MQTT. The Ventuno Q's 40 TOPS NPU runs anomaly checks locally and emits a tiny ~120-byte signed summary over LoRa or Reticulum.

```cpp
// Clean-Room PlatformIO ESP32-S3 Telemetry Publisher (Local Ventuno Q Enclave)
#include <Arduino.h>
#include <WiFi.h>
#include <PubSubClient.h>

const char* SSID = "CITADEL-FACTORY-LAN";
const char* VENTUNO_BROKER = "10.77.0.1"; // Local Ventuno Q enclave (0 WAN ports)

WiFiClient net;
PubSubClient mqtt(net);

void publishReading(float tempC, float vibRms) {
  char payload[128];
  snprintf(payload, sizeof(payload),
           "{\"node\":\"spark-s3-01\",\"temp_c\":%.2f,\"vib_rms\":%.3f}",
           tempC, vibRms);
  mqtt.publish("citadel/factory/sensors/spark-s3-01", payload, false);
}
```
"#,
        ),
        (
            "s3c",
            "ironpass_keys_and_security.md",
            r#"# IronPass Hardware Keys & Citadel Zero-IP Security Reference

## 3-Tier Physical Key Architecture
1. **Blue & Yellow IronPass USB Keys (`IPK1` / `IPF1`):**
   - Color-coded physical separation (Primary Field Operator Key vs. Root / Backup Recovery Key).
   - Auto-detected by BIFROST (`vault.ironpass`), unlocked strictly inside `Zeroizing` RAM to issue a short-lived `HumanSessionCert` and immediately drop the root Ed25519 seed from memory.
   - Stores AES-256-GCM encrypted `*.ipf1` files and doubles as an air-gapped courier for signed **BIFROST Seeds**.
2. **Nitrokey 3C NFC (Nitrokey GmbH, Germany — USB-C + NFC):**
   - Open-source hardware & firmware (FIDO2, OpenPGP Smart Card, non-extractable silicon — private key never leaves the chip).
   - Used for **LUKS2 full-disk boot unlock** on Ubuntu Ghost Laptops, NFC tap on mobile, and root-signing official **BIFROST Seeds** distributed across `ALPHA`, `BRAVO`, and `CHARLIE`.
3. **IronPass NFC Cards (`NXP NTAG 424 DNA`):**
   - Dynamic one-time AES-128 CMAC SUN tokens with monotonic anti-replay counters verified offline in `<5 ms`.

## Two-Lock Reticulum Security Model
- **Lock 1 (IFAC — Interface Access Code):** Dark-network packet masking; unauthorized relays cannot even distinguish traffic from random noise.
- **Lock 2 (Ed25519 Device ID Allowlist):** Even if someone knows a `bifrost://` destination hash, the 0-port Citadel server drops any peer whose 128-bit Ed25519 client identity is not explicitly paired via 1-QR Pair.
"#,
        ),
        (
            "shared",
            "offgrid_ghost_case_handbook.md",
            r#"# Off-Grid Ghost Case & Spatial Glasses Handbook

## Recommended Hardware Bill of Materials (~32W Continuous Draw)
1. **Ghost Laptop (~8–14W):** Refurbished Dell Latitude (~$250) or retired Intel MacBook running **Ubuntu Linux** with LUKS2 full-disk encryption, zero Big Tech telemetry, and native BIFROST `.deb`.
2. **Arduino Ventuno Q (~12–18W):** Suitcase "Home Brain" (8-core Cortex-A78C, 16 GB RAM, 40 TOPS NPU) running local LLMs, Reticulum relay, and Ghost Apps.
3. **Powered USB-C PD Hub (No Router Needed):** Plugged into the Ventuno Q to host Heltec V4 LoRa + USB-tethered Android phone. Laptop connects via short Ethernet cable or Ventuno Q local Wi-Fi 6 hotspot.
4. **2× Heltec V4 LoRa + Antennas (~1–2W):** Off-grid Sub-GHz radio + spare/repeater.
5. **Android 4G/5G Phone (~3–5W):** Optional broadband uplink (ready for future direct-to-cell Starlink phones) + Bluetooth companion bridge for smart glasses.
6. **LiFePO4 Portable Power Station (500–1000 Wh) + XT60 Port:** 14–32+ hours off-grid runtime.
7. **Blue & Yellow IronPass USB Keys (`IPK1`/`IPF1`) + Nitrokey 3C NFC (USB-C + NFC open-source hardware key).**

## Multi-Brain NATO Fleet & Signed BIFROST Seeds
- Every suitcase or site gets a NATO callsign (`ALPHA`, `BRAVO`, `CHARLIE`, `DELTA`) in `~/.config/bifrost/brains.json`.
- Works 100% standalone in **Air-Gap Offline Mode**; when kits reconnect over LoRa, 5G, Starlink, or Port-443 Travel Bridge, signed **BIFROST Seeds** sync bot knowledge, manuals, and skills peer-to-peer.

## Spatial HUD & Smart Glasses Integration (Offline & Online)
- **Apple Vision Pro (Today):** Connects directly to the Ventuno Q Wi-Fi 6 hotspot for offline Spaces Gladsheim 3D & BIFROST (`<5 ms` latency, 0 internet).
- **Google Android XR & Meta Display Glasses:** Pair via Bluetooth to the suitcase/pocket Android phone, routing voice, POV camera snaps, and HUD overlays over local Reticulum (`bifrost://`) straight to the Ventuno Q 40 TOPS NPU instead of cloud servers.
"#,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_and_retrieves_ventuno_q_manual_for_brokk() {
        let tmp = std::env::temp_dir().join(format!(
            "bifrost_knowledge_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        ensure_seeded_in(&tmp);
        let cat = list_catalog_in(&tmp);
        assert!(cat.total_files >= 5, "should seed 5 starter manuals");

        let hits = retrieve_for_bot_in(
            &tmp,
            "brokk",
            "Give me Ventuno Q specs and systemd commands",
            3,
        );
        assert!(!hits.is_empty());
        assert_eq!(hits[0].rel_path, "brokk/ventuno_q_manual.md");
        assert!(hits[0].body.contains("40 TOPS") || hits[0].body.contains("ventuno-npu-llm"));

        let esp_hits = retrieve_for_bot_in(
            &tmp,
            "brokk",
            "ESP32-P4 framebuffer cache code example",
            2,
        );
        assert!(!esp_hits.is_empty());
        assert_eq!(esp_hits[0].rel_path, "brokk/esp32_p4_s3_code_examples.md");
        assert!(esp_hits[0].body.contains("esp_cache_msync"));

        // Save custom manual and confirm retrieval
        let saved = save_entry_in(
            &tmp,
            "brokk",
            "custom_sensor_pinout.md",
            "## BME688 Wiring\nConnect SDA to GPIO8 and SCL to GPIO9 on Ventuno Q.",
        )
        .expect("save should succeed");
        assert_eq!(saved.rel_path, "brokk/custom_sensor_pinout.md");
        let custom_hits = retrieve_for_bot_in(&tmp, "brokk", "BME688 SDA GPIO8 wiring", 2);
        assert_eq!(custom_hits[0].rel_path, "brokk/custom_sensor_pinout.md");

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn rejects_path_traversal_and_bad_extensions() {
        let tmp = std::env::temp_dir().join("bifrost_knowledge_sec_test");
        assert!(save_entry_in(&tmp, "brokk", "../evil.md", "bad").is_err());
        assert!(save_entry_in(&tmp, "brokk", "script.exe", "bad").is_err());
        assert!(save_entry_in(&tmp, "../etc", "note.md", "bad").is_err());
    }
}
