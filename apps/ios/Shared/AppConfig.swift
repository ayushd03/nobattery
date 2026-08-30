import Foundation

enum AppGroup {
    static let id = "group.com.nobattery.app"

    static var defaults: UserDefaults {
        UserDefaults(suiteName: id) ?? .standard
    }
}

struct AppConfig: Equatable {
    var thresholdPercent: UInt8 = 20
    var hysteresisPercent: UInt8 = 3
    var ignoreWhenCharging: Bool = true
    var flash: Bool = true
    var flashDurationSecs: UInt64 = 30
    var flashHz: UInt8 = 2
    var sound: Bool = true
    var soundName: String = Sounds.defaultId()
    var soundRepeatSecs: UInt64 = 1
    var paused: Bool = false
    var latched: Bool = false
    var sawOnboarding: Bool = false

    func trigger() -> TriggerConfig {
        TriggerConfig(
            thresholdPercent: thresholdPercent,
            hysteresisPercent: hysteresisPercent,
            ignoreWhenCharging: ignoreWhenCharging
        )
    }

    mutating func sanitize() {
        if thresholdPercent == 0 { thresholdPercent = 1 }
        if thresholdPercent > 100 { thresholdPercent = 100 }
        if hysteresisPercent > 50 { hysteresisPercent = 50 }
        if flashHz == 0 { flashHz = 1 }
        if flashHz > 10 { flashHz = 10 }
        if soundRepeatSecs > 30 { soundRepeatSecs = 30 }
        soundName = Sounds.resolve(soundName).id
    }

    func save() {
        var copy = self
        copy.sanitize()
        let d = AppGroup.defaults
        d.set(Int(copy.thresholdPercent), forKey: "threshold_percent")
        d.set(Int(copy.hysteresisPercent), forKey: "hysteresis_percent")
        d.set(copy.ignoreWhenCharging, forKey: "ignore_when_charging")
        d.set(copy.flash, forKey: "flash")
        d.set(Int(copy.flashDurationSecs), forKey: "flash_duration_secs")
        d.set(Int(copy.flashHz), forKey: "flash_hz")
        d.set(copy.sound, forKey: "sound")
        d.set(copy.soundName, forKey: "sound_name")
        d.set(Int(copy.soundRepeatSecs), forKey: "sound_repeat_secs")
        d.set(copy.paused, forKey: "paused")
        d.set(copy.latched, forKey: "latched")
        d.set(copy.sawOnboarding, forKey: "saw_onboarding")
    }

    static func load() -> AppConfig {
        let d = AppGroup.defaults
        var cfg = AppConfig(
            thresholdPercent: UInt8(clamping: d.object(forKey: "threshold_percent") as? Int ?? 20),
            hysteresisPercent: UInt8(clamping: d.object(forKey: "hysteresis_percent") as? Int ?? 3),
            ignoreWhenCharging: d.object(forKey: "ignore_when_charging") as? Bool ?? true,
            flash: d.object(forKey: "flash") as? Bool ?? true,
            flashDurationSecs: UInt64(d.object(forKey: "flash_duration_secs") as? Int ?? 30),
            flashHz: UInt8(clamping: d.object(forKey: "flash_hz") as? Int ?? 2),
            sound: d.object(forKey: "sound") as? Bool ?? true,
            soundName: d.string(forKey: "sound_name") ?? Sounds.defaultId(),
            soundRepeatSecs: UInt64(d.object(forKey: "sound_repeat_secs") as? Int ?? 1),
            paused: d.bool(forKey: "paused"),
            latched: d.bool(forKey: "latched"),
            sawOnboarding: d.bool(forKey: "saw_onboarding")
        )
        cfg.sanitize()
        return cfg
    }
}
