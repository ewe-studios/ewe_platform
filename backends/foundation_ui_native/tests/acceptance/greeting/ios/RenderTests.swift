import Foundation
import XCTest

/// Drive the greeting form in the simulator and report each observation.
final class RenderTests: XCTestCase {
  private struct Observation: Codable {
    let value: String
    let fieldBottom: Double
    let buttonTop: Double
    let border: String
    let greeting: String?
  }

  @MainActor
  func testGreeting() async throws {
    let environment = ProcessInfo.processInfo.environment
    let mailboxValue = try XCTUnwrap(
      environment["EWE_GREETING_MAILBOX"],
      "The greeting UI test needs the EWE_GREETING_MAILBOX value")
    let mailbox = try XCTUnwrap(
      URL(string: mailboxValue),
      "The greeting UI test needs a valid EWE_GREETING_MAILBOX URL")
    let server = try XCTUnwrap(
      environment["EWE_GREETING_ENDPOINT"],
      "The greeting UI test needs the EWE_GREETING_ENDPOINT value")
    let app = XCUIApplication()
    app.launchEnvironment["EWE_GREETING_SERVER"] = server
    app.launch()
    try await waitForForm(app)
    while true {
      let command = try await request("next", mailbox: mailbox)
      switch command {
      case "wait":
        try await Task.sleep(for: .milliseconds(100))
      case "open":
        capture(app, phase: "open")
        try await publish(try observe(app), phase: "open", mailbox: mailbox)
      case "submit-empty":
        try submit(app)
        try await publish(
          try await waitForBorder(app, .error), phase: "empty", mailbox: mailbox)
      case let value where value.hasPrefix("enter:"):
        let text = try decode(String(value.dropFirst("enter:".count)))
        try enter(app, text)
        try await publish(
          try await waitForValue(app, text), phase: "value", mailbox: mailbox)
      case "submit-value":
        try submit(app)
        try await publish(
          try await waitForGreeting(app), phase: "greeting", mailbox: mailbox)
      case "finish":
        _ = try await request("finished", mailbox: mailbox)
        return
      default:
        throw URLError(.badServerResponse)
      }
    }
  }

  private enum Border: String {
    case neutral
    case error
  }

  @MainActor
  private func waitForForm(_ app: XCUIApplication) async throws {
    let deadline = Date().addingTimeInterval(30)
    while Date() < deadline {
      if app.state == .runningForeground,
        app.textFields["name-input"].exists,
        app.buttons["submit-button"].exists
      {
        return
      }
      try await Task.sleep(for: .milliseconds(150))
    }
    throw URLError(.timedOut)
  }

  @MainActor
  private func submit(_ app: XCUIApplication) throws {
    let button = app.buttons["submit-button"]
    guard button.waitForExistence(timeout: 10) else { throw URLError(.timedOut) }
    button.tap()
  }

  @MainActor
  private func enter(_ app: XCUIApplication, _ text: String) throws {
    let field = app.textFields["name-input"]
    guard field.waitForExistence(timeout: 10) else { throw URLError(.timedOut) }
    field.tap()
    field.typeText(text)
  }

  @MainActor
  private func waitForBorder(_ app: XCUIApplication, _ expected: Border) async throws
    -> Observation
  {
    let deadline = Date().addingTimeInterval(15)
    while Date() < deadline {
      let observation = try observe(app)
      if observation.border == expected.rawValue { return observation }
      try await Task.sleep(for: .milliseconds(100))
    }
    let observation = try observe(app)
    throw NSError(
      domain: "Greeting", code: 1,
      userInfo: [
        NSLocalizedDescriptionKey:
          "The field border is \(observation.border), not \(expected.rawValue)"
      ])
  }

  @MainActor
  private func waitForValue(_ app: XCUIApplication, _ value: String) async throws
    -> Observation
  {
    let deadline = Date().addingTimeInterval(15)
    while Date() < deadline {
      let observation = try observe(app)
      if observation.value == value, observation.border == Border.neutral.rawValue {
        return observation
      }
      try await Task.sleep(for: .milliseconds(100))
    }
    throw NSError(
      domain: "Greeting", code: 2,
      userInfo: [NSLocalizedDescriptionKey: "The field did not show the entered value"])
  }

  @MainActor
  private func waitForGreeting(_ app: XCUIApplication) async throws -> Observation {
    let deadline = Date().addingTimeInterval(15)
    while Date() < deadline {
      let observation = try observe(app)
      if let greeting = observation.greeting, greeting.hasPrefix("hello stranger, ") {
        return observation
      }
      try await Task.sleep(for: .milliseconds(100))
    }
    throw NSError(
      domain: "Greeting", code: 3,
      userInfo: [NSLocalizedDescriptionKey: "The greeting modal did not open"])
  }

  @MainActor
  private func observe(_ app: XCUIApplication) throws -> Observation {
    let field = app.textFields["name-input"]
    let button = app.buttons["submit-button"]
    guard field.exists, button.exists else { throw URLError(.timedOut) }
    let fieldFrame = field.frame
    let buttonFrame = button.frame
    let value = (field.value as? String) ?? ""
    let greetingText = app.staticTexts["greeting-text"]
    let greeting = greetingText.exists && !greetingText.label.isEmpty ? greetingText.label : nil
    return Observation(
      value: value,
      fieldBottom: Double(fieldFrame.maxY),
      buttonTop: Double(buttonFrame.minY),
      border: try border(app, fieldFrame).rawValue,
      greeting: greeting)
  }

  @MainActor
  private func border(_ app: XCUIApplication, _ frame: CGRect) throws -> Border {
    let screenshot = app.screenshot()
    guard let image = screenshot.image.cgImage else { throw URLError(.unknown) }
    let scale = screenshot.image.scale
    let x = Int(((frame.minX + 1) * scale).rounded(.down))
    let y = Int((frame.midY * scale).rounded(.down))
    guard let color = pixel(image, x: x, y: y) else { throw URLError(.unknown) }
    return near(color, [186, 26, 26], tolerance: 32) ? .error : .neutral
  }

  private func pixel(_ image: CGImage, x: Int, y: Int) -> [UInt8]? {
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

  private func near(_ actual: [UInt8], _ expected: [UInt8], tolerance: Int) -> Bool {
    zip(actual, expected).allSatisfy { abs(Int($0) - Int($1)) <= tolerance }
  }

  @MainActor
  private func capture(_ app: XCUIApplication, phase: String) {
    let attachment = XCTAttachment(screenshot: app.screenshot())
    attachment.name = "EweGreeting\(phase)"
    attachment.lifetime = .keepAlways
    add(attachment)
  }

  private func publish(_ observation: Observation, phase: String, mailbox: URL) async throws {
    let data = try JSONEncoder().encode(observation)
    _ = try await request("observed-\(phase)/\(hex(data))", mailbox: mailbox)
  }

  private func hex(_ data: Data) -> String {
    data.map { String(format: "%02x", $0) }.joined()
  }

  private func decode(_ value: String) throws -> String {
    guard let data = Data(base64Encoded: value),
      let text = String(data: data, encoding: .utf8)
    else { throw URLError(.cannotDecodeContentData) }
    return text
  }

  private func request(_ path: String, mailbox: URL) async throws -> String {
    let url = mailbox.appending(path: path)
    let (bytes, response) = try await URLSession.shared.data(from: url)
    guard (response as? HTTPURLResponse)?.statusCode == 200 else {
      throw URLError(.badServerResponse)
    }
    return String(decoding: bytes, as: UTF8.self)
  }
}
