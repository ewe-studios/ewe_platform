import CoreGraphics
import Foundation

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data("\(message)\n".utf8))
    exit(1)
}

guard CommandLine.arguments.count == 2,
      let pid = Int(CommandLine.arguments[1]),
      pid > 0 else {
    fail("Supply the review process identifier.")
}
let options: CGWindowListOption = [.optionOnScreenOnly, .excludeDesktopElements]
guard let windows = CGWindowListCopyWindowInfo(options, 0) as? [[String: Any]] else {
    fail("Read the on-screen window list.")
}
let owned = windows.filter {
    guard ($0[kCGWindowOwnerPID as String] as? Int) == pid,
          ($0[kCGWindowAlpha as String] as? Double ?? 0) > 0,
          let bounds = $0[kCGWindowBounds as String] as? [String: Any],
          let width = bounds["Width"] as? CGFloat,
          let height = bounds["Height"] as? CGFloat else {
        return false
    }
    return width > 0 && height > 0
}
guard owned.count == 1,
      let window = owned.first,
      let id = window[kCGWindowNumber as String] as? Int,
      let bounds = window[kCGWindowBounds as String] as? [String: Any] else {
    fail("Expected one visible review window for process \(pid).")
}
let evidence: [String: Any] = ["pid": pid, "window": id, "bounds": bounds]
do {
    let bytes = try JSONSerialization.data(withJSONObject: evidence, options: [.sortedKeys])
    FileHandle.standardOutput.write(bytes)
    FileHandle.standardOutput.write(Data("\n".utf8))
} catch {
    fail("Write window evidence: \(error)")
}
