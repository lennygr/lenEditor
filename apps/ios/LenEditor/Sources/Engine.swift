import SwiftUI
import UIKit

/// Develop parameters, same order as the Rust `DevelopParam::ALL`.
enum DevelopParam: UInt32, CaseIterable, Identifiable {
    case exposure = 0, contrast, temperature, saturation
    var id: UInt32 { rawValue }
    var labelKey: LocalizedStringKey {
        switch self {
        case .exposure: "develop.exposure"
        case .contrast: "develop.contrast"
        case .temperature: "develop.temperature"
        case .saturation: "develop.saturation"
        }
    }
    var range: ClosedRange<Float> { self == .exposure ? -5...5 : -100...100 }
}

/// Owns the Rust session. Every change goes through the Rust command registry.
@MainActor
final class Engine: ObservableObject {
    let session: OpaquePointer
    @Published private(set) var values: [Float] = Array(repeating: 0, count: DevelopParam.allCases.count)
    @Published private(set) var historyCount: UInt32 = 0
    /// Set when the preview must redraw.
    var dirty = true

    init() { session = len_session_new() }
    deinit { len_session_free(session) }

    func value(_ p: DevelopParam) -> Float { values[Int(p.rawValue)] }

    func set(_ p: DevelopParam, _ v: Float) {
        if len_set_develop(session, p.rawValue, v) { refresh() }
    }

    func beginGesture() { len_begin_gesture(session) }
    func endGesture() { len_end_gesture(session); refresh() }
    func undo() { if len_undo(session) { refresh() } }
    func redo() { if len_redo(session) { refresh() } }
    var canUndo: Bool { historyCount > 0 }

    private func refresh() {
        values = DevelopParam.allCases.map { len_get_develop(session, $0.rawValue) }
        historyCount = len_history_len(session)
        dirty = true
    }
}
