# BIFROST Field Kit & Enclosed Factory Architecture

> **Core Doctrine:** Every site or suitcase is a **100% self-contained Sovereign Cell** built around an **Arduino Ventuno Q (40 TOPS NPU, 16 GB RAM)**, zero open ports, and transport-agnostic encrypted Reticulum links (**Wi-Fi · 4G/5G · Starlink · Port-443 Travel Bridge · Sub-GHz LoRa**).

---

## 1. The 3-Suitcase "Field Kit" Topology (`ALPHA` · `BRAVO` · `CHARLIE`)

Each suitcase is an identical, autonomous Zero-IP enclave that works completely off-grid the second power is switched on:

```mermaid
flowchart TB
    subgraph KIT["Inside Each BIFROST Field Suitcase (100% Autonomous Cell)"]
        LAP["Ghost Laptop (macOS / Linux / iOS)\nRuns BIFROST Browser · 0 HTTP Ports"]
        VQ["Arduino Ventuno Q (Home Brain)\n40 TOPS NPU · 16 GB RAM\ncitadel-rns-relay + Local LLM + Ghost Apps"]
        LORA["Heltec V4 ESP32 (LoRa RNode)\nSub-GHz 868/915 MHz · Off-Grid Radio"]
        WAN["Android 4G/5G Phone or Starlink\nOptional Broadband · Port-443 Travel Bridge"]
        USB["IPK1 Encrypted USB Vault\nAES-256-GCM + Argon2id · Sneakernet Sync"]

        LAP <-->|"Private Suitcase Wi-Fi / USB-C (<1 ms)\nHome Brain Priority"| VQ
        VQ <-->|"USB Serial"| LORA
        VQ -. "Optional Uplink" .-> WAN
        LAP -. "Offline Air-Gap Sync" .-> USB
    end

    LORA <==>|"LoRa Only (1-5 kbps)\nHuginn Texts · GPS · DPP Receipts · AI Briefs"| BRAVO["Suitcase BRAVO / CHARLIE"]
    WAN <==>|"Broadband (Mbps · Port 443)\nFull Apps · Files · Sync · Failover Brains"| BRAVO
```

### Key Operating Rules
1. **Home Brain Priority:** Each Ghost Laptop ALWAYS defaults to **its own suitcase's Ventuno Q NPU** (`<1 ms` local link). Heavy LLM prompts and web bundles never cross slow LoRa links.
2. **AI-Powered Edge Compression Over LoRa:** You cannot push a 4 MB camera photo or 500 KB of logs over a 1 kbps Heltec V4 LoRa link. Because **every suitcase carries its own Ventuno Q**, `ALPHA` sends a 120-byte encrypted query over LoRa → `BRAVO`'s Ventuno Q analyzes local sensors/cameras/logs locally → and returns a **200-byte encrypted intelligence brief**.
3. **Automatic Transport Failover (Zero Config):** Unplug the 4G/5G phone or lose Starlink → Reticulum keeps the exact same 128-bit cryptographic destination hashes alive over Heltec V4 LoRa with zero URI or key changes.

---

## 2. Keeping Suitcases in Sync: Signed P2P "BIFROST Seeds"

To prevent `Suitcase BRAVO` from falling behind on bot skills, EU ESPR rules, learnings, or IronPass ledgers when operating intermittently offline, suitcases sync using **Ed25519-signed State Digests ("BIFROST Seeds")**:

| Sync Layer | Payload Size | Works Over LoRa? | Works Over 5G / Starlink / Wi-Fi? | Works via IPK1 USB Stick? |
| :--- | :--- | :---: | :---: | :---: |
| **State Digest** *(Merkle root of skills, learnings, ledger tip, contacts)* | ~180 B | ✅ Yes | ✅ Yes | ✅ Yes |
| **Critical Deltas** *(IronPass EPCIS hashes, compact `.md` bot learnings, contacts)* | 0.5–4 KB | ✅ Yes | ✅ Yes | ✅ Yes |
| **Full Ghost-MCP Skill Packs & App Bundles** | 100 KB–20 MB | ⏸ Queued | ✅ Auto-sync | ✅ Sneakernet |
| **ESP32-S3 / Heltec OTA Firmware & Vault Assets** | 1–50 MB | ⏸ Queued | ✅ Auto-sync | ✅ Sneakernet |

### Trust & Anti-Poisoning Rule
- Every **BIFROST Seed** (skill pack, bot learning update, firmware image, or contact bundle) is **signed by your master Ed25519 Fleet Authority Key**.
- Suitcases verify the signature locally before applying any delta — so even in a hostile field environment, a stolen or tampered node can **never** poison the knowledge or skills of the remaining fleet.
- **Result:** Update *one* suitcase (or HQ Asgaard), and the entire fleet converges automatically the next time any two kits connect over Wi-Fi, 5G, Starlink, LoRa, or USB sneakernet.

---

## 3. Enclosed Factory Deployment ("BIFROST Industrial Enclave")

The exact same hardware stack solves a massive industrial pain point for **enclosed factories** (manufacturing, textiles, batteries, defense, pharma, high-security R&D):

```mermaid
flowchart LR
    subgraph FLOOR["Enclosed Factory Floor (0 Open Ports · 0 Cloud Egress)"]
        S1["ESP32-S3 Sparks\nNFC/QR DPP Stations · Temp · Power · Vibration"]
        S2["0-Port Inspection Cameras\nQuality & Traceability"]
        FVQ["Factory Arduino Ventuno Q\n40 TOPS NPU · Local AI Edge Aggregator\n@S3-C · ANDVARI · BROKK"]
        S1 -->|"Local LAN / UDP / MQTT"| FVQ
        S2 -->|"Local Bus"| FVQ
    end

    FVQ -->|"Tiny Signed Reticulum Packets Only\n(LoRa · Fiber · 5G · Port-443 Bridge)"| HQ["Operator BIFROST / HQ Asgaard\nSigned EU ESPR DPPs + 200 B Anomaly Briefs"]
```

### Why Factories Buy This Turnkey Hardware + Software Bundle
1. **Proprietary Data Never Leaves the Building:** Raw camera streams, machine telemetry, and secret BOM/recipe formulations are digested **100% locally** by the factory's Ventuno Q NPU.
2. **Tiny Signed Outputs Only:** Only minimal, Ed25519-signed packets leave the enclave — EU ESPR / GS1 EPCIS 2.0 Digital Product Passport proofs and 200-byte AI health/anomaly summaries — working over existing fiber, 5G, or even independent Sub-GHz LoRa when plant IT locks down the LAN.
3. **Zero Firewall Changes, Zero Cloud Lock-In:** 0 open inbound ports, Lock 1 (`IFAC`) + Lock 2 (`Ed25519`) mutual hardware auth, and 1-QR device pairing.
4. **Commercial Packaging:** Turnkey **Ventuno Q Enclave / Field Suitcase + ESP32 Spark Kits** paired with recurring **whatt.io Team / Fleet licensing** for signed DPP issuance, Ghost-MCP skill updates, and optional **Asgaard Airlock** enterprise integration.

---

## 4. Multi-Brain Routing Roadmap in BIFROST

1. **Home Brain Detection:** Prefer the lowest-latency local Ventuno Q (`<10 ms`) automatically; fall back seamlessly to peer Ventuno Qs or HQ MIMIR GPUs if the home brain is busy or offline.
2. **Link-Speed Awareness:** Badge remote kits on the Right Rail as `🛰️ Broadband` vs `📡 LoRa Only`, automatically enabling LoRa-safe compact actions (Huginn short messages, GPS, AI-compressed Ghost-MCP briefs) on low-bandwidth links.
3. **Signed Seed Sync (`bifrost-seed`):** Implement Ed25519-signed manifest exchange so skills, bot learnings, and IronPass ledger tips automatically stay identical across `ALPHA`, `BRAVO`, `CHARLIE`, and factory enclaves.
