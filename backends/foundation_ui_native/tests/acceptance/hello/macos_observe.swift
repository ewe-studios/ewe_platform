// Read the test window through the macOS accessibility service.
import ApplicationServices
import EweMacOSObservations
import Foundation

struct Observation: Encodable {
    let text: String
    let window: UInt32
    var local_text: String? = nil
    var local_top: Double? = nil
    var server_top: Double? = nil
}

func pixel(in image: CGImage, x: Int, y: Int) -> [UInt8]? {
    guard let cropped = image.cropping(to: CGRect(x: x, y: y, width: 1, height: 1)),
          let space = CGColorSpace(name: CGColorSpace.sRGB) else {
        return nil
    }
    var bytes = [UInt8](repeating: 0, count: 4)
    return bytes.withUnsafeMutableBytes { buffer in
        guard let context = CGContext(data: buffer.baseAddress, width: 1, height: 1,
                                      bitsPerComponent: 8, bytesPerRow: 4, space: space,
                                      bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else {
            return nil
        }
        context.draw(cropped, in: CGRect(x: 0, y: 0, width: 1, height: 1))
        return Array(UnsafeRawBufferPointer(buffer).prefix(3))
    }
}

func hasApplicationSplash(_ image: CGImage) -> Bool {
    guard let artwork = pixel(in: image, x: image.width / 2, y: image.height / 2),
          let background = pixel(in: image, x: image.width / 10, y: image.height / 2) else {
        return false
    }
    func matches(_ color: [UInt8], _ expected: [UInt8]) -> Bool {
        zip(color, expected).allSatisfy { abs(Int($0.0) - Int($0.1)) <= 24 }
    }
    return matches(artwork, [241, 97, 43])
        && (matches(background, [33, 198, 149]) || matches(background, [35, 62, 124]))
}

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data((message + "\n").utf8))
    exit(EXIT_FAILURE)
}

var args = Array(CommandLine.arguments.dropFirst())
guard let process = args.first, let pid = Int32(process) else {
    fail("Expected the Foundation desktop process identifier")
}
args.removeFirst()
let selectedWindow: UInt32?
if args.first == "--window-id" {
    guard args.count >= 2, let id = UInt32(args[1]) else { fail("Expected a window identifier") }
    selectedWindow = id
    args.removeFirst(2)
} else {
    selectedWindow = nil
}
let mode = args.first ?? ""
let previous: String?
let destination: String?
switch mode {
case "--update":
    guard args.count >= 2 else {
        fail("Expected the text shown before the server update")
    }
    previous = args[1]
    destination = args.count == 3 ? args[2] : nil
case "--splash", "--combined":
    previous = nil
    destination = args.count == 2 ? args[1] : nil
default:
    previous = nil
    destination = args.count == 1 ? args[0] : nil
}

func visibleObservation(in window: WindowObservation) -> Observation? {
    if mode == "--splash" {
        guard let splash = window.find(id: "foundation-splash", role: kAXImageRole),
              let text = splash.text,
              window.find(id: "shared-hello", role: kAXStaticTextRole) == nil,
              window.find(id: "local-hello", role: kAXStaticTextRole) == nil else {
            return nil
        }
        return Observation(text: text, window: window.id)
    }
    let remote = window.find(id: "shared-hello", role: kAXStaticTextRole)
    let local = window.find(id: "local-hello", role: kAXStaticTextRole)
    guard let remote, let text = remote.text, text != previous else {
        return nil
    }
    if mode == "--combined" || mode == "--update" {
        guard let local, let localText = local.text,
              let localTop = local.bounds?.minY, let serverTop = remote.bounds?.minY else {
            return nil
        }
        return Observation(text: text, window: window.id, local_text: localText, local_top: Double(localTop), server_top: Double(serverTop))
    }
    return Observation(text: text, window: window.id)
}

do {
    let application = try ApplicationObservation(pid: pid)
    let observation: Observation = try await application.waitForWindow(id: selectedWindow, timeout: .seconds(8)) { window in
        guard let observation = visibleObservation(in: window) else { return nil }
        if mode == "--splash" || destination != nil {
            let image = try await window.capture()
            if mode == "--splash" && !hasApplicationSplash(image) { return nil }
            if let destination {
                try WindowObservation.writePNG(image, to: URL(fileURLWithPath: destination))
            }
        }
        return observation
    }
    FileHandle.standardOutput.write(try JSONEncoder().encode(observation))
} catch {
    fail("Cannot observe the Hello view for \(mode): \(error)")
}
