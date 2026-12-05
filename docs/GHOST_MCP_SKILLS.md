# Ghost-MCP: Plug-in App Skills Over Encrypted Reticulum

BIFROST separates **Permanent Domain Bots** (the 4 specialists on the right rail) from **App-Owned Skills** so any new custom BIFROST App automatically plugs its tools into the right specialist without modifying the browser.

## The 2-Layer Model

1. **Permanent Domain Bots (Always 4 — Zero Clutter):**
   - `bifrost` — Coordinator & Cross-Realm Bridge
   - `s3c` (`@S3-C`) — Citadel Security, Firewalls, Lock 1 IFAC & Lock 2 Ed25519
   - `andvari` (`ANDVARI`) — IronPass EU ESPR DPPs, EPCIS Ledgers & Encrypted Vaults
   - `brokk` (`BROKK`) — Ventuno Q / MIMIR Silicon, ESP32/LoRa Sparks & RF Mesh

2. **App-Owned Skills (`POST /api/mcp` over Reticulum):**
   Any BIFROST Ghost App served through `citadel-vault-daemon` can expose a standard JSON-RPC 2.0 MCP endpoint at `/api/mcp`:
   - `method: "tools/list"` returns the app's executable tools and JSON schemas.
   - `method: "initialize"` optionally declares which specialist owns the app:

```json
{
  "jsonrpc": "2.0",
  "id": 2,
  "result": {
    "protocolVersion": "2025-11-05",
    "serverInfo": {
      "name": "bifrost-mesh-map",
      "version": "1.2.3",
      "preferred_bot": "brokk",
      "skill_summary": "Live Reticulum, MeshCore & Meshtastic RF map and LoRa link-budget tools."
    }
  }
}
```

## Automatic Discovery & Lifecycle

- Every 30 seconds (and via `GET bifrost://home/api/mcp/discover`), BIFROST probes active non-LLM Reticulum peers at `/api/mcp` strictly over encrypted `512-bit Curve25519` links (0 open ports, 0 DNS, 0 Web2).
- Discovered tools automatically appear on:
  - **The assigned Bot's right-rail flip-out card** (with 1-click run buttons for zero-arg tools),
  - **The Node's right-rail Info & Settings card** (`🔌 Ghost-MCP · N live tools → Attached to @BOT`), and
  - **The Bot's live system prompt** (and disappear automatically when the app goes offline so local models never hallucinate dead tools).
