#if os(iOS)
import Foundation
import EweObservationSupport
import XCTest

/// The exposed text and bounds of a named element.
public struct VisibleElement {
  public let text: String
  public let bounds: CGRect
}

/// One observation of named text in the selected application window.
public struct WindowObservation {
  public let elements: [String: VisibleElement]
  public let windowIdentifier: String?
  public let windowBounds: CGRect
}

public enum ObservationError: Error {
  case emptyNames
  case duplicateNames([String])
  case unknownChangeName(String)
  case timedOut([String], application: String)
}

/// Keeps one accessibility-bound window for later observations.
/// XCTest can leave the window identifier empty. The observer keeps the bound
/// element and does not select another window if that reference disappears.
@MainActor public final class ApplicationWindow {
  private let application: XCUIApplication
  private var selectedWindow: XCUIElement?

  public init(application: XCUIApplication) {
    self.application = application
  }

  /// Waits for all named labels within a single window.
  public func waitForText(
    named names: [String],
    changing selection: (name: String, previous: String)? = nil,
    timeout: Duration,
    interval: Duration = .milliseconds(150)
  ) async throws -> WindowObservation {
    let request = NamedTextRequest(
      names: names,
      changing: selection.map { NamedTextChange(name: $0.name, previous: $0.previous) }
    )
    do {
      try request.validate()
    } catch ObservationValidationError.emptyNames {
      throw ObservationError.emptyNames
    } catch ObservationValidationError.duplicateNames {
      throw ObservationError.duplicateNames(names)
    } catch let ObservationValidationError.unknownChangeName(name) {
      throw ObservationError.unknownChangeName(name)
    } catch {
      throw error
    }
    let requested = Set(request.names)
    let clock = ContinuousClock()
    let deadline = clock.now.advanced(by: timeout)
    repeat {
      if let observation = observe(requested) {
        guard let selection else { return observation }
        if let element = observation.elements[selection.name], element.text != selection.previous {
          return observation
        }
      }
      let now = clock.now
      guard now < deadline else { break }
      try await clock.sleep(until: min(deadline, now.advanced(by: interval)))
    } while true
    throw ObservationError.timedOut(names, application: application.debugDescription)
  }

  /// Captures the selected window independently of a text observation.
  public func screenshot() -> XCUIScreenshot? {
    guard let selectedWindow, selectedWindow.exists else { return nil }
    return selectedWindow.screenshot()
  }

  /// Attach named text and a screenshot of the selected application window.
  public func attach(_ observation: WindowObservation, named name: String,
    to testCase: XCTestCase) throws {
    let keys = observation.elements.keys.sorted()
    let values: String
    if keys.count == 1, let element = observation.elements[keys[0]] {
      values = element.text
    } else {
      values = keys.compactMap { key in
        observation.elements[key].map { "\(key): \($0.text)" }
      }.joined(separator: "\n")
    }
    let attachment = XCTAttachment(string: values)
    attachment.name = name
    attachment.lifetime = .keepAlways
    testCase.add(attachment)
    let image = try XCTUnwrap(screenshot(), "The selected window screenshot is unavailable")
    let screen = XCTAttachment(screenshot: image)
    screen.name = name == "EweRenderedText" ? "EweRenderedScreen" : "\(name)Screen"
    screen.lifetime = .keepAlways
    testCase.add(screen)
  }

  private func observe(_ requested: Set<String>) -> WindowObservation? {
    guard application.state == .runningForeground else { return nil }
    let windows = selectedWindow.map { [$0] } ?? application.windows.allElementsBoundByAccessibilityElement
    for window in windows {
      guard let observation = observe(window, requested: requested) else { continue }
      selectedWindow = window
      return observation
    }
    return nil
  }

  private func observe(_ window: XCUIElement, requested: Set<String>) -> WindowObservation? {
    guard window.exists else { return nil }
    let windowBounds = window.frame
    guard !windowBounds.isEmpty else { return nil }
    var elements: [String: VisibleElement] = [:]
    for element in window.staticTexts.allElementsBoundByAccessibilityElement {
      guard element.exists else { continue }
      let name = element.identifier
      guard requested.contains(name), element.isHittable else { continue }
      let bounds = element.frame
      guard !bounds.isEmpty, windowBounds.intersects(bounds) else { continue }
      guard elements[name] == nil else { return nil }
      elements[name] = VisibleElement(text: element.label, bounds: bounds)
    }
    guard elements.count == requested.count, window.exists else { return nil }
    let identifier = window.identifier
    return WindowObservation(elements: elements,
      windowIdentifier: identifier.isEmpty ? nil : identifier, windowBounds: windowBounds)
  }
}
#endif
