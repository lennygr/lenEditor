import SwiftUI
import PhotosUI

struct ContentView: View {
    @StateObject private var engine = Engine()
    @StateObject private var perf = PerfMonitor()
    @State private var pickerItem: PhotosPickerItem?
    @State private var photo: LoadedPhoto?
    @State private var continuous = false

    var body: some View {
        VStack(spacing: 0) {
            ZStack(alignment: .topLeading) {
                PreviewView(engine: engine, perf: perf, photo: photo, continuous: continuous)
                    .aspectRatio(photo.map { CGFloat($0.width) / CGFloat($0.height) } ?? 1.5, contentMode: .fit)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .background(Color.black)
                perfOverlay
            }
            .frame(maxHeight: .infinity)

            MiniTimeline()

            ScrollView {
                VStack(alignment: .leading, spacing: 10) {
                    ForEach(DevelopParam.allCases) { p in
                        VStack(alignment: .leading, spacing: 2) {
                            Text(p.labelKey).font(.caption).foregroundStyle(.secondary)
                            Slider(
                                value: Binding(get: { engine.value(p) }, set: { engine.set(p, $0) }),
                                in: p.range,
                                onEditingChanged: { editing in editing ? engine.beginGesture() : engine.endGesture() }
                            )
                            .onTapGesture(count: 2) { engine.set(p, 0) }
                        }
                    }
                    Toggle("perf.continuous", isOn: $continuous).font(.caption)
                }
                .padding()
            }
            .frame(height: 260)
        }
        .background(Color(white: 0.07))
        .safeAreaInset(edge: .top) { toolbar }
        .task { await autotest() }
        .onChange(of: pickerItem) { _, item in
            Task {
                guard let data = try? await item?.loadTransferable(type: Data.self) else { return }
                photo = await Task.detached { LoadedPhoto.decode(data) }.value
            }
        }
    }

    /// LEN_AUTOTEST=1 (CI on the simulator): 12 MP synthetic photo, every frame drawn,
    /// exposure and contrast moved through the command registry for 20 s, perf lines on stdout.
    private func autotest() async {
        guard ProcessInfo.processInfo.environment["LEN_AUTOTEST"] == "1" else { return }
        perf.logToConsole = true
        print("AUTOTEST start")
        photo = await Task.detached { LoadedPhoto.synthetic() }.value
        print("AUTOTEST photo loaded")
        continuous = true
        engine.beginGesture()
        for i in 0..<600 {
            let t = Float(i) / 30
            engine.set(.exposure, 1.5 * sin(t))
            engine.set(.contrast, 40 * cos(t / 2))
            try? await Task.sleep(nanoseconds: 33_000_000)
        }
        engine.endGesture()
        print("AUTOTEST done history=\(engine.historyCount)")
        fflush(stdout)
    }

    private var toolbar: some View {
        HStack(spacing: 16) {
            PhotosPicker(selection: $pickerItem, matching: .images) {
                Label("action.open-photo", systemImage: "photo.on.rectangle")
            }
            Spacer()
            Button { engine.undo() } label: { Image(systemName: "arrow.uturn.backward") }
                .disabled(!engine.canUndo)
                .accessibilityLabel(Text("action.undo"))
            Button { engine.redo() } label: { Image(systemName: "arrow.uturn.forward") }
                .accessibilityLabel(Text("action.redo"))
        }
        .padding(.horizontal)
        .padding(.vertical, 8)
        .background(Color(white: 0.1))
    }

    private var perfOverlay: some View {
        Text("\(perf.fps) fps · \(perf.memoryMB) MB (max \(perf.peakMemoryMB))")
            .font(.caption2.monospacedDigit())
            .padding(6)
            .background(.black.opacity(0.6), in: RoundedRectangle(cornerRadius: 6))
            .padding(8)
    }
}
