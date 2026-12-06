# BIFROST Hardware Firmware — Heltec WiFi LoRa 32 V4 (868 MHz)

Clean-room ESP32-S3 + SX1262 Sub-GHz LoRa firmware pair for connecting off-grid **GHOST / Reticulum (RNS)** field nodes to **BIFROST**.

## Contents

| Path | Role | Networking |
| :--- | :--- | :--- |
| [`heltec_lora_gw/heltec_lora_gw.ino`](heltec_lora_gw/heltec_lora_gw.ino) | **LoRa Gateway (`lora-gw-01`)** — bridges 868 MHz LoRa packets into BIFROST via `BifrostNode.h`, UDP `14299` LAN Auto-Scout, and a dedicated port `81` proxy giving off-grid field nodes their own 128-bit Reticulum address. | Wi-Fi + 868 MHz LoRa |
| [`heltec_lora_field/heltec_lora_field.ino`](heltec_lora_field/heltec_lora_field.ino) | **Off-Grid Field Spark (`lora-field-01`)** — 100% network-gapped RF sensor/beacon. Transmits & receives encrypted/compact payloads over pure 868 MHz LoRa with live OLED RSSI/SNR HUD. | **868 MHz LoRa ONLY** (Zero Wi-Fi, Zero BLE, Zero IP) |
| [`include/BifrostNode.h`](include/BifrostNode.h) | Shared header-only BIFROST node library (UDP `14299` auto-discovery beacon + HTTP status/control helpers). | Wi-Fi / LAN |

---

## Hardware Safety Rules (Heltec WiFi LoRa 32 V4)

> **CRITICAL — +28 dBm GC1109 Power Amplifier:**
> **NEVER** power on or transmit on a Heltec V4 without an **868 MHz antenna** securely attached to the SMA/IPEX connector. Running the GC1109 PA open-circuit can permanently damage the RF front-end.

- **Never map peripherals to GPIO `39`–`42`** — reserved for ESP32-S3 hardware JTAG.
- **Keep `secrets.h` local** — `**/secrets.h` is gitignored so Wi-Fi credentials are never committed.

### Verified Heltec V4 Pinout

| Subsystem | Pins | Notes |
| :--- | :--- | :--- |
| **SX1262 LoRa SPI** | `SCK=9`, `MOSI=10`, `MISO=11`, `NSS=8`, `RST=12`, `BUSY=13`, `DIO1=14` | `FSPI` bus |
| **GC1109 High-Power FEM / PA** | `FEM_CSD=2`, `FEM_CPS=46`, `FEM_VFEM=7` | All `HIGH` for active TX/RX |
| **SSD1306 OLED (128×64)** | `SDA=17`, `SCL=18`, `RST=21`, `VEXT=36` | `VEXT` is active-`LOW` |
| **Onboard LED / PRG Button** | `LED=35`, `PRG=0` | `PRG` is active-`LOW` |

### Default RF Parameters
- **Frequency:** `868.0 MHz` (EU/ETSI 868 MHz ISM compliant)
- **Bandwidth:** `125 kHz` · **SF:** `9` · **CR:** `4/7` · **Sync Word:** `0x12`
- **SX1262 Drive:** `10 dBm` into the GC1109 FEM

---

## Quick Start (Flashing)

1. **Install libraries** (Arduino IDE or PlatformIO for `esp32s3` / `heltec_wifi_lora_32_V3`):
   - `RadioLib`
   - `Adafruit GFX Library`
   - `Adafruit SSD1306`
2. **Include `BifrostNode.h`**:
   - Add `firmware/include` to your compiler include path (or copy `include/BifrostNode.h` into the `heltec_lora_gw/` sketch folder for Arduino IDE).
3. **Configure Gateway Wi-Fi** (Gateway only — Field Spark needs zero Wi-Fi):
   ```bash
   cp firmware/heltec_lora_gw/secrets.h.example firmware/heltec_lora_gw/secrets.h
   # Edit secrets.h with your local Wi-Fi SSID & password
   ```
4. **Attach 868 MHz antennas to both boards**, flash `heltec_lora_gw.ino` to Board #1 and `heltec_lora_field.ino` to Board #2, and open **BIFROST** — both `lora-gw-01` and `lora-field-01` will auto-appear in the mesh HUD.
