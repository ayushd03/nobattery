import SwiftUI

/// Same grey veil as the desktop overlay: `#C4C4C4` at 42% over whatever is behind.
struct AlertView: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        ZStack {
            Color.clear
                .ignoresSafeArea()
                .contentShape(Rectangle())
                .onTapGesture {
                    model.stopAlert()
                }
            Color(red: 196 / 255, green: 196 / 255, blue: 196 / 255)
                .opacity(model.flashOn && model.config.flash ? 0.42 : 0)
                .ignoresSafeArea()
                .allowsHitTesting(false)
                .animation(nil, value: model.flashOn)
            VStack(spacing: 12) {
                Text(model.snapshot.present ? "\(model.snapshot.percent)%" : "Low battery")
                    .font(.system(size: 64, weight: .semibold, design: .rounded))
                    .monospacedDigit()
                    .foregroundStyle(.black.opacity(0.82))
                Text("Plug in")
                    .font(.title3.weight(.medium))
                    .foregroundStyle(.black.opacity(0.7))
                Text("Tap to dismiss")
                    .font(.subheadline)
                    .padding(.horizontal, 16)
                    .padding(.vertical, 8)
                    .background(.black.opacity(0.55))
                    .foregroundStyle(.white)
                    .clipShape(RoundedRectangle(cornerRadius: 8))
                    .padding(.top, 8)
            }
            .allowsHitTesting(false)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .persistentSystemOverlays(.hidden)
    }
}
