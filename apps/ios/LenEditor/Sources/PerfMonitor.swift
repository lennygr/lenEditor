import Foundation
import Darwin
import QuartzCore

/// Spike measurements shown on screen: rendered frames per second and memory footprint.
@MainActor
final class PerfMonitor: ObservableObject {
    @Published private(set) var fps: Int = 0
    @Published private(set) var memoryMB: Int = 0
    @Published private(set) var peakMemoryMB: Int = 0
    private var frames = 0
    /// Automated runs (LEN_AUTOTEST=1) print one line per second for CI.
    var logToConsole = false
    private var windowStart = CACurrentMediaTime()

    func frameRendered() { frames += 1 }

    func displayTick() {
        let now = CACurrentMediaTime()
        guard now - windowStart >= 1 else { return }
        fps = Int(Double(frames) / (now - windowStart) + 0.5)
        frames = 0
        windowStart = now
        memoryMB = Self.footprintMB()
        peakMemoryMB = max(peakMemoryMB, memoryMB)
        if logToConsole {
            print("PERF fps=\(fps) mem_mb=\(memoryMB) peak_mb=\(peakMemoryMB)")
            fflush(stdout)
        }
    }

    static func footprintMB() -> Int {
        var info = task_vm_info_data_t()
        var count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<natural_t>.size)
        let kr = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
                task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count)
            }
        }
        return kr == KERN_SUCCESS ? Int(info.phys_footprint / 1_048_576) : 0
    }
}
