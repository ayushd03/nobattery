import SwiftUI

struct SettingsView: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.scenePhase) private var scenePhase
    @State private var showOnboarding = false
    private let preview = AlarmPlayer()

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    BatteryHero(
                        snapshot: model.snapshot,
                        threshold: model.config.thresholdPercent,
                        paused: model.config.paused,
                        ignoreCharging: model.config.ignoreWhenCharging,
                        alerting: model.alerting
                    )
                    if model.config.paused {
                        Button("Resume alerts") {
                            model.setPaused(false)
                        }
                    } else if model.alerting {
                        Button("Dismiss alert", role: .destructive) {
                            model.stopAlert()
                        }
                    }
                }

                Section("Alert when below") {
                    Picker("Level", selection: $model.config.thresholdPercent) {
                        ForEach(thresholds, id: \.self) { pct in
                            Text("\(pct)%").tag(pct)
                        }
                    }
                    .pickerStyle(.segmented)
                    .onChange(of: model.config.thresholdPercent) { _, _ in
                        model.persist()
                    }
                    Toggle("Ignore when charging", isOn: $model.config.ignoreWhenCharging)
                        .onChange(of: model.config.ignoreWhenCharging) { _, _ in
                            model.persist()
                        }
                    Picker("Recover above", selection: $model.config.hysteresisPercent) {
                        ForEach(hysteresis, id: \.self) { pct in
                            Text("+\(pct)%").tag(pct)
                        }
                    }
                    .onChange(of: model.config.hysteresisPercent) { _, _ in
                        model.persist()
                    }
                }

                Section("How it warns you") {
                    Toggle("Sound", isOn: $model.config.sound)
                        .onChange(of: model.config.sound) { _, _ in model.persist() }
                    Picker("Alarm", selection: $model.config.soundName) {
                        ForEach(Sounds.all, id: \.id) { opt in
                            Text(opt.label).tag(opt.id)
                        }
                    }
                    .onChange(of: model.config.soundName) { _, name in
                        model.config.sound = true
                        model.persist()
                        preview.pulse(name: name)
                    }
                    Toggle("Flash the screen", isOn: $model.config.flash)
                        .onChange(of: model.config.flash) { _, _ in model.persist() }
                    Picker("Stop after", selection: $model.config.flashDurationSecs) {
                        ForEach(durationChoices, id: \.secs) { preset in
                            Text(preset.label).tag(preset.secs)
                        }
                    }
                    .onChange(of: model.config.flashDurationSecs) { _, _ in
                        model.persist()
                    }
                }

                Section {
                    Button(model.alerting ? "Test again" : "Test alert") {
                        model.startAlert(test: true)
                    }
                    Toggle("Pause alerts", isOn: $model.config.paused)
                        .onChange(of: model.config.paused) { _, paused in
                            model.setPaused(paused)
                        }
                }

                Section {
                    Button("Set up background alerts") { showOnboarding = true }
                    Text("iPhone will not let this app wait in the background. A Shortcuts automation is the event-driven path: iOS already watches the pack, and NoBattery only runs when that fires.")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                } header: {
                    Text("On this iPhone")
                }
            }
            .navigationTitle("NoBattery")
            .sheet(isPresented: $showOnboarding) {
                OnboardingView(threshold: model.config.thresholdPercent)
            }
            .onAppear {
                model.reloadFromStore()
                if !model.config.sawOnboarding {
                    showOnboarding = true
                    model.config.sawOnboarding = true
                    model.config.save()
                }
            }
            .onChange(of: scenePhase) { _, phase in
                if phase == .active {
                    model.reloadFromStore()
                }
            }
        }
    }

    private var durationChoices: [DurationPreset] {
        var presets = durationPresets
        if !presets.contains(where: { $0.secs == model.config.flashDurationSecs }) {
            presets.append(
                DurationPreset(
                    secs: model.config.flashDurationSecs,
                    label: durationLabel(model.config.flashDurationSecs)
                )
            )
            presets.sort { $0.secs < $1.secs }
        }
        return presets
    }
}

private struct BatteryHero: View {
    var snapshot: BatterySnapshot
    var threshold: UInt8
    var paused: Bool
    var ignoreCharging: Bool
    var alerting: Bool

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack(alignment: .firstTextBaseline, spacing: 4) {
                Text(snapshot.present ? "\(snapshot.percent)" : "—")
                    .font(.system(size: 56, weight: .semibold, design: .rounded))
                    .monospacedDigit()
                if snapshot.present {
                    Text("%")
                        .font(.title2.weight(.semibold))
                        .foregroundStyle(.secondary)
                }
                Spacer()
                BatteryGlyph(
                    fill: snapshot.present ? Double(snapshot.percent) / 100 : 0,
                    paused: paused
                )
            }
            Text(headline)
                .font(.subheadline)
                .foregroundStyle(paused || alerting ? Color.primary : Color.secondary)
            if paused {
                Text("You will not be warned when charge drops.")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }
        }
        .padding(.vertical, 4)
        .accessibilityElement(children: .combine)
    }

    private var headline: String {
        if alerting {
            return "Plug in — tap the flash to dismiss"
        }
        return snapshot.caption(
            threshold: threshold,
            paused: paused,
            ignoreCharging: ignoreCharging
        )
    }
}

struct BatteryGlyph: View {
    var fill: Double
    var paused: Bool

    var body: some View {
        HStack(spacing: 2) {
            GeometryReader { geo in
                let inset = geo.size.height * 0.18
                ZStack(alignment: .leading) {
                    RoundedRectangle(cornerRadius: 4, style: .continuous)
                        .strokeBorder(Color.primary.opacity(paused ? 0.35 : 0.85), lineWidth: 2)
                    RoundedRectangle(cornerRadius: 2, style: .continuous)
                        .fill(Color.primary.opacity(paused ? 0.25 : 0.8))
                        .padding(inset)
                        .frame(width: max(inset * 2, geo.size.width * fill.clamped))
                }
            }
            .frame(width: 44, height: 22)
            RoundedRectangle(cornerRadius: 1)
                .fill(Color.primary.opacity(paused ? 0.35 : 0.85))
                .frame(width: 3, height: 10)
        }
        .accessibilityHidden(true)
    }
}

private extension Double {
    var clamped: Double { min(1, max(0, self)) }
}
