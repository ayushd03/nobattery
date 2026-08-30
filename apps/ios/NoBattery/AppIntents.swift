import AppIntents

struct StartAlertIntent: AppIntent {
    static var title: LocalizedStringResource = "Start NoBattery Alert"
    static var description = IntentDescription(
        "Evaluate the current battery and flash/sound if below the threshold."
    )
    static var openAppWhenRun = true

    func perform() async throws -> some IntentResult {
        await MainActor.run {
            AppModel.shared.reloadFromStore()
            AppModel.shared.onBatteryChanged()
        }
        return .result()
    }
}

struct TestAlertIntent: AppIntent {
    static var title: LocalizedStringResource = "Test NoBattery Alert"
    static var openAppWhenRun = true

    func perform() async throws -> some IntentResult {
        await MainActor.run {
            AppModel.shared.startAlert(test: true)
        }
        return .result()
    }
}

struct DismissAlertIntent: AppIntent {
    static var title: LocalizedStringResource = "Dismiss NoBattery Alert"
    static var openAppWhenRun = true

    func perform() async throws -> some IntentResult {
        await MainActor.run {
            AppModel.shared.stopAlert()
        }
        return .result()
    }
}

struct NoBatteryShortcuts: AppShortcutsProvider {
    static var appShortcuts: [AppShortcut] {
        AppShortcut(
            intent: StartAlertIntent(),
            phrases: ["Start \(.applicationName) alert"],
            shortTitle: "Start alert",
            systemImageName: "battery.25"
        )
        AppShortcut(
            intent: DismissAlertIntent(),
            phrases: ["Dismiss \(.applicationName) alert"],
            shortTitle: "Dismiss",
            systemImageName: "xmark"
        )
        AppShortcut(
            intent: TogglePauseIntent(),
            phrases: [
                "Pause \(.applicationName) alerts",
                "Resume \(.applicationName) alerts",
            ],
            shortTitle: "Pause or resume",
            systemImageName: "pause"
        )
        AppShortcut(
            intent: SetThresholdIntent(),
            phrases: ["Set \(.applicationName) threshold"],
            shortTitle: "Set threshold",
            systemImageName: "percent"
        )
        AppShortcut(
            intent: TestAlertIntent(),
            phrases: ["Test \(.applicationName) alert"],
            shortTitle: "Test",
            systemImageName: "bell"
        )
    }
}
