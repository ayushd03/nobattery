import AppIntents
import WidgetKit

struct TogglePauseIntent: AppIntent {
    static var title: LocalizedStringResource = "Toggle Pause Alerts"
    static var openAppWhenRun = false

    func perform() async throws -> some IntentResult {
        var config = AppConfig.load()
        config.paused.toggle()
        if !config.paused {
            config.latched = false
        }
        config.save()
        WidgetCenter.shared.reloadAllTimelines()
        return .result()
    }
}

struct SetThresholdIntent: AppIntent {
    static var title: LocalizedStringResource = "Set NoBattery Threshold"
    static var openAppWhenRun = false

    @Parameter(title: "Percent")
    var percent: Int

    func perform() async throws -> some IntentResult {
        var config = AppConfig.load()
        let allowed: [UInt8] = [5, 10, 15, 20, 25, 30]
        let value = UInt8(clamping: percent)
        config.thresholdPercent = allowed.contains(value) ? value : 20
        config.save()
        WidgetCenter.shared.reloadAllTimelines()
        return .result()
    }
}
