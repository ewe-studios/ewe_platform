#if os(iOS)
import Foundation
import XCTest

/// One observation of a named field, button, and optional result.
public struct FormObservation {
  public let value: String
  public let fieldBottom: Double
  public let buttonTop: Double
  public let borderMatches: Bool?
  public let result: String?
}

/// Observe and drive a named field and button in a simulator application.
@MainActor public struct ApplicationForm {
  private let application: XCUIApplication
  private let field: String
  private let button: String
  private let result: String?
  private let borderColor: [UInt8]?

  public init(
    application: XCUIApplication, field: String, button: String,
    result: String? = nil, borderColor: [UInt8]? = nil
  ) {
    self.application = application
    self.field = field
    self.button = button
    self.result = result
    self.borderColor = borderColor
  }

  /// Wait for the running application to show both controls.
  public func waitUntilReady(timeout: Duration, interval: Duration) async throws {
    let _: Bool = try await waitForObservation(timeout: timeout, interval: interval) {
      application.state == .runningForeground && textField.exists && submitButton.exists
        ? true : nil
    }
  }

  /// Wait for the button and tap it once.
  public func pressSubmit(timeout: TimeInterval) throws {
    let button = submitButton
    guard button.waitForExistence(timeout: timeout) else { throw URLError(.timedOut) }
    button.tap()
  }

  /// Wait for the field, give it focus, and type the supplied text.
  public func enter(_ text: String, timeout: TimeInterval) throws {
    let field = textField
    guard field.waitForExistence(timeout: timeout) else { throw URLError(.timedOut) }
    field.tap()
    field.typeText(text)
  }

  /// Read the current form and sample its left border if a color was supplied.
  public func observe() throws -> FormObservation {
    let field = textField
    let button = submitButton
    guard field.exists, button.exists else { throw URLError(.timedOut) }
    let fieldFrame = field.frame
    let buttonFrame = button.frame
    let value = (field.value as? String) ?? ""
    let result = result.flatMap { name -> String? in
      let label = application.staticTexts[name]
      return label.exists && !label.label.isEmpty ? label.label : nil
    }
    let borderMatches = try borderColor.map { color in
      try ScreenColor.matches(
        screenshot: application.screenshot(),
        point: CGPoint(x: fieldFrame.minX + 1, y: fieldFrame.midY),
        color: color)
    }
    return FormObservation(
      value: value, fieldBottom: Double(fieldFrame.maxY), buttonTop: Double(buttonFrame.minY),
      borderMatches: borderMatches, result: result)
  }

  /// Wait until the caller accepts the observed form.
  public func waitFor(
    timeout: Duration, interval: Duration, accept: (FormObservation) -> Bool
  ) async throws -> FormObservation {
    try await waitForObservation(timeout: timeout, interval: interval) {
      let observation = try observe()
      return accept(observation) ? observation : nil
    }
  }

  private var textField: XCUIElement { application.textFields[field] }
  private var submitButton: XCUIElement { application.buttons[button] }
}
#endif
