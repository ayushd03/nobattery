import XCTest

final class TriggerEngineTests: XCTestCase {
    func testGoldenTriggerCases() throws {
        let url = try XCTUnwrap(
            Bundle(for: TriggerEngineTests.self).url(forResource: "trigger-cases", withExtension: "json")
                ?? goldenURLFromRepo()
        )
        let data = try Data(contentsOf: url)
        let fixture = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        let cases = try XCTUnwrap(fixture?["cases"] as? [[String: Any]])
        XCTAssertFalse(cases.isEmpty)
        for caseObj in cases {
            let name = try XCTUnwrap(caseObj["name"] as? String)
            let cfg = try XCTUnwrap(caseObj["config"] as? [String: Any])
            var engine = TriggerEngine(config: triggerConfig(cfg))
            let steps = try XCTUnwrap(caseObj["steps"] as? [[String: Any]])
            for (index, step) in steps.enumerated() {
                if let next = step["set_config"] as? [String: Any] {
                    engine.setConfig(triggerConfig(next))
                    continue
                }
                let snap = try XCTUnwrap(step["eval"] as? [String: Any])
                let event = engine.evaluate(battery(snap))
                let expect = try XCTUnwrap(step["expect"] as? String)
                XCTAssertEqual(event.rawValue, expect, "\(name) step \(index)")
            }
        }
    }

    private func triggerConfig(_ json: [String: Any]) -> TriggerConfig {
        TriggerConfig(
            thresholdPercent: UInt8(json["threshold_percent"] as? Int ?? 20),
            hysteresisPercent: UInt8(json["hysteresis_percent"] as? Int ?? 3),
            ignoreWhenCharging: json["ignore_when_charging"] as? Bool ?? true
        )
    }

    private func battery(_ json: [String: Any]) -> BatterySnapshot {
        BatterySnapshot(
            percent: UInt8(json["percent"] as? Int ?? 0),
            onBattery: json["on_battery"] as? Bool ?? true,
            isCharging: json["is_charging"] as? Bool ?? false,
            present: json["present"] as? Bool ?? true
        )
    }

    private func goldenURLFromRepo() -> URL? {
        var url = URL(fileURLWithPath: #filePath)
        url.deleteLastPathComponent()
        url.deleteLastPathComponent()
        url.deleteLastPathComponent()
        url.deleteLastPathComponent()
        url.appendPathComponent("testdata/trigger-cases.json")
        return FileManager.default.fileExists(atPath: url.path) ? url : nil
    }
}
