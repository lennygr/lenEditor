import SwiftUI
import UIKit
import QuartzCore

/// UIView backed by a CAMetalLayer; the Rust core draws into it with wgpu (Metal).
final class MetalPreviewUIView: UIView {
    override class var layerClass: AnyClass { CAMetalLayer.self }

    weak var engine: Engine?
    var perf: PerfMonitor?
    private var preview: OpaquePointer?
    private var link: CADisplayLink?
    private var pendingPhoto: (Data, UInt32, UInt32)?
    var continuous = false

    override func layoutSubviews() {
        super.layoutSubviews()
        contentScaleFactor = window?.screen.scale ?? UIScreen.main.scale
        let w = UInt32(max(1, bounds.width * contentScaleFactor))
        let h = UInt32(max(1, bounds.height * contentScaleFactor))
        if let p = preview {
            len_preview_resize(p, w, h)
        } else if window != nil {
            preview = len_preview_new(Unmanaged.passUnretained(self).toOpaque(), w, h)
            print(preview == nil ? "PREVIEW failed \(w)x\(h)" : "PREVIEW created \(w)x\(h)")
            if let (data, pw, ph) = pendingPhoto { upload(data, pw, ph) }
        }
        engine?.dirty = true
    }

    override func didMoveToWindow() {
        super.didMoveToWindow()
        if window != nil, link == nil {
            let l = CADisplayLink(target: self, selector: #selector(tick))
            l.preferredFrameRateRange = CAFrameRateRange(minimum: 30, maximum: 120, preferred: 120)
            l.add(to: .main, forMode: .common)
            link = l
            setNeedsLayout()
        } else if window == nil {
            link?.invalidate()
            link = nil
        }
    }

    @objc private func tick() {
        perf?.displayTick()
        guard let p = preview, let engine else { return }
        if engine.dirty || continuous {
            if len_preview_render(p, engine.session) {
                engine.dirty = false
                perf?.frameRendered()
            }
        }
    }

    func setPhoto(_ data: Data, width: UInt32, height: UInt32) {
        pendingPhoto = (data, width, height)
        if preview != nil { upload(data, width, height) }
    }

    private func upload(_ data: Data, _ w: UInt32, _ h: UInt32) {
        guard let p = preview else { return }
        _ = data.withUnsafeBytes { raw in
            len_preview_set_photo(p, raw.bindMemory(to: UInt8.self).baseAddress, data.count, w, h)
        }
        pendingPhoto = nil
        engine?.dirty = true
    }

    deinit {
        link?.invalidate()
        if let p = preview { len_preview_free(p) }
    }
}

struct PreviewView: UIViewRepresentable {
    @ObservedObject var engine: Engine
    let perf: PerfMonitor
    let photo: LoadedPhoto?
    let continuous: Bool

    func makeUIView(context: Context) -> MetalPreviewUIView {
        let v = MetalPreviewUIView()
        v.engine = engine
        v.perf = perf
        return v
    }

    func updateUIView(_ v: MetalPreviewUIView, context: Context) {
        v.continuous = continuous
        if let photo, context.coordinator.photoID != photo.id {
            context.coordinator.photoID = photo.id
            v.setPhoto(photo.rgba, width: photo.width, height: photo.height)
        }
    }

    func makeCoordinator() -> Coordinator { Coordinator() }
    final class Coordinator { var photoID: UUID? }
}
