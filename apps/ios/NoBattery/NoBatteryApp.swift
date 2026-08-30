import SwiftUI

@main
struct NoBatteryApp: App {
    @StateObject private var model = AppModel.shared

    var body: some Scene {
        WindowGroup {
            ZStack {
                SettingsView()
                    .environmentObject(model)
                if model.alerting {
                    AlertView()
                        .environmentObject(model)
                }
            }
        }
    }
}
