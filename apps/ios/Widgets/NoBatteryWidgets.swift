import AppIntents
import SwiftUI
import WidgetKit

@main
struct NoBatteryWidgetBundle: WidgetBundle {
    var body: some Widget {
        StatusWidget()
        if #available(iOS 18.0, *) {
            PauseControl()
        }
    }
}

struct StatusEntry: TimelineEntry {
    let date: Date
    let snapshot: BatterySnapshot
    let config: AppConfig
}

struct StatusProvider: TimelineProvider {
    func placeholder(in context: Context) -> StatusEntry {
        StatusEntry(
            date: Date(),
            snapshot: BatterySnapshot(percent: 80, onBattery: true, isCharging: false, present: true),
            config: AppConfig.load()
        )
    }

    func getSnapshot(in context: Context, completion: @escaping (StatusEntry) -> Void) {
        completion(current())
    }

    func getTimeline(in context: Context, completion: @escaping (Timeline<StatusEntry>) -> Void) {
        let entry = current()
        completion(Timeline(entries: [entry], policy: .after(Date().addingTimeInterval(15 * 60))))
    }

    private func current() -> StatusEntry {
        StatusEntry(date: Date(), snapshot: BatteryReader.current(), config: AppConfig.load())
    }
}

struct StatusWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "com.nobattery.status", provider: StatusProvider()) { entry in
            StatusWidgetView(entry: entry)
                .containerBackground(.fill.tertiary, for: .widget)
        }
        .configurationDisplayName("NoBattery")
        .description("Charge and the alert threshold.")
        .supportedFamilies([.systemSmall, .systemMedium, .accessoryRectangular, .accessoryInline])
    }
}

struct StatusWidgetView: View {
    @Environment(\.widgetFamily) private var family
    var entry: StatusEntry

    var body: some View {
        switch family {
        case .accessoryInline:
            Text(inline)
        case .accessoryRectangular:
            VStack(alignment: .leading, spacing: 2) {
                Text(entry.snapshot.present ? "\(entry.snapshot.percent)%" : "No battery")
                    .font(.headline.monospacedDigit())
                Text(caption)
                    .font(.caption)
            }
        case .systemMedium:
            HStack(spacing: 16) {
                percentBlock
                VStack(alignment: .leading, spacing: 6) {
                    Text(caption)
                        .font(.subheadline)
                    gauge
                }
            }
        default:
            VStack(alignment: .leading, spacing: 8) {
                percentBlock
                Text(caption)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                gauge
            }
        }
    }

    private var percentBlock: some View {
        HStack(alignment: .firstTextBaseline, spacing: 2) {
            Text(entry.snapshot.present ? "\(entry.snapshot.percent)" : "—")
                .font(.system(size: 34, weight: .semibold, design: .rounded))
                .monospacedDigit()
            if entry.snapshot.present {
                Text("%")
                    .font(.headline)
                    .foregroundStyle(.secondary)
            }
        }
    }

    private var gauge: some View {
        GeometryReader { geo in
            ZStack(alignment: .leading) {
                Capsule().fill(Color.primary.opacity(0.12))
                Capsule()
                    .fill(Color.primary.opacity(entry.config.paused ? 0.25 : 0.75))
                    .frame(width: geo.size.width * fill)
            }
        }
        .frame(height: 6)
    }

    private var fill: Double {
        entry.snapshot.present ? min(1, Double(entry.snapshot.percent) / 100) : 0
    }

    private var caption: String {
        entry.snapshot.caption(
            threshold: entry.config.thresholdPercent,
            paused: entry.config.paused,
            ignoreCharging: entry.config.ignoreWhenCharging
        )
    }

    private var inline: String {
        if !entry.snapshot.present { return "NoBattery · no battery" }
        if entry.config.paused { return "NoBattery paused · \(entry.snapshot.percent)%" }
        return "\(entry.snapshot.percent)% · alert \(entry.config.thresholdPercent)%"
    }
}

@available(iOS 18.0, *)
struct PauseControl: ControlWidget {
    var body: some ControlWidgetConfiguration {
        StaticControlConfiguration(kind: "com.nobattery.pause") {
            ControlWidgetButton(action: TogglePauseIntent()) {
                Label("Pause NoBattery", systemImage: "pause.fill")
            }
        }
        .displayName("Pause or resume NoBattery")
    }
}
