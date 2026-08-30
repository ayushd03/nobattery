import Foundation

struct BatterySnapshot: Equatable {
    var percent: UInt8
    var onBattery: Bool
    var isCharging: Bool
    var present: Bool

    func statusLine(threshold: UInt8, paused: Bool) -> String {
        if !present {
            return paused ? "Paused · no battery" : "No battery"
        }
        if paused {
            return "Paused · \(percent)%"
        }
        let power = (isCharging || !onBattery) ? "charging" : "on battery"
        return "\(percent)% \(power) · alert at \(threshold)%"
    }

    func caption(threshold: UInt8, paused: Bool, ignoreCharging: Bool) -> String {
        if paused { return "Alerts paused" }
        if !present { return "No battery" }
        if isCharging || !onBattery {
            return ignoreCharging
                ? "Charging · alerts wait until you unplug"
                : "Charging · alerts at \(threshold)%"
        }
        if percent <= threshold {
            return "At the \(threshold)% limit · plug in"
        }
        return "Will alert at \(threshold)%"
    }
}

struct TriggerConfig: Equatable {
    var thresholdPercent: UInt8
    var hysteresisPercent: UInt8
    var ignoreWhenCharging: Bool

    static let `default` = TriggerConfig(
        thresholdPercent: 20,
        hysteresisPercent: 3,
        ignoreWhenCharging: true
    )
}

enum TriggerEvent: String, Equatable {
    case none = "None"
    case crossedBelow = "CrossedBelow"
    case recovered = "Recovered"
}

struct TriggerEngine {
    private var config: TriggerConfig
    private(set) var latched = false

    init(config: TriggerConfig) {
        self.config = config
    }

    mutating func setConfig(_ config: TriggerConfig) {
        self.config = config
    }

    mutating func setLatched(_ latched: Bool) {
        self.latched = latched
    }

    mutating func evaluate(_ snap: BatterySnapshot) -> TriggerEvent {
        if !snap.present {
            return unlatch()
        }
        if config.ignoreWhenCharging && (!snap.onBattery || snap.isCharging) {
            return unlatch()
        }
        let below = snap.percent <= config.thresholdPercent
        let recovered = Int(snap.percent) >= Int(config.thresholdPercent) + Int(config.hysteresisPercent)
        if below && !latched {
            latched = true
            return .crossedBelow
        }
        if recovered && latched {
            latched = false
            return .recovered
        }
        return .none
    }

    private mutating func unlatch() -> TriggerEvent {
        if latched {
            latched = false
            return .recovered
        }
        return .none
    }
}
