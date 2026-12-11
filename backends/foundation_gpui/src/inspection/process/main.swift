// Read a test window through the macOS accessibility service.
import ApplicationServices
import Foundation

struct Selector: Decodable {
    let id: String
    let role: Role
    let require_bounds: Bool

    enum Role: String, Decodable {
        case text
        case image

        var accessibilityRole: String {
            switch self {
            case .text: return kAXStaticTextRole
            case .image: return kAXImageRole
            }
        }
    }
}

struct TextChange: Decodable {
    let id: String
    let previous: String
}

struct PixelSample: Decodable {
    let x_percent: Int
    let y_percent: Int
    let colors: [[UInt8]]
    let tolerance: Int
}

struct Request: Decodable {
    let window: UInt32?
    let required: [Selector]
    let absent: [Selector]
    let text_change: TextChange?
    let capture: String?
    let pixels: [PixelSample]
    let timeout_millis: Int64
}

struct Bounds: Encodable {
    let x: Double
    let y: Double
    let width: Double
    let height: Double

    init(_ rect: CGRect) {
        x = Double(rect.minX)
        y = Double(rect.minY)
        width = Double(rect.width)
        height = Double(rect.height)
    }
}

struct NamedObservation: Encodable {
    let text: String
    let bounds: Bounds?
}

struct Observation: Encodable {
    let window: UInt32
    let elements: [String: NamedObservation]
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

func matches(_ sample: PixelSample, in image: CGImage) -> Bool {
    guard let actual = pixel(in: image, x: image.width * sample.x_percent / 100,
                             y: image.height * sample.y_percent / 100) else {
        return false
    }
    return sample.colors.contains { expected in
        zip(actual, expected).allSatisfy { abs(Int($0.0) - Int($0.1)) <= sample.tolerance }
    }
}

func read(_ request: Request, in window: WindowObservation) -> Observation? {
    for selector in request.absent {
        if window.find(id: selector.id, role: selector.role.accessibilityRole) != nil {
            return nil
        }
    }
    var elements: [String: NamedObservation] = [:]
    for selector in request.required {
        guard let element = window.find(id: selector.id, role: selector.role.accessibilityRole),
              let text = element.text else {
            return nil
        }
        let rect = element.bounds.flatMap { $0.isEmpty ? nil : Bounds($0) }
        if selector.require_bounds && rect == nil { return nil }
        elements[selector.id] = NamedObservation(text: text, bounds: rect)
    }
    if let change = request.text_change {
        guard let element = elements[change.id], element.text != change.previous else {
            return nil
        }
    }
    return Observation(window: window.id, elements: elements)
}

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data((message + "\n").utf8))
    exit(EXIT_FAILURE)
}

let args = CommandLine.arguments
guard args.count == 3, let pid = Int32(args[1]) else {
    fail("Expected a desktop process identifier and a request file")
}

do {
    let request = try JSONDecoder().decode(Request.self, from: Data(contentsOf: URL(fileURLWithPath: args[2])))
    let application = try ApplicationObservation(pid: pid)
    let observation: Observation = try await application.waitForWindow(
        id: request.window, timeout: .milliseconds(request.timeout_millis)
    ) { window in
        guard let observation = read(request, in: window) else { return nil }
        if request.capture != nil || !request.pixels.isEmpty {
            let image = try await window.capture()
            guard request.pixels.allSatisfy({ matches($0, in: image) }) else { return nil }
            if let destination = request.capture {
                try WindowObservation.writePNG(image, to: URL(fileURLWithPath: destination))
            }
        }
        return observation
    }
    FileHandle.standardOutput.write(try JSONEncoder().encode(observation))
} catch {
    fail("Cannot observe the desktop window: \(error)")
}
