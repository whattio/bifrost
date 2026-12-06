#pragma once

#include <Arduino.h>
#include <WebServer.h>
#include <WiFi.h>
#include <WiFiUdp.h>
#include <functional>

namespace bifrost {

static constexpr uint16_t DISCOVERY_UDP_PORT = 14299;
static constexpr uint32_t BEACON_INTERVAL_MS = 5000;

class BifrostNode {
 public:
  using StatusBuilder = std::function<String()>;
  using CommandHandler = std::function<String(const String&)>;

  BifrostNode(const char* name, const char* board, uint16_t port = 80)
      : _name(name),
        _board(board),
        _port(port),
        _server(port),
        _customHtml(nullptr),
        _lastBeaconMs(0),
        _started(false) {}

  void setCustomHtml(const char* html) { _customHtml = html; }
  void setStatusBuilder(StatusBuilder fn) { _statusBuilder = fn; }
  void setCommandHandler(CommandHandler fn) { _commandHandler = fn; }

  bool beginWiFi(const char* ssid, const char* pass, uint32_t timeoutMs = 15000) {
    WiFi.mode(WIFI_STA);
    WiFi.setHostname(_name);
    WiFi.begin(ssid, pass);

    const uint32_t start = millis();
    while (WiFi.status() != WL_CONNECTED && (millis() - start) < timeoutMs) {
      delay(250);
    }
    if (WiFi.status() != WL_CONNECTED) {
      return false;
    }

    _server.on("/", HTTP_GET, [this]() {
      if (_customHtml != nullptr) {
        _server.send(200, "text/html; charset=utf-8", _customHtml);
      } else {
        _server.send(200, "text/plain", String("BIFROST Node: ") + _name);
      }
    });

    _server.on("/api/status", HTTP_GET, [this]() {
      String sensors = _statusBuilder ? _statusBuilder() : "{}";
      String out = "{\"ok\":true,\"host\":\"" + String(_name) +
                   "\",\"board\":\"" + String(_board) +
                   "\",\"ip\":\"" + WiFi.localIP().toString() +
                   "\",\"mac\":\"" + WiFi.macAddress() +
                   "\",\"rssiDbm\":" + String(WiFi.RSSI()) +
                   ",\"tempC\":" + String(temperatureRead(), 1) +
                   ",\"sensors\":" + sensors + "}";
      _server.send(200, "application/json", out);
    });

    _server.on("/api/cmd", HTTP_POST, [this]() {
      String body = _server.arg("plain");
      String resp = _commandHandler ? _commandHandler(body) : "{\"ok\":false,\"error\":\"no_handler\"}";
      _server.send(200, "application/json", resp);
    });

    _server.begin();
    _started = true;
    broadcastBeacon();
    _lastBeaconMs = millis();
    return true;
  }

  void broadcastBeacon() {
    if (WiFi.status() != WL_CONNECTED) return;
    String pkt = "{\"proto\":\"bifrost-esp32-v1\",\"name\":\"" + String(_name) +
                 "\",\"board\":\"" + String(_board) +
                 "\",\"ip\":\"" + WiFi.localIP().toString() +
                 "\",\"port\":" + String(_port) +
                 ",\"mac\":\"" + WiFi.macAddress() +
                 "\",\"rssi\":" + String(WiFi.RSSI()) +
                 ",\"tempC\":" + String(temperatureRead(), 1) +
                 ",\"hasCamera\":false}";
    _udp.beginPacket(IPAddress(255, 255, 255, 255), DISCOVERY_UDP_PORT);
    _udp.write(reinterpret_cast<const uint8_t*>(pkt.c_str()), pkt.length());
    _udp.endPacket();
  }

  void poll() {
    if (!_started) return;
    _server.handleClient();
    const uint32_t now = millis();
    if (now - _lastBeaconMs >= BEACON_INTERVAL_MS) {
      _lastBeaconMs = now;
      broadcastBeacon();
    }
  }

 private:
  const char* _name;
  const char* _board;
  uint16_t _port;
  WebServer _server;
  WiFiUDP _udp;
  const char* _customHtml;
  StatusBuilder _statusBuilder;
  CommandHandler _commandHandler;
  uint32_t _lastBeaconMs;
  bool _started;
};

}  // namespace bifrost
