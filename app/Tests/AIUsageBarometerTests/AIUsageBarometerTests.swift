import XCTest
import AppKit
@testable import AIUsageBarometer

final class AIUsageBarometerTests: XCTestCase {
    func testSemverIsNewer() {
        XCTAssertTrue(AppDelegate.semverIsNewer("v0.10.7", than: "v0.10.6"))
        XCTAssertTrue(AppDelegate.semverIsNewer("v0.10.6", than: "v0.10.5"))
        XCTAssertTrue(AppDelegate.semverIsNewer("0.11.0", than: "v0.10.9"))
        XCTAssertTrue(AppDelegate.semverIsNewer("v1.0.0", than: "0.99.99"))
        XCTAssertFalse(AppDelegate.semverIsNewer("v0.10.6", than: "v0.10.6"))
        XCTAssertFalse(AppDelegate.semverIsNewer("0.10.5", than: "v0.10.6"))
        XCTAssertFalse(AppDelegate.semverIsNewer("v0.9.9", than: "v0.10.0"))
    }

    func testGaugeColorParsingAndFallback() {
        let claude = Gauge.color("#C66D28")
        XCTAssertEqual(claude.redComponent, CGFloat(0xC6) / 255.0, accuracy: 0.002)
        XCTAssertEqual(claude.greenComponent, CGFloat(0x6D) / 255.0, accuracy: 0.002)
        XCTAssertEqual(claude.blueComponent, CGFloat(0x28) / 255.0, accuracy: 0.002)

        let codex = Gauge.color("1A8BA6")
        XCTAssertEqual(codex.redComponent, CGFloat(0x1A) / 255.0, accuracy: 0.002)
        XCTAssertEqual(codex.greenComponent, CGFloat(0x8B) / 255.0, accuracy: 0.002)
        XCTAssertEqual(codex.blueComponent, CGFloat(0xA6) / 255.0, accuracy: 0.002)

        let gemini = Gauge.color("#158F6A")
        XCTAssertEqual(gemini.redComponent, CGFloat(0x15) / 255.0, accuracy: 0.002)
        XCTAssertEqual(gemini.greenComponent, CGFloat(0x8F) / 255.0, accuracy: 0.002)
        XCTAssertEqual(gemini.blueComponent, CGFloat(0x6A) / 255.0, accuracy: 0.002)

        let invalid = Gauge.color("not-a-hex")
        XCTAssertEqual(invalid, Gauge.fg)
    }

    func testUsageJSONDecoding() throws {
        let json = #"""
        {
          "version": "v0.10.6",
          "update": {"available": false, "latest": ""},
          "updated": "17:00:00",
          "services": [
            {
              "name": "Claude",
              "on": false,
              "error": "",
              "color": "#C66D28",
              "credits": "",
              "windows": [
                {"label": "5h", "left": -1, "color": "#C66D28", "resets": "", "show": false, "pct": true},
                {"label": "1w", "left": -1, "color": "#C66D28", "resets": "", "show": false, "pct": true}
              ]
            },
            {
              "name": "Codex",
              "on": true,
              "error": "",
              "color": "#1A8BA6",
              "credits": "Credits: \"promo\"",
              "windows": [
                {"label": "5h", "left": 80, "color": "#1A8BA6", "resets": "2h 10m", "show": true, "pct": true}
              ]
            },
            {
              "name": "Gemini",
              "on": true,
              "error": "",
              "color": "#158F6A",
              "credits": "",
              "windows": [
                {"label": "5h", "left": 88, "color": "#158F6A", "resets": "1h 55m", "show": true, "pct": true},
                {"label": "1w", "left": 94, "color": "#158F6A", "resets": "1d 19h", "show": true, "pct": true}
              ]
            }
          ]
        }
        """#
        let data = try XCTUnwrap(json.data(using: .utf8))
        let usage = try JSONDecoder().decode(Usage.self, from: data)
        XCTAssertEqual(usage.version, "v0.10.6")
        XCTAssertEqual(usage.services.count, 3)
        XCTAssertEqual(usage.services[0].windows[0].left, -1)
        XCTAssertEqual(usage.services[1].credits, "Credits: \"promo\"")
        XCTAssertEqual(usage.services[2].windows.map(\.label), ["5h", "1w"])
        XCTAssertEqual(usage.services[2].windows.map(\.left), [88, 94])
    }

    func testSettingsAtomicWritePermissionsAndFallback() throws {
        let tmp = FileManager.default.temporaryDirectory
            .appendingPathComponent("aib-settings-test-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: tmp) }
        let customDir = tmp.path

        Settings.clearMemoryCache()
        XCTAssertEqual(Settings.read("missing_key", "fallback", customDir: customDir), "fallback")
        Settings.write("gemini_on", "1", customDir: customDir)
        XCTAssertEqual(Settings.read("gemini_on", "0", customDir: customDir), "1")

        let attrs = try FileManager.default.attributesOfItem(atPath: customDir + "/gemini_on")
        let perms = (attrs[.posixPermissions] as? NSNumber)?.intValue
        XCTAssertEqual(perms, 0o600)
    }

    func testGaugeViewToolTip() {
        let view = GaugeView()
        view.metrics = Gauge.float
        view.rows = [
            Row(service: "Gemini", label: "5h", left: 88, color: Gauge.color("#158F6A"), resets: "1h 55m", pct: true),
            Row(service: "Gemini", label: "1w", left: 94, color: Gauge.color("#158F6A"), resets: "", pct: true),
            Row(service: "Claude", label: "5h", left: -1, color: Gauge.color("#C66D28"), resets: "", pct: true),
        ]
        XCTAssertEqual(view.toolTip, "Gemini 5h: 88% left · recovers in 1h 55m\nGemini 1w: 94% left")

        view.metrics = Gauge.panel
        XCTAssertNil(view.toolTip)

        view.metrics = Gauge.float
        view.errors = ["Codex: Waiting"]
        XCTAssertEqual(
            view.toolTip,
            "Gemini 5h: 88% left · recovers in 1h 55m\nGemini 1w: 94% left\nCodex: Waiting"
        )
    }
}
