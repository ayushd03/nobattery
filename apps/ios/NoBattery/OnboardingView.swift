import SwiftUI
import UIKit

struct OnboardingView: View {
    var threshold: UInt8
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        NavigationStack {
            VStack(alignment: .leading, spacing: 20) {
                Text("iPhone will suspend this app. Shortcuts already wakes you when charge crosses a level — that is the alert path.")
                    .foregroundStyle(.secondary)
                VStack(alignment: .leading, spacing: 14) {
                    labeled("1", "Open Shortcuts → Automation → New")
                    labeled("2", "When Battery Level Falls Below \(threshold)%")
                    labeled("3", "Run “Start NoBattery Alert”")
                    labeled("4", "Turn off Ask Before Running")
                    labeled("5", "Optional: Charger Is Connected → Dismiss NoBattery Alert")
                }
                Text("If you change the threshold later, update the automation to match — or set the automation higher and the app will no-op until your limit.")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                Spacer()
                Button("Open Shortcuts") {
                    if let url = URL(string: "shortcuts://") {
                        UIApplication.shared.open(url)
                    }
                }
                .buttonStyle(.borderedProminent)
                .controlSize(.large)
                .frame(maxWidth: .infinity)
            }
            .padding()
            .navigationTitle("Background alerts")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done") { dismiss() }
                }
            }
        }
    }

    private func labeled(_ step: String, _ text: String) -> some View {
        HStack(alignment: .top, spacing: 12) {
            Text(step)
                .font(.headline.monospacedDigit())
                .frame(width: 22)
                .foregroundStyle(.secondary)
            Text(text)
        }
    }
}
