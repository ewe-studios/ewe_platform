#if os(iOS)
import Foundation
import XCTest

/// Exchange commands and observations with a simulator test host.
public struct TestMailbox: Sendable {
  public let address: URL
  public init(address: URL) { self.address = address }

  /// Decode the text payload of a command that supplies Base64 text.
  public static func decodeBase64Text(_ value: String) throws -> String {
    guard let data = Data(base64Encoded: value),
      let text = String(data: data, encoding: .utf8)
    else { throw URLError(.cannotDecodeContentData) }
    return text
  }

  /// Dispatch host commands until the host sends its finish command.
  @MainActor
  public func run<Value: Encodable>(
    interval: Duration,
    observe: (String) async throws -> (phase: String, value: Value)
  ) async throws {
    while true {
      let command = try await request("next")
      switch command {
      case "wait": try await Task.sleep(for: interval)
      case "finish":
        _ = try await request("finished")
        return
      default:
        let observation = try await observe(command)
        let data = try JSONEncoder().encode(observation.value)
        let encoded = data.map { String(format: "%02x", $0) }.joined()
        _ = try await request("observed-\(observation.phase)/\(encoded)")
      }
    }
  }

  private func request(_ path: String) async throws -> String {
    let (bytes, response) = try await URLSession.shared.data(from: address.appending(path: path))
    guard (response as? HTTPURLResponse)?.statusCode == 200 else { throw URLError(.badServerResponse) }
    return String(decoding: bytes, as: UTF8.self)
  }
}

/// Read a pixel from a simulator screenshot in application coordinates.
public enum ScreenColor {
  @MainActor
  public static func matches(
    screenshot: XCUIScreenshot, point: CGPoint, color: [UInt8], tolerance: UInt8 = 32
  ) throws -> Bool {
    guard color.count == 3, let image = screenshot.image.cgImage else { throw URLError(.cannotDecodeContentData) }
    let scale = screenshot.image.scale
    guard let actual = pixel(image, x: Int(floor(point.x * scale)), y: Int(floor(point.y * scale))) else {
      throw URLError(.cannotDecodeContentData)
    }
    return zip(actual, color).allSatisfy { abs(Int($0) - Int($1)) <= Int(tolerance) }
  }

  private static func pixel(_ image: CGImage, x: Int, y: Int) -> [UInt8]? {
    guard x >= 0, y >= 0, x < image.width, y < image.height,
      let cropped = image.cropping(to: CGRect(x: x, y: y, width: 1, height: 1)),
      let space = CGColorSpace(name: CGColorSpace.sRGB)
    else { return nil }
    var bytes = [UInt8](repeating: 0, count: 4)
    return bytes.withUnsafeMutableBytes { buffer -> [UInt8]? in
      guard let context = CGContext(
        data: buffer.baseAddress, width: 1, height: 1, bitsPerComponent: 8,
        bytesPerRow: 4, space: space,
        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
      else { return nil }
      context.draw(cropped, in: CGRect(x: 0, y: 0, width: 1, height: 1))
      return Array(UnsafeRawBufferPointer(buffer).prefix(3))
    }
  }

}

/// Return the first accepted observation before the deadline.
@MainActor
public func waitForObservation<Value>(
  timeout: Duration, interval: Duration, observe: () throws -> Value?
) async throws -> Value {
  let clock = ContinuousClock()
  let deadline = clock.now.advanced(by: timeout)
  while clock.now < deadline {
    if let value = try observe() { return value }
    try await clock.sleep(until: min(deadline, clock.now.advanced(by: interval)))
  }
  throw URLError(.timedOut)
}
#endif
