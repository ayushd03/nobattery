import UIKit

enum BatteryReader {
    static func enable() {
        UIDevice.current.isBatteryMonitoringEnabled = true
    }

    static func current() -> BatterySnapshot {
        enable()
        let device = UIDevice.current
        let level = device.batteryLevel
        let present = level >= 0
        let percent: UInt8 = present ? UInt8(clamping: Int((level * 100).rounded())) : 0
        let state = device.batteryState
        let isCharging = state == .charging || state == .full
        let onBattery = present && state == .unplugged
        return BatterySnapshot(
            percent: percent,
            onBattery: onBattery,
            isCharging: isCharging,
            present: present
        )
    }
}
