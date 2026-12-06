#include <Arduino.h>
#include <SPI.h>
#include <Wire.h>
#include <Adafruit_GFX.h>
#include <Adafruit_SSD1306.h>
#include <RadioLib.h>

// ─────────────────────────────────────────────────────────────────────────────
// Heltec WiFi LoRa 32 V4 — Off-Grid Sub-GHz LoRa Field Spark (lora-field-01)
// 100% NETWORK-GAPPED / OUT-OF-BAND RF CORE: ZERO Wi-Fi · ZERO BLE · ZERO IP!
// NEVER map peripherals to GPIO 39..42 (ESP32-S3 dedicated hardware JTAG!)
// ─────────────────────────────────────────────────────────────────────────────
#define NODE_ID     "FIELD-01"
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
#define FEM_CSD     2
#define FEM_CPS     46
#define FEM_VFEM    7

static constexpr float   LORA_FREQ_MHZ = 868.0f;
static constexpr float   LORA_BW_KHZ   = 125.0f;
static constexpr uint8_t LORA_SF       = 9;
static constexpr uint8_t LORA_CR       = 7;
static constexpr uint8_t LORA_SYNC     = 0x12;
static constexpr int8_t  LORA_PWR      = 10;

SPIClass loraSPI(FSPI);
SX1262 radio = new Module(LORA_NSS, LORA_DIO1, LORA_RST, LORA_BUSY, loraSPI);
static Adafruit_SSD1306 oled(128, 64, &Wire, OLED_RST);

static volatile bool g_rx_flag = false;
static void IRAM_ATTR onLoraDio1() { g_rx_flag = true; }

static bool     g_oled_ok = false;
static bool     g_lora_ok = false;
static int      g_lora_err = 0;
static uint32_t g_tx_count = 0;
static uint32_t g_rx_count = 0;
static float    g_last_rssi = 0.0f;
static float    g_last_snr  = 0.0f;
static String   g_hdr       = "OFF-GRID 868";
static String   g_msg       = "NO WIFI / RF";
static uint32_t g_banner_until = 0;
static uint32_t g_last_oled_ms = 0;
static uint32_t g_last_hb_ms   = 0;
static uint32_t g_frame        = 0;

// LED blink sequencer
static uint8_t  g_blinks_left = 0;
static bool     g_led_state   = false;
static uint32_t g_last_blink  = 0;

// PRG button state
static bool     g_btn_down = false;
static bool     g_btn_long = false;
static uint32_t g_btn_ms   = 0;
static uint32_t g_pings    = 0;

static void queueBlink(uint8_t count) {
  g_blinks_left = count * 2;
  g_last_blink = 0;
}

static bool sendLora(const String& frame) {
  if (!g_lora_ok) return false;
  radio.clearDio1Action();
  int st = radio.transmit(frame.c_str());
  radio.setDio1Action(onLoraDio1);
  radio.startReceive();
  if (st == RADIOLIB_ERR_NONE) {
    g_tx_count++;
    Serial.printf("[FIELD-TX] %s\n", frame.c_str());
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

  if (now < g_banner_until) {
    oled.fillRoundRect(0, 0, 128, 16, 3, SSD1306_WHITE);
    oled.setTextSize(1);
    oled.setTextColor(SSD1306_BLACK);
    oled.setCursor(6, 4);
    oled.print(g_hdr);

    oled.setTextColor(SSD1306_WHITE);
    oled.setTextSize(g_msg.length() <= 10 ? 2 : 1);
    oled.setCursor(2, 22);
    oled.print(g_msg.substring(0, 21));
    if (g_msg.length() > 21) {
      oled.setCursor(2, 34);
      oled.print(g_msg.substring(21, 42));
    }
    oled.setTextSize(1);
    oled.setCursor(2, 54);
    oled.printf("RSSI:%.0f SNR:%.1f", g_last_rssi, g_last_snr);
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
  oled.setCursor(45, 5);
  oled.print(g_lora_ok ? "FIELD 868M" : "LORA ERR!");

  oled.setTextColor(SSD1306_WHITE);
  oled.setCursor(43, 19);
  oled.print(g_msg.substring(0, 14));

  oled.setCursor(43, 31);
  oled.printf("TX:%lu RX:%lu", (unsigned long)g_tx_count, (unsigned long)g_rx_count);

  oled.setCursor(43, 43);
  if (g_rx_count > 0) {
    oled.printf("RF:%.0f S:%.1f", g_last_rssi, g_last_snr);
  } else {
    oled.print("0 WIFI / 0 IP");
  }

  oled.setCursor(43, 54);
  oled.printf("T:%.1fC PRG", temperatureRead());
  oled.display();
  g_frame++;
}

static void pollPrg() {
  bool pressed = (digitalRead(PRG_BTN) == LOW);
  uint32_t now = millis();
  if (pressed && !g_btn_down) {
    delay(25);
    if (digitalRead(PRG_BTN) == LOW) {
      g_btn_down = true;
      g_btn_long = false;
      g_btn_ms = now;
    }
  } else if (pressed && g_btn_down) {
    if (!g_btn_long && (now - g_btn_ms >= 900)) {
      g_btn_long = true;
      g_pings++;
      String frame = String(NODE_ID) + "|SOS|FIELD SOS #" + String(g_pings) + " T=" + String(temperatureRead(), 1) + "C";
      sendLora(frame);
      g_hdr = ">> LORA TX <<";
      g_msg = "SOS #" + String(g_pings);
      g_banner_until = now + 3200;
      queueBlink(6);
      renderOled();
    }
  } else if (!pressed && g_btn_down) {
    g_btn_down = false;
    if (!g_btn_long && (now - g_btn_ms >= 30)) {
      g_pings++;
      String frame = String(NODE_ID) + "|PING|FIELD PING #" + String(g_pings) + " T=" + String(temperatureRead(), 1) + "C";
      sendLora(frame);
      g_hdr = ">> LORA TX <<";
      g_msg = "PING #" + String(g_pings);
      g_banner_until = now + 2600;
      queueBlink(2);
      renderOled();
    }
  }
}

void setup() {
  Serial.begin(115200);
  delay(400);

  pinMode(VEXT_PIN, OUTPUT);
  digitalWrite(VEXT_PIN, LOW);  // LOW = ON
  pinMode(LED_PIN, OUTPUT);
  digitalWrite(LED_PIN, LOW);
  pinMode(PRG_BTN, INPUT_PULLUP);
  delay(50);

  pinMode(OLED_RST, OUTPUT);
  digitalWrite(OLED_RST, LOW);
  delay(20);
  digitalWrite(OLED_RST, HIGH);
  delay(20);
  Wire.begin(OLED_SDA, OLED_SCL);
  Wire.setClock(400000);
  if (oled.begin(SSD1306_SWITCHCAPVCC, 0x3C)) {
    g_oled_ok = true;
    g_msg = "OFF-GRID RF";
    renderOled();
  }

  // Enable Heltec V4 GC1109 FEM/PA
  pinMode(FEM_VFEM, OUTPUT);
  digitalWrite(FEM_VFEM, HIGH);
  pinMode(FEM_CSD, OUTPUT);
  digitalWrite(FEM_CSD, HIGH);
  pinMode(FEM_CPS, OUTPUT);
  digitalWrite(FEM_CPS, HIGH);
  delay(15);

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
    // Announce online over pure 868 MHz LoRa!
    sendLora(String(NODE_ID) + "|ONLINE|OFF-GRID 868M READY T=" + String(temperatureRead(), 1) + "C");
    queueBlink(2);
  } else {
    g_lora_ok = false;
    g_lora_err = st;
    g_msg = "ERR " + String(st);
  }
  renderOled();
}

void loop() {
  pollPrg();

  if (g_lora_ok && g_rx_flag) {
    g_rx_flag = false;
    String rxStr;
    int st = radio.readData(rxStr);
    if (st == RADIOLIB_ERR_NONE && rxStr.length() > 0) {
      g_rx_count++;
      g_last_rssi = radio.getRSSI();
      g_last_snr  = radio.getSNR();
      Serial.printf("[FIELD-RX] %s (RSSI=%.1f SNR=%.1f)\n", rxStr.c_str(), g_last_rssi, g_last_snr);

      // Parse GW|<CMD>|<MSG>
      int p1 = rxStr.indexOf('|');
      int p2 = (p1 > 0) ? rxStr.indexOf('|', p1 + 1) : -1;
      String cmd = (p1 > 0 && p2 > p1) ? rxStr.substring(p1 + 1, p2) : "MSG";
      String body = (p2 > 0) ? rxStr.substring(p2 + 1) : rxStr;

      g_hdr = ">> BIFROST RX <<";
      g_msg = body;
      g_banner_until = millis() + 3800;
      queueBlink(cmd == "ALERT" ? 8 : (cmd == "BLINK" ? 5 : 2));
      renderOled();

      // Short ETSI-friendly pause then ACK back to Gateway -> BIFROST!
      delay(180);
      String ack = String(NODE_ID) + "|ACK|" + body.substring(0, 20) +
                   " (RX " + String(g_last_rssi, 0) + "dBm T=" + String(temperatureRead(), 1) + "C)";
      sendLora(ack);
    }
    radio.startReceive();
  }

  uint32_t now = millis();
  // ETSI 1% duty-cycle compliant heartbeat every 30s (~90ms airtime / 30000ms = 0.3%)
  if (g_lora_ok && (now - g_last_hb_ms >= 30000)) {
    g_last_hb_ms = now;
    sendLora(String(NODE_ID) + "|HB|UP=" + String(now / 1000) + "s T=" + String(temperatureRead(), 1) + "C");
  }

  if (g_blinks_left > 0 && (now - g_last_blink >= 120)) {
    g_last_blink = now;
    g_led_state = !g_led_state;
    digitalWrite(LED_PIN, g_led_state ? HIGH : LOW);
    g_blinks_left--;
    if (g_blinks_left == 0) digitalWrite(LED_PIN, LOW);
  }

  if (g_oled_ok && (now - g_last_oled_ms >= 260)) {
    g_last_oled_ms = now;
    renderOled();
  }
  delay(2);
}

