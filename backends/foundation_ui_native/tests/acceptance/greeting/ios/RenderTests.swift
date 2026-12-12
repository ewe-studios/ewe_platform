import EweIOSObservations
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
    try await TestMailbox(address: mailbox).run(interval: .milliseconds(100)) { command in
      switch command {
      case "open":
        self.capture(app, phase: "open")
        return ("open", try self.observe(app))
      case "submit-empty":
        try self.submit(app)
        return ("empty", try await self.waitFor(app) { $0.border == Border.error.rawValue })
      case let value where value.hasPrefix("enter:"):
        let text = try self.decode(String(value.dropFirst("enter:".count)))
        try self.enter(app, text)
        return ("value", try await self.waitFor(app) { $0.value == text && $0.border == Border.neutral.rawValue })
      case "submit-value":
        try self.submit(app)
        return ("greeting", try await self.waitFor(app) { $0.greeting?.isEmpty == false })
      default: throw URLError(.badServerResponse)
      }
    }
  }

  private enum Border: String {
    case neutral
    case error
  }

  @MainActor
  private func waitForForm(_ app: XCUIApplication) async throws {
    let _: Bool = try await waitForObservation(timeout: .seconds(30), interval: .milliseconds(150)) {
      app.state == .runningForeground && app.textFields["name-input"].exists
        && app.buttons["submit-button"].exists ? true : nil
    }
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
  private func waitFor(_ app: XCUIApplication, accept: (Observation) -> Bool) async throws -> Observation {
    try await waitForObservation(timeout: .seconds(15), interval: .milliseconds(100)) {
      let observation = try observe(app)
      return accept(observation) ? observation : nil
    }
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
    let point = CGPoint(x: frame.minX + 1, y: frame.midY)
    return try ScreenColor.matches(screenshot: app.screenshot(), point: point, color: [186, 26, 26]) ? .error : .neutral
  }

  @MainActor
  private func capture(_ app: XCUIApplication, phase: String) {
    let attachment = XCTAttachment(screenshot: app.screenshot())
    attachment.name = "EweGreeting\(phase)"
    attachment.lifetime = .keepAlways
    add(attachment)
  }

  private func decode(_ value: String) throws -> String {
    guard let data = Data(base64Encoded: value),
      let text = String(data: data, encoding: .utf8)
    else { throw URLError(.cannotDecodeContentData) }
    return text
  }

}
