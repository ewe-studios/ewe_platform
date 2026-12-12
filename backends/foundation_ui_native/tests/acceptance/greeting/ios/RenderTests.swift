import EweIOSObservations
import Foundation
import XCTest

/// Drive the greeting form in the simulator and report each observation.
final class RenderTests: XCTestCase {
  private struct Observation: Encodable {
    let value: String
    let fieldBottom: Double
    let buttonTop: Double
    let border: String
    let greeting: String?

    init(_ form: FormObservation) {
      value = form.value
      fieldBottom = form.fieldBottom
      buttonTop = form.buttonTop
      border = form.borderMatches == true ? "error" : "neutral"
      greeting = form.result
    }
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
    let form = ApplicationForm(
      application: app, field: "name-input", button: "submit-button", result: "greeting-text",
      borderColor: [186, 26, 26])
    try await form.waitUntilReady(timeout: .seconds(30), interval: .milliseconds(150))
    let timeout = Duration.seconds(15)
    let interval = Duration.milliseconds(100)
    try await TestMailbox(address: mailbox).run(interval: .milliseconds(100)) { command in
      switch command {
      case "open":
        attachScreenshot(app.screenshot(), named: "EweGreetingopen", to: self)
        return ("open", try Observation(form.observe()))
      case "submit-empty":
        try form.pressSubmit(timeout: 10)
        let observed = try await form.waitFor(timeout: timeout, interval: interval) {
          $0.borderMatches == true
        }
        return ("empty", Observation(observed))
      case let value where value.hasPrefix("enter:"):
        let text = try TestMailbox.decodeBase64Text(String(value.dropFirst("enter:".count)))
        try form.enter(text, timeout: 10)
        let observed = try await form.waitFor(timeout: timeout, interval: interval) {
          $0.value == text && $0.borderMatches == false
        }
        return ("value", Observation(observed))
      case "submit-value":
        try form.pressSubmit(timeout: 10)
        let observed = try await form.waitFor(timeout: timeout, interval: interval) {
          $0.result?.isEmpty == false
        }
        return ("greeting", Observation(observed))
      default: throw URLError(.badServerResponse)
      }
    }
  }
}
