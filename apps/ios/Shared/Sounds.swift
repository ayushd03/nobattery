import Foundation

struct SoundOption: Equatable {
    let id: String
    let label: String
}

enum Sounds {
    static let all: [SoundOption] = [
        SoundOption(id: "siren", label: "Siren"),
        SoundOption(id: "two-tone", label: "Two-tone"),
        SoundOption(id: "klaxon", label: "Klaxon"),
        SoundOption(id: "whoop", label: "Whoop"),
        SoundOption(id: "pulse", label: "Pulse"),
        SoundOption(id: "horn", label: "Horn"),
        SoundOption(id: "beacon", label: "Beacon"),
        SoundOption(id: "sweep", label: "Sweep"),
    ]

    static func defaultId() -> String { all[0].id }

    static func resolve(_ name: String) -> SoundOption {
        all.first {
            $0.id.compare(name, options: .caseInsensitive) == .orderedSame
                || $0.label.compare(name, options: .caseInsensitive) == .orderedSame
        } ?? all[0]
    }
}

let thresholds: [UInt8] = [5, 10, 15, 20, 25, 30]
let hysteresis: [UInt8] = [1, 2, 3, 5]

struct DurationPreset: Equatable {
    let secs: UInt64
    let label: String
}

let durationPresets: [DurationPreset] = [
    DurationPreset(secs: 0, label: "Until dismissed"),
    DurationPreset(secs: 30, label: "30 seconds"),
    DurationPreset(secs: 120, label: "2 minutes"),
    DurationPreset(secs: 300, label: "5 minutes"),
]

func durationLabel(_ secs: UInt64) -> String {
    durationPresets.first { $0.secs == secs }?.label ?? "\(secs) seconds"
}
