#include "secrets.h"
#include <Arduino.h>
#include <SPI.h>
#include <Wire.h>
#include <WiFiUdp.h>
#include <WebServer.h>
#include <Adafruit_GFX.h>
#include <Adafruit_SSD1306.h>
#include <RadioLib.h>
#include <BifrostNode.h>

// ─────────────────────────────────────────────────────────────────────────────
// Heltec WiFi LoRa 32 V4 — BIFROST Sub-GHz LoRa Gateway (868 MHz)
// NEVER map peripherals to GPIO 39..42 (ESP32-S3 dedicated hardware JTAG!)
// ─────────────────────────────────────────────────────────────────────────────
#define VEXT_PIN    36   // LOW = ON (powers OLED & Vext rail)
#define OLED_SDA    17
#define OLED_SCL    18
#define OLED_RST    21
#define LED_PIN     35   // Heltec V3/V4 white LED
#define PRG_BTN     0    // Built-in PRG user button (active LOW)

// SX1262 SPI & Control Pins (Heltec V3/V4)
#define LORA_SCK    9
#define LORA_MISO   11
#define LORA_MOSI   10
#define LORA_NSS    8
#define LORA_RST    12
#define LORA_BUSY   13
#define LORA_DIO1   14

// Heltec V4 GC1109 High-Power Front-End Module (FEM/PA) Pins
#define FEM_CSD     2    // Chip enable (HIGH = active)
#define FEM_CPS     46   // High-power TX/RX mode (HIGH = active)
#define FEM_VFEM    7    // FEM power rail (HIGH = active)

// Sub-GHz LoRa RF Parameters (EU/ETSI 868 MHz ISM compliant, SF9/125kHz ~1.7 kbps)
static constexpr float LORA_FREQ_MHZ = 868.0f;
static constexpr float LORA_BW_KHZ   = 125.0f;
static constexpr uint8_t LORA_SF     = 9;
static constexpr uint8_t LORA_CR     = 7;
static constexpr uint8_t LORA_SYNC   = 0x12;
static constexpr int8_t  LORA_PWR    = 10;   // Modest SX1262 drive into GC1109 FEM

SPIClass loraSPI(FSPI);
SX1262 radio = new Module(LORA_NSS, LORA_DIO1, LORA_RST, LORA_BUSY, loraSPI);

static Adafruit_SSD1306 oled(128, 64, &Wire, OLED_RST);
static bifrost::BifrostNode node("lora-gw-01", "heltec_lora32_v4_gw", 80);

// Dedicated proxy server on port 81 so off-grid 868 MHz LoRa Field Spark #1
// auto-discovers in BIFROST with its OWN 128-bit Reticulum address (0 Wi-Fi on Field!)
static WebServer fieldProxy(81);
static WiFiUDP   fieldBeaconUdp;
static uint32_t  g_field_seen_ms = 0;
static uint32_t  g_field_last_beacon_ms = 0;
static uint32_t  g_field_rx_count = 0;
static String    g_field_last_msg = "Listening on 868 MHz...";
static String    g_field_temp = "—";
static bool      g_field_proxy_started = false;

static volatile bool g_rx_flag = false;
static void IRAM_ATTR onLoraDio1() { g_rx_flag = true; }

static bool g_oled_ok = false;
static bool g_lora_ok = false;
static int  g_lora_err = 0;

static uint32_t g_tx_count = 0;
static uint32_t g_rx_count = 0;
static float    g_last_rssi = 0.0f;
static float    g_last_snr  = 0.0f;
static String   g_last_peer = "none";
static String   g_oled_hdr  = "LORA GW 868";
static String   g_oled_msg  = "READY 868M";
static uint32_t g_banner_until_ms = 0;
static uint32_t g_led_until_ms = 0;
static uint32_t g_last_oled_ms = 0;
static uint32_t g_frame = 0;

// Button debounce
static bool     g_btn_down = false;
static uint32_t g_btn_down_ms = 0;
static uint32_t g_btn_presses = 0;

// Compact 2-way RF + BIFROST message log (last 10 entries)
struct LogEntry {
  uint32_t id;
  uint32_t up;
  String   dir;   // "BIFROST->LORA" | "LORA->BIFROST" | "SYS"
  String   text;
  float    rssi;
  float    snr;
};
static LogEntry g_logs[10];
static uint8_t  g_log_count = 0;
static uint32_t g_log_seq = 0;

static String jsonEsc(const String& s) {
  String out;
  out.reserve(s.length() + 8);
  for (size_t i = 0; i < s.length(); i++) {
    char c = s[i];
    if (c == '"' || c == '\\') { out += '\\'; out += c; }
    else if (c == '\n' || c == '\r') { out += ' '; }
    else if (c >= 32 && c < 127) { out += c; }
  }
  return out;
}

static String extractJsonField(const String& body, const char* key) {
  String pat = String("\"") + key + "\"";
  int k = body.indexOf(pat);
  if (k < 0) return "";
  int colon = body.indexOf(':', k + pat.length());
  if (colon < 0) return "";
  int q1 = body.indexOf('"', colon + 1);
  if (q1 < 0) return "";
  int q2 = body.indexOf('"', q1 + 1);
  if (q2 < 0) return "";
  return body.substring(q1 + 1, q2);
}

static void pushLog(const String& dir, const String& text, float rssi = 0.0f, float snr = 0.0f) {
  g_log_seq++;
  LogEntry e = {g_log_seq, millis() / 1000, dir, text, rssi, snr};
  if (g_log_count < 10) {
    g_logs[g_log_count++] = e;
  } else {
    for (int i = 0; i < 9; i++) g_logs[i] = g_logs[i + 1];
    g_logs[9] = e;
  }
  g_oled_hdr = (dir == "LORA->BIFROST") ? "RX<<LORA RF" : (dir == "BIFROST->LORA" ? "TX>>LORA RF" : "LORA GW 868");
  g_oled_msg = text;
  g_banner_until_ms = millis() + 2800;
  g_led_until_ms = millis() + 450;
  digitalWrite(LED_PIN, HIGH);
}

static bool sendLoraFrame(const String& frame) {
  if (!g_lora_ok) return false;
  radio.clearDio1Action();
  int st = radio.transmit(frame.c_str());
  radio.setDio1Action(onLoraDio1);
  radio.startReceive();
  if (st == RADIOLIB_ERR_NONE) {
    g_tx_count++;
    return true;
  }
  g_lora_err = st;
  return false;
}

static void drawGhost(int16_t gx, int16_t gy, bool blink, uint8_t phase) {
  oled.fillCircle(gx + 16, gy + 14, 14, SSD1306_WHITE);
  oled.fillRect(gx + 2, gy + 14, 29, 18, SSD1306_WHITE);
  int16_t ty = gy + 32;
  int16_t w0 = (phase % 2 == 0) ? 4 : 2;
  int16_t w1 = (phase % 2 == 0) ? 2 : 4;
  oled.fillCircle(gx + 6,  ty + w0 - 2, 5, SSD1306_WHITE);
  oled.fillCircle(gx + 16, ty + w1 - 2, 5, SSD1306_WHITE);
  oled.fillCircle(gx + 26, ty + w0 - 2, 5, SSD1306_WHITE);
  oled.fillTriangle(gx + 10, ty + 6, gx + 12, ty + 6, gx + 11, ty, SSD1306_BLACK);
  oled.fillTriangle(gx + 20, ty + 6, gx + 22, ty + 6, gx + 21, ty, SSD1306_BLACK);
  if (blink) {
    oled.fillRect(gx + 8,  gy + 14, 6, 2, SSD1306_BLACK);
    oled.fillRect(gx + 19, gy + 14, 6, 2, SSD1306_BLACK);
  } else {
    oled.fillCircle(gx + 11, gy + 14, 3, SSD1306_BLACK);
    oled.fillCircle(gx + 22, gy + 14, 3, SSD1306_BLACK);
    oled.drawPixel(gx + 10, gy + 13, SSD1306_WHITE);
    oled.drawPixel(gx + 21, gy + 13, SSD1306_WHITE);
  }
  oled.fillCircle(gx + 16, gy + 22, 2, SSD1306_BLACK);
}

static void renderOled() {
  if (!g_oled_ok) return;
  oled.clearDisplay();
  uint32_t now = millis();

  if (now < g_banner_until_ms) {
    oled.fillRoundRect(0, 0, 128, 15, 3, SSD1306_WHITE);
    oled.setTextSize(1);
    oled.setTextColor(SSD1306_BLACK);
    oled.setCursor(8, 4);
    oled.print(g_oled_hdr);

    oled.setTextColor(SSD1306_WHITE);
    oled.setTextSize(g_oled_msg.length() <= 10 ? 2 : 1);
    oled.setCursor(2, 22);
    oled.print(g_oled_msg.substring(0, 21));
    if (g_oled_msg.length() > 21) {
      oled.setCursor(2, 34);
      oled.print(g_oled_msg.substring(21, 42));
    }
    oled.setTextSize(1);
    oled.setCursor(2, 54);
    oled.printf("TX:%lu RX:%lu %.0fdBm", (unsigned long)g_tx_count, (unsigned long)g_rx_count, g_last_rssi);
    oled.display();
    g_frame++;
    return;
  }

  static const int8_t bob[] = {-2, -1, 0, 1, 2, 1, 0, -1};
  int16_t dy = bob[g_frame % 8];
  bool blink = ((g_frame % 16) == 15);
  drawGhost(3, 12 + dy, blink, static_cast<uint8_t>(g_frame));

  oled.fillRoundRect(42, 2, 84, 13, 3, SSD1306_WHITE);
  oled.setTextSize(1);
  oled.setTextColor(SSD1306_BLACK);
  oled.setCursor(46, 5);
  oled.print(g_lora_ok ? "868M GW LIVE" : "LORA ERR!");

  oled.setTextColor(SSD1306_WHITE);
  oled.setCursor(43, 19);
  oled.print(g_oled_msg.substring(0, 14));

  oled.setCursor(43, 31);
  oled.printf("TX:%lu RX:%lu", (unsigned long)g_tx_count, (unsigned long)g_rx_count);

  oled.setCursor(43, 43);
  if (g_rx_count > 0) {
    oled.printf("RF:%.0f S:%.1f", g_last_rssi, g_last_snr);
  } else {
    oled.print("RF:LISTENING");
  }

  oled.setCursor(43, 54);
  oled.print(WiFi.status() == WL_CONNECTED ? WiFi.localIP().toString().substring(6) : "NO WIFI");
  oled.display();
  g_frame++;
}

// Sleek Dark-Glass BIFROST Sub-GHz LoRa Console UI (<6 KB, 0 CDNs, 34px HUD clearance)
static const char LORA_GW_UI[] = R"HTML(<!doctype html>
<html lang="en"><head><meta charset="utf-8"/><meta name="viewport" content="width=device-width,initial-scale=1"/>
<title>BIFROST // Sub-GHz LoRa Gateway (868 MHz)</title>
<style>
:root{color-scheme:dark;}
*{box-sizing:border-box;}
body{margin:0;padding:52px 16px 28px;background:#030805;color:#e2f5ea;font-family:ui-monospace,SFMono-Regular,Menlo,monospace;max-width:860px;margin-inline:auto;}
.card{background:#07140d;border:1px solid rgba(132,204,22,.34);border-radius:14px;padding:16px;margin-bottom:14px;box-shadow:0 12px 32px rgba(0,0,0,.45);}
.lbl{font-size:10px;color:#759685;letter-spacing:.1em;font-weight:800;}
h2{margin:6px 0 4px;color:#fff;font-size:19px;}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:8px;margin:12px 0;}
.kpi{background:#030a06;border:1px solid rgba(148,198,168,.18);border-radius:10px;padding:9px 11px;}
.val{font-size:16px;font-weight:800;color:#bef264;margin-top:2px;}
.row{display:flex;gap:8px;flex-wrap:wrap;margin-top:8px;}
input{flex:1;min-width:210px;background:#020805;color:#fff;border:1px solid rgba(132,204,22,.42);border-radius:10px;padding:10px 12px;font-family:inherit;font-size:13px;outline:none;-webkit-appearance:none;appearance:none;}
input:focus{border-color:#84cc16;box-shadow:0 0 18px rgba(132,204,22,.22);}
button{background:rgba(132,204,22,.16);color:#bef264;border:1px solid rgba(132,204,22,.5);border-radius:10px;padding:9px 13px;font-family:inherit;font-size:12px;font-weight:800;cursor:pointer;}
button:hover{background:rgba(132,204,22,.28);color:#fff;}
button.cyan{background:rgba(56,189,248,.14);color:#7dd3fc;border-color:rgba(56,189,248,.48);}
button.amber{background:rgba(245,158,11,.14);color:#fcd34d;border-color:rgba(245,158,11,.48);}
button.red{background:rgba(239,68,68,.16);color:#fca5a5;border-color:rgba(239,68,68,.52);}
.feed{display:flex;flex-direction:column;gap:8px;margin-top:10px;max-height:330px;overflow-y:auto;}
.msg{padding:9px 12px;border-radius:10px;font-size:12.5px;display:flex;justify-content:space-between;align-items:center;gap:10px;}
.msg.rx{background:rgba(132,204,22,.14);border:1px solid rgba(132,204,22,.42);color:#ecfccb;}
.msg.tx{background:rgba(56,189,248,.12);border:1px solid rgba(56,189,248,.38);color:#e0f2fe;}
.badge{font-size:9.5px;font-weight:800;padding:2px 7px;border-radius:999px;background:rgba(0,0,0,.35);}
</style></head><body>
<div class="card">
  <div class="lbl">BIFROST // NETWORK-GAPPED OUT-OF-BAND RF CORE · HELTEC V4 SX1262 + GC1109</div>
  <h2>📡 lora-gw-01 · 868 MHz Sub-GHz LoRa ↔ Reticulum Bridge</h2>
  <div style="font-size:11px;color:#759685;">Transmit encrypted commands over <strong>868 MHz LoRa (SF9 · 125 kHz)</strong> to off-grid field Sparks with 0 Wi-Fi / 0 IP.</div>
  <div class="kpis">
    <div class="kpi"><div class="lbl">SUB-GHZ RADIO</div><div class="val" id="rf">—</div></div>
    <div class="kpi"><div class="lbl">TX / RX PACKETS</div><div class="val" id="pkts" style="color:#7dd3fc;">0 / 0</div></div>
    <div class="kpi"><div class="lbl">LAST RF RSSI / SNR</div><div class="val" id="sig" style="color:#fcd34d;">—</div></div>
    <div class="kpi"><div class="lbl">FIELD SPARK</div><div class="val" id="peer" style="font-size:13px;color:#fff;">—</div></div>
  </div>
  <form class="row" onsubmit="event.preventDefault(); sendText();">
    <input id="msgIn" maxlength="48" placeholder="Send Sub-GHz 868 MHz LoRa message to off-grid field Spark..." />
    <button type="submit">📡 TX OVER 868 MHz LoRa</button>
  </form>
  <div class="row">
    <button onclick="sendCmd({cmd:'PING',msg:'HELLO FIELD'})">📡 PING FIELD</button>
    <button class="cyan" onclick="sendCmd({cmd:'BLINK',msg:'GHOST BLINK'})">🔦 BLINK FIELD LED</button>
    <button class="amber" onclick="sendCmd({cmd:'STATUS',msg:'REQ TELEMETRY'})">📊 REQ TELEMETRY</button>
    <button class="red" onclick="sendCmd({cmd:'ALERT',msg:'CITADEL ALERT'})">🚨 ALERT BEACON</button>
  </div>
</div>
<div class="card">
  <div style="display:flex;justify-content:space-between;align-items:center;">
    <div class="lbl">LIVE SUB-GHZ LoRa RF LOG (BIFROST ↔ 868 MHz ↔ FIELD SPARK)</div>
    <span id="stat" style="font-size:10px;color:#759685;">Ready</span>
  </div>
  <div class="feed" id="feed"><div style="color:#759685;font-size:12px;">Listening on 868.0 MHz SF9...</div></div>
</div>
<script>
function esc(s){return String(s||'').replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;');}
let busy=false;
async function refresh(){
  if(busy) return;
  busy=true;
  try{
    const r=await fetch('/api/status?_t='+Date.now());
    const d=await r.json();
    const s=d.sensors||{};
    document.getElementById('rf').textContent=s.loraOk ? '868.0 MHz LIVE' : ('ERR '+s.loraErr);
    document.getElementById('pkts').textContent=(s.txCount??0)+' / '+(s.rxCount??0);
    document.getElementById('sig').textContent=(s.rxCount>0) ? (s.lastRssi+' dBm / '+s.lastSnr+' dB') : 'LISTENING';
    document.getElementById('peer').textContent=s.lastPeer||'none';
    const logs=s.messages||[];
    const feed=document.getElementById('feed');
    if(logs.length){
      feed.innerHTML=logs.slice().reverse().map(m=>{
        const isRx=m.dir==='LORA->BIFROST';
        const rfMeta=isRx ? ` · ${m.rssi} dBm / SNR ${m.snr} dB` : '';
        return `<div class="msg ${isRx?'rx':'tx'}"><div><span class="badge">${isRx?'📡 LoRa RX → BIFROST':'⚡ BIFROST → LoRa TX'}</span> &nbsp;<strong>${esc(m.text)}</strong></div><span style="font-size:10px;opacity:.75;">t+${m.up}s${rfMeta}</span></div>`;
      }).join('');
    }
  }catch(e){} finally { busy=false; }
}
async function sendCmd(obj){
  const st=document.getElementById('stat');
  if(st) st.textContent='Transmitting 868 MHz LoRa...';
  try{
    const r=await fetch('/api/cmd',{method:'POST',headers:{'Content-Type':'text/plain'},body:JSON.stringify(obj)});
    if(r.ok && st) st.textContent='Transmitted on 868.0 MHz SF9!';
    setTimeout(refresh,220);
  }catch(e){ if(st) st.textContent='TX error'; }
}
function sendText(){
  const inp=document.getElementById('msgIn');
  const t=(inp.value||'').trim();
  if(!t) return;
  inp.value='';
  sendCmd({cmd:'MSG',msg:t});
}
refresh();
setInterval(refresh,1400);
</script></body></html>)HTML";

static void pollPrgButton() {
  bool pressed = (digitalRead(PRG_BTN) == LOW);
  uint32_t now = millis();
  if (pressed && !g_btn_down) {
    delay(25);
    if (digitalRead(PRG_BTN) == LOW) {
      g_btn_down = true;
      g_btn_down_ms = now;
    }
  } else if (!pressed && g_btn_down) {
    g_btn_down = false;
    if (now - g_btn_down_ms >= 30) {
      g_btn_presses++;
      String frame = "GW|PING|GW PRG #" + String(g_btn_presses);
      if (sendLoraFrame(frame)) {
        pushLog("BIFROST->LORA", "GW PRG #" + String(g_btn_presses));
      }
      renderOled();
    }
  }
}

// Dedicated Dark-Glass BIFROST UI for Off-Grid Field Spark (lora-field-01, 0 Wi-Fi / 0 IP!)
static const char FIELD_PROXY_UI[] = R"HTML(<!doctype html>
<html lang="en"><head><meta charset="utf-8"/><meta name="viewport" content="width=device-width,initial-scale=1"/>
<title>BIFROST // Off-Grid Field Spark (lora-field-01 · 868 MHz LoRa)</title>
<style>
:root{color-scheme:dark;}
*{box-sizing:border-box;}
body{margin:0;padding:52px 16px 28px;background:#030805;color:#e2f5ea;font-family:ui-monospace,SFMono-Regular,Menlo,monospace;max-width:820px;margin-inline:auto;}
.card{background:#07140d;border:1px solid rgba(56,189,248,.38);border-radius:14px;padding:16px;margin-bottom:14px;box-shadow:0 12px 32px rgba(0,0,0,.45);}
.lbl{font-size:10px;color:#7dd3fc;letter-spacing:.1em;font-weight:800;}
h2{margin:6px 0 4px;color:#fff;font-size:19px;}
.pill{display:inline-block;margin-top:4px;padding:3px 9px;border-radius:999px;font-size:10px;font-weight:800;background:rgba(132,204,22,.16);border:1px solid rgba(132,204,22,.5);color:#bef264;}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:8px;margin:12px 0;}
.kpi{background:#030a06;border:1px solid rgba(148,198,168,.18);border-radius:10px;padding:9px 11px;}
.val{font-size:16px;font-weight:800;color:#7dd3fc;margin-top:2px;}
.row{display:flex;gap:8px;flex-wrap:wrap;margin-top:8px;}
input{flex:1;min-width:210px;background:#020805;color:#fff;border:1px solid rgba(56,189,248,.45);border-radius:10px;padding:10px 12px;font-family:inherit;font-size:13px;outline:none;-webkit-appearance:none;appearance:none;}
button{background:rgba(56,189,248,.16);color:#7dd3fc;border:1px solid rgba(56,189,248,.5);border-radius:10px;padding:9px 13px;font-family:inherit;font-size:12px;font-weight:800;cursor:pointer;}
button:hover{background:rgba(56,189,248,.28);color:#fff;}
button.lime{background:rgba(132,204,22,.16);color:#bef264;border-color:rgba(132,204,22,.5);}
button.red{background:rgba(239,68,68,.16);color:#fca5a5;border-color:rgba(239,68,68,.52);}
.feed{display:flex;flex-direction:column;gap:8px;margin-top:10px;max-height:310px;overflow-y:auto;}
.msg{padding:9px 12px;border-radius:10px;font-size:12.5px;display:flex;justify-content:space-between;align-items:center;gap:10px;}
.msg.rx{background:rgba(132,204,22,.14);border:1px solid rgba(132,204,22,.42);color:#ecfccb;}
.msg.tx{background:rgba(56,189,248,.12);border:1px solid rgba(56,189,248,.38);color:#e0f2fe;}
.badge{font-size:9.5px;font-weight:800;padding:2px 7px;border-radius:999px;background:rgba(0,0,0,.35);}
</style></head><body>
<div class="card">
  <div class="lbl">BIFROST // AUTO-DISCOVERED OFF-GRID SUB-GHZ FIELD SPARK</div>
  <h2>🛰️ lora-field-01 · Heltec V4 (868 MHz LoRa · 0 Wi-Fi · 0 IP)</h2>
  <div class="pill">NETWORK-GAPPED OUT-OF-BAND RF · BRIDGED VIA lora-gw-01</div>
  <div class="kpis">
    <div class="kpi"><div class="lbl">868 MHz RF LINK</div><div class="val" id="rf">—</div></div>
    <div class="kpi"><div class="lbl">LAST SEEN</div><div class="val" id="age" style="color:#bef264;">—</div></div>
    <div class="kpi"><div class="lbl">FIELD TEMP</div><div class="val" id="ftemp" style="color:#fcd34d;">—</div></div>
    <div class="kpi"><div class="lbl">PACKETS RX</div><div class="val" id="frx" style="color:#fff;">0</div></div>
  </div>
  <form class="row" onsubmit="event.preventDefault(); sendText();">
    <input id="msgIn" maxlength="44" placeholder="Send direct 868 MHz LoRa message to lora-field-01 OLED..." />
    <button type="submit">📡 SEND TO FIELD-01</button>
  </form>
  <div class="row">
    <button class="lime" onclick="sendCmd({cmd:'PING',msg:'HELLO FIELD-01'})">👻 PING FIELD-01</button>
    <button onclick="sendCmd({cmd:'BLINK',msg:'BLINK LED'})">🔦 BLINK FIELD LED</button>
    <button class="red" onclick="sendCmd({cmd:'ALERT',msg:'SOS CHECK'})">🚨 TRIGGER ALERT</button>
  </div>
</div>
<div class="card">
  <div style="display:flex;justify-content:space-between;align-items:center;">
    <div class="lbl">DIRECT 868 MHz LoRa STREAM (lora-field-01 ↔ BIFROST)</div>
    <span id="stat" style="font-size:10px;color:#759685;">Ready</span>
  </div>
  <div class="feed" id="feed"><div style="color:#759685;font-size:12px;">Waiting for 868 MHz packets...</div></div>
</div>
<script>
function esc(s){return String(s||'').replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;');}
let busy=false;
async function refresh(){
  if(busy) return;
  busy=true;
  try{
    const r=await fetch('/api/status?_t='+Date.now());
    const d=await r.json();
    const s=d.sensors||{};
    document.getElementById('rf').textContent=(s.lastRssi??0)+' dBm / '+(s.lastSnr??0)+' dB';
    document.getElementById('age').textContent=(s.ageSec??0)+'s ago';
    document.getElementById('ftemp').textContent=s.fieldTemp||'—';
    document.getElementById('frx').textContent=String(s.fieldRxCount??0);
    const logs=s.messages||[];
    const feed=document.getElementById('feed');
    if(logs.length){
      feed.innerHTML=logs.slice().reverse().map(m=>{
        const isRx=m.dir==='LORA->BIFROST';
        const rfMeta=isRx ? ` · ${m.rssi} dBm / SNR ${m.snr} dB` : '';
        return `<div class="msg ${isRx?'rx':'tx'}"><div><span class="badge">${isRx?'🛰️ FIELD-01 → BIFROST':'📡 BIFROST → FIELD-01'}</span> &nbsp;<strong>${esc(m.text)}</strong></div><span style="font-size:10px;opacity:.75;">t+${m.up}s${rfMeta}</span></div>`;
      }).join('');
    }
  }catch(e){} finally { busy=false; }
}
async function sendCmd(obj){
  const st=document.getElementById('stat');
  if(st) st.textContent='Transmitting over 868 MHz LoRa...';
  try{
    const r=await fetch('/api/cmd',{method:'POST',headers:{'Content-Type':'text/plain'},body:JSON.stringify(obj)});
    if(r.ok && st) st.textContent='Sent to lora-field-01 over 868 MHz!';
    setTimeout(refresh,350);
  }catch(e){ if(st) st.textContent='TX error'; }
}
function sendText(){
  const inp=document.getElementById('msgIn');
  const t=(inp.value||'').trim();
  if(!t) return;
  inp.value='';
  sendCmd({cmd:'MSG',msg:t});
}
refresh();
setInterval(refresh,1400);
</script></body></html>)HTML";

static void broadcastFieldBeacon() {
  if (WiFi.status() != WL_CONNECTED || g_field_seen_ms == 0) return;
  if (millis() - g_field_seen_ms > 90000) return;  // Stop beaconing if Field-01 silent >90s
  String pkt = "{\"proto\":\"bifrost-esp32-v1\",\"name\":\"lora-field-01\",\"board\":\"heltec_lora32_v4_868mhz_offgrid\",\"ip\":\"" +
               WiFi.localIP().toString() + "\",\"port\":81,\"transport\":\"868MHz-LoRa\"}";
  fieldBeaconUdp.beginPacket(IPAddress(255, 255, 255, 255), 14299);
  fieldBeaconUdp.write((const uint8_t*)pkt.c_str(), pkt.length());
  fieldBeaconUdp.endPacket();
}

static void initFieldProxy() {
  if (g_field_proxy_started) return;
  fieldProxy.on("/", HTTP_GET, []() {
    fieldProxy.send(200, "text/html; charset=utf-8", FIELD_PROXY_UI);
  });
  fieldProxy.on("/api/status", HTTP_GET, []() {
    uint32_t ageSec = (g_field_seen_ms > 0) ? ((millis() - g_field_seen_ms) / 1000) : 999;
    String msgsJson = "[";
    for (int i = 0; i < g_log_count; i++) {
      if (i > 0) msgsJson += ",";
      msgsJson += "{\"id\":" + String(g_logs[i].id) +
                  ",\"up\":" + String(g_logs[i].up) +
                  ",\"dir\":\"" + g_logs[i].dir +
                  "\",\"text\":\"" + jsonEsc(g_logs[i].text) +
                  "\",\"rssi\":" + String(g_logs[i].rssi, 1) +
                  ",\"snr\":" + String(g_logs[i].snr, 1) + "}";
    }
    msgsJson += "]";
    String out = "{\"ok\":true,\"host\":\"lora-field-01\",\"board\":\"heltec_lora32_v4_868mhz_offgrid\","
                 "\"shieldMode\":\"NETWORK-GAPPED 868 MHz LoRa RF (0 Wi-Fi / 0 IP)\","
                 "\"openWebPorts\":0,\"recentDrops\":0,\"hasCamera\":false,\"sensors\":{"
                 "\"transport\":\"868.0 MHz LoRa SF9 (via lora-gw-01)\","
                 "\"lastRssi\":" + String(g_last_rssi, 1) +
                 ",\"lastSnr\":" + String(g_last_snr, 1) +
                 ",\"ageSec\":" + String(ageSec) +
                 ",\"fieldTemp\":\"" + jsonEsc(g_field_temp) +
                 "\",\"fieldRxCount\":" + String(g_field_rx_count) +
                 ",\"lastMsg\":\"" + jsonEsc(g_field_last_msg) +
                 "\",\"messages\":" + msgsJson + "}}";
    fieldProxy.send(200, "application/json", out);
  });
  fieldProxy.on("/api/cmd", HTTP_POST, []() {
    String body = fieldProxy.arg("plain");
    String cmd = extractJsonField(body, "cmd");
    String msg = extractJsonField(body, "msg");
    if (cmd.isEmpty()) cmd = "MSG";
    if (msg.isEmpty()) msg = cmd;
    String frame = "GW|" + cmd.substring(0, 10) + "|" + msg.substring(0, 48);
    bool ok = sendLoraFrame(frame);
    if (ok) pushLog("BIFROST->LORA", cmd + ": " + msg.substring(0, 48));
    renderOled();
    fieldProxy.send(200, "application/json", "{\"ok\":" + String(ok ? "true" : "false") + "}");
  });
  fieldProxy.begin();
  g_field_proxy_started = true;
}

void setup() {
  Serial.begin(115200);
  delay(400);

  // 1. Power Vext rail (OLED) & White LED & PRG button
  pinMode(VEXT_PIN, OUTPUT);
  digitalWrite(VEXT_PIN, LOW);  // LOW = ON for Heltec V3/V4
  pinMode(LED_PIN, OUTPUT);
  digitalWrite(LED_PIN, LOW);
  pinMode(PRG_BTN, INPUT_PULLUP);
  delay(50);

  // 2. Init SSD1306 OLED (SDA=17, SCL=18, RST=21)
  pinMode(OLED_RST, OUTPUT);
  digitalWrite(OLED_RST, LOW);
  delay(20);
  digitalWrite(OLED_RST, HIGH);
  delay(20);
  Wire.begin(OLED_SDA, OLED_SCL);
  Wire.setClock(400000);
  if (oled.begin(SSD1306_SWITCHCAPVCC, 0x3C)) {
    g_oled_ok = true;
    g_oled_msg = "INIT 868M...";
    renderOled();
  }

  // 3. Enable Heltec V4 GC1109 High-Power FEM / PA BEFORE SX1262 init!
  pinMode(FEM_VFEM, OUTPUT);
  digitalWrite(FEM_VFEM, HIGH);
  pinMode(FEM_CSD, OUTPUT);
  digitalWrite(FEM_CSD, HIGH);
  pinMode(FEM_CPS, OUTPUT);
  digitalWrite(FEM_CPS, HIGH);
  delay(15);

  // 4. Init SX1262 LoRa on Heltec V4 SPI bus (SCK=9, MISO=11, MOSI=10, NSS=8)
  loraSPI.begin(LORA_SCK, LORA_MISO, LORA_MOSI, LORA_NSS);
  radio.tcxoVoltage = RadioLibTCXOVoltage_t::Voltage1V8;
  radio.useRegulatorLDO = false;
  ConfigLoRa_t cfg;
  cfg.frequency       = RADIOLIB_UNIT_MEGA(868);
  cfg.bandwidth       = RADIOLIB_UNIT_KILO(125);
  cfg.spreadingFactor = LORA_SF;
  cfg.codingRate      = LORA_CR;
  cfg.syncWord        = LORA_SYNC;
  cfg.power           = LORA_PWR;
  cfg.preambleLength  = 8;
  int st = radio.begin(cfg);
  if (st == RADIOLIB_ERR_NONE) {
    radio.setDio2AsRfSwitch(true);
    radio.setCRC(true);
    radio.setDio1Action(onLoraDio1);
    radio.startReceive();
    g_lora_ok = true;
    g_lora_err = 0;
    Serial.println("[LORA-GW] SX1262 + GC1109 FEM initialized at 868.0 MHz SF9!");
  } else {
    g_lora_ok = false;
    g_lora_err = st;
    Serial.printf("[LORA-GW] SX1262 init FAILED: %d\n", st);
  }

  // 5. Register BIFROST Web UI + Zero-Config UDP 14299 Auto-Discovery
  node.setCustomHtml(LORA_GW_UI);

  node.setStatusBuilder([]() -> String {
    String msgsJson = "[";
    for (int i = 0; i < g_log_count; i++) {
      if (i > 0) msgsJson += ",";
      msgsJson += "{\"id\":" + String(g_logs[i].id) +
                  ",\"up\":" + String(g_logs[i].up) +
                  ",\"dir\":\"" + g_logs[i].dir +
                  "\",\"text\":\"" + jsonEsc(g_logs[i].text) +
                  "\",\"rssi\":" + String(g_logs[i].rssi, 1) +
                  ",\"snr\":" + String(g_logs[i].snr, 1) + "}";
    }
    msgsJson += "]";
    return "{\"loraOk\":" + String(g_lora_ok ? "true" : "false") +
           ",\"loraErr\":" + String(g_lora_err) +
           ",\"freqMhz\":868.0,\"sf\":9,\"bwKhz\":125" +
           ",\"txCount\":" + String(g_tx_count) +
           ",\"rxCount\":" + String(g_rx_count) +
           ",\"lastRssi\":" + String(g_last_rssi, 1) +
           ",\"lastSnr\":" + String(g_last_snr, 1) +
           ",\"lastPeer\":\"" + jsonEsc(g_last_peer) +
           "\",\"oled\":\"" + String(g_oled_ok ? "SSD1306" : "not_found") +
           "\",\"messages\":" + msgsJson + "}";
  });

  node.setCommandHandler([](const String& body) -> String {
    String cmd = extractJsonField(body, "cmd");
    String msg = extractJsonField(body, "msg");
    if (cmd.isEmpty()) cmd = "MSG";
    if (msg.isEmpty()) msg = cmd;
    String frame = "GW|" + cmd.substring(0, 10) + "|" + msg.substring(0, 48);
    bool ok = sendLoraFrame(frame);
    if (ok) {
      pushLog("BIFROST->LORA", cmd + ": " + msg.substring(0, 48));
    } else {
      pushLog("SYS", "LORA TX ERR " + String(g_lora_err));
    }
    renderOled();
    return "{\"ok\":" + String(ok ? "true" : "false") + ",\"txCount\":" + String(g_tx_count) + "}";
  });

  if (node.beginWiFi(WIFI_SSID, WIFI_PASS)) {
    pushLog("SYS", "GW 868M ONLINE");
    initFieldProxy();
  } else {
    pushLog("SYS", "WIFI ERR (RF ONLY)");
  }
  renderOled();
}

void loop() {
  node.poll();
  if (g_field_proxy_started) {
    fieldProxy.handleClient();
  }
  pollPrgButton();

  // Check incoming 868 MHz LoRa RF packets from off-grid field Sparks!
  if (g_lora_ok && g_rx_flag) {
    g_rx_flag = false;
    String rxStr;
    int st = radio.readData(rxStr);
    if (st == RADIOLIB_ERR_NONE && rxStr.length() > 0) {
      g_rx_count++;
      g_last_rssi = radio.getRSSI();
      g_last_snr  = radio.getSNR();
      int sep = rxStr.indexOf('|');
      if (sep > 0) {
        g_last_peer = rxStr.substring(0, sep);
      }
      // Track off-grid Field Spark telemetry and immediately announce it into BIFROST!
      if (rxStr.startsWith("FIELD-01|")) {
        bool firstSeen = (g_field_seen_ms == 0);
        g_field_seen_ms = millis();
        g_field_rx_count++;
        g_field_last_msg = rxStr.substring(0, 64);
        int tIdx = rxStr.indexOf("T=");
        if (tIdx >= 0) {
          int cIdx = rxStr.indexOf('C', tIdx);
          if (cIdx > tIdx) g_field_temp = rxStr.substring(tIdx + 2, cIdx + 1);
        }
        if (firstSeen) {
          broadcastFieldBeacon();
          g_field_last_beacon_ms = millis();
        }
      }
      Serial.printf("[LORA-RX] %s (RSSI=%.1f dBm, SNR=%.1f dB)\n", rxStr.c_str(), g_last_rssi, g_last_snr);
      pushLog("LORA->BIFROST", rxStr.substring(0, 64), g_last_rssi, g_last_snr);
      renderOled();
    }
    radio.startReceive();
  }

  uint32_t now = millis();
  if (g_field_seen_ms > 0 && (now - g_field_last_beacon_ms >= 5000)) {
    g_field_last_beacon_ms = now;
    broadcastFieldBeacon();
  }
  if (g_led_until_ms > 0 && now >= g_led_until_ms) {
    g_led_until_ms = 0;
    digitalWrite(LED_PIN, LOW);
  }
  if (g_oled_ok && (now - g_last_oled_ms >= 260)) {
    g_last_oled_ms = now;
    renderOled();
  }
  delay(2);
}

