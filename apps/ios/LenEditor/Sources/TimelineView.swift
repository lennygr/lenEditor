import SwiftUI

/// Mini-timeline for the spike: horizontal scroll, pinch to zoom, tap to select a clip.
struct MiniTimeline: View {
    @State private var zoom: CGFloat = 1
    @State private var baseZoom: CGFloat = 1
    @State private var selected: Int?
    private let clips = 30

    var body: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 2) {
                ForEach(0..<clips, id: \.self) { i in
                    RoundedRectangle(cornerRadius: 4)
                        .fill(Color.accentColor.opacity(0.25 + 0.1 * Double(i % 4)))
                        .overlay(
                            RoundedRectangle(cornerRadius: 4)
                                .stroke(selected == i ? Color.white : .clear, lineWidth: 2)
                        )
                        .frame(width: 80 * zoom, height: 48)
                        .onTapGesture {
                            selected = i
                            UIImpactFeedbackGenerator(style: .light).impactOccurred()
                        }
                }
            }
            .padding(.horizontal, 8)
        }
        .frame(height: 64)
        .background(Color(white: 0.07))
        .gesture(
            MagnifyGesture()
                .onChanged { zoom = min(4, max(0.25, baseZoom * $0.magnification)) }
                .onEnded { _ in baseZoom = zoom }
        )
        .accessibilityLabel(Text("timeline.title"))
    }
}
