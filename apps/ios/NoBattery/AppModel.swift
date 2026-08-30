import Combine
import Foundation
import UIKit
import WidgetKit

@MainActor
final class AppModel: ObservableObject {
    static let shared = AppModel()

    @Published var config: AppConfig
    @Published var snapshot: BatterySnapshot
    @Published var alerting = false
    @Published var flashOn = true

    private var engine: TriggerEngine
    private var alertStarted: Date?
    private var flashTimer: Timer?
    private var soundTimer: Timer?
    private var durationTimer: Timer?
    private let player = AlarmPlayer()

    init() {
        let loaded = AppConfig.load()
        config = loaded
        engine = TriggerEngine(config: loaded.trigger())
        engine.setLatched(loaded.latched)
        snapshot = BatteryReader.current()
        BatteryReader.enable()
        NotificationCenter.default.addObserver(
            forName: UIDevice.batteryLevelDidChangeNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            Task { @MainActor in
                self?.onBatteryChanged()
            }
        }
        NotificationCenter.default.addObserver(
            forName: UIDevice.batteryStateDidChangeNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            Task { @MainActor in
                self?.onBatteryChanged()
            }
        }
        onBatteryChanged()
    }

    func persist() {
        config.save()
        engine.setConfig(config.trigger())
        onBatteryChanged()
        WidgetCenter.shared.reloadAllTimelines()
    }

    func reloadFromStore() {
        config = AppConfig.load()
        engine.setConfig(config.trigger())
        engine.setLatched(config.latched)
    }

    func onBatteryChanged() {
        snapshot = BatteryReader.current()
        let event = engine.evaluate(snapshot)
        let previousLatch = config.latched
        config.latched = engine.latched
        if event != .none || previousLatch != engine.latched {
            config.save()
        }
        WidgetCenter.shared.reloadAllTimelines()
        switch event {
        case .none:
            break
        case .crossedBelow:
            if !config.paused {
                startAlert()
            }
        case .recovered:
            stopAlert()
        }
    }

    func startAlert(test: Bool = false) {
        if alerting, !test { return }
        stopAlert()
        alerting = true
        flashOn = true
        alertStarted = Date()
        if config.sound {
            player.start(name: config.soundName)
        }
        if config.flash {
            let hz = max(1, Int(config.flashHz))
            flashTimer = Timer.scheduledTimer(withTimeInterval: 0.5 / Double(hz), repeats: true) { [weak self] _ in
                Task { @MainActor in
                    self?.flashOn.toggle()
                }
            }
        }
        let repeatSecs = max(1, Double(config.soundRepeatSecs))
        soundTimer = Timer.scheduledTimer(withTimeInterval: repeatSecs, repeats: true) { [weak self] _ in
            Task { @MainActor in
                guard let self, self.config.sound else { return }
                self.player.pulse(name: self.config.soundName)
            }
        }
        if config.flashDurationSecs > 0 {
            durationTimer = Timer.scheduledTimer(
                withTimeInterval: TimeInterval(config.flashDurationSecs),
                repeats: false
            ) { [weak self] _ in
                Task { @MainActor in
                    self?.stopAlert()
                }
            }
        }
    }

    func stopAlert() {
        alerting = false
        flashOn = true
        flashTimer?.invalidate()
        soundTimer?.invalidate()
        durationTimer?.invalidate()
        flashTimer = nil
        soundTimer = nil
        durationTimer = nil
        player.stop()
    }

    func setPaused(_ paused: Bool) {
        config.paused = paused
        if paused {
            stopAlert()
        } else {
            engine.setLatched(false)
            config.latched = false
        }
        persist()
    }

    func togglePause() {
        setPaused(!config.paused)
    }
}
