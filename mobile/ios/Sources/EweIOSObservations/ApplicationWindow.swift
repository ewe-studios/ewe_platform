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
  fileprivate let selectionID: String
  fileprivate let windowReference: ObjectIdentifier
}

public enum ObservationError: Error {
  case emptyNames
  case duplicateNames([String])
  case unknownChangeName(String)
  case differentWindow
  case screenshotUnavailable
  case timedOut([String], application: String)
}

/// Keep a named screenshot in the test result bundle.
@MainActor
public func attachScreenshot(_ image: XCUIScreenshot, named name: String, to testCase: XCTestCase) {
  let attachment = XCTAttachment(screenshot: image)
  attachment.name = name
  attachment.lifetime = .keepAlways
  testCase.add(attachment)
}

/// Keeps one accessibility-bound window for later observations.
/// XCTest can leave the window identifier empty. The observer keeps the bound
/// element and does not select another window if that reference disappears.
@MainActor public final class ApplicationWindow {
  private let application: XCUIApplication
  private var selectedWindow: (element: XCUIElement, id: String)?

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
    guard let window = selectedWindow?.element, window.exists else { return nil }
    return window.screenshot()
  }

  /// Capture the descendant control hierarchy of the selected window.
  /// Sensitive controls redact their values before encoding.
  public func captureControlTree(scaleFactor: Double? = nil) throws -> MobileControlTreeReport {
    let target: (element: XCUIElement, id: String)
    if let selectedWindow {
      guard selectedWindow.element.exists else { throw ObservationError.differentWindow }
      target = selectedWindow
    } else if let foreground = firstForegroundWindow() {
      selectedWindow = foreground
      target = foreground
    } else {
      throw ObservationError.differentWindow
    }
    let scale = scaleFactor ?? Double(target.element.screenshot().image.scale)
    return try IOSControlTreeCapture.capture(
      window: target.element,
      windowID: target.id,
      scaleFactor: scale
    )
  }

  /// Attach a mobile control tree report in JavaScript Object Notation (JSON) to the test result.
  public func attachControlTree(
    _ tree: MobileControlTreeReport,
    named name: String,
    to testCase: XCTestCase
  ) throws {
    let attachment = XCTAttachment(
      data: try tree.encodeJSON(),
      uniformTypeIdentifier: "public.json"
    )
    attachment.name = "EweControlTree\(name)"
    attachment.lifetime = .keepAlways
    testCase.add(attachment)
  }

  /// Attach named text, screen point bounds, control tree JSON, and a screenshot of the selected window.
  /// The report uses the same identifier for each capture from this observer.
  public func attach(_ observation: WindowObservation, named name: String,
    to testCase: XCTestCase) throws {
    guard let window = selectedWindow?.element,
      observation.windowReference == ObjectIdentifier(window)
    else { throw ObservationError.differentWindow }
    guard let image = screenshot() else { throw ObservationError.screenshotUnavailable }
    let report = XCTAttachment(data: try Self.encode(observation), uniformTypeIdentifier: "public.json")
    // Keep this prefix separate from the names of the text and screen attachments.
    report.name = "EweInspection\(name)"
    report.lifetime = .keepAlways
    testCase.add(report)

    let controlTree = try IOSControlTreeCapture.capture(
      window: window,
      windowID: observation.selectionID,
      scaleFactor: Double(image.image.scale)
    )
    try attachControlTree(controlTree, named: name, to: testCase)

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
    let screenName = name == "EweRenderedText" ? "EweRenderedScreen" : "\(name)Screen"
    attachScreenshot(image, named: screenName, to: testCase)
  }

  private struct InspectionElement: Encodable {
    let text: String
    let bounds: InspectionBounds
  }

  private struct InspectionBounds: Encodable {
    let x: Double
    let y: Double
    let width: Double
    let height: Double
  }

  private struct InspectionReport: Encodable {
    let window: String
    let elements: [String: InspectionElement]
  }

  private static func encode(_ observation: WindowObservation) throws -> Data {
    let elements = observation.elements.mapValues { element in
      let frame = element.bounds
      let bounds = InspectionBounds(x: Double(frame.minX), y: Double(frame.minY),
        width: Double(frame.width), height: Double(frame.height))
      return InspectionElement(text: element.text, bounds: bounds)
    }
    let encoder = JSONEncoder()
    encoder.outputFormatting = [.sortedKeys]
    return try encoder.encode(InspectionReport(window: observation.selectionID, elements: elements))
  }

  private func firstForegroundWindow() -> (element: XCUIElement, id: String)? {
    guard application.state == .runningForeground else { return nil }
    let identifier = application.identifier
    let appName = identifier.isEmpty ? application.label : identifier
    let windows = application.windows.allElementsBoundByAccessibilityElement
    for (index, window) in windows.enumerated() {
      guard window.exists, !window.frame.isEmpty else { continue }
      return (window, "\(appName):\(index)")
    }
    return nil
  }

  private func observe(_ requested: Set<String>) -> WindowObservation? {
    guard application.state == .runningForeground else { return nil }
    if let selectedWindow {
      return observe(selectedWindow.element, requested: requested, id: selectedWindow.id)
    }
    let identifier = application.identifier
    let appName = identifier.isEmpty ? application.label : identifier
    let windows = application.windows.allElementsBoundByAccessibilityElement
    for (index, window) in windows.enumerated() {
      let id = "\(appName):\(index)"
      guard let observation = observe(window, requested: requested, id: id) else { continue }
      selectedWindow = (window, id)
      return observation
    }
    return nil
  }

  private func observe(_ window: XCUIElement, requested: Set<String>, id: String) -> WindowObservation? {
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
      windowIdentifier: identifier.isEmpty ? nil : identifier, windowBounds: windowBounds,
      selectionID: id, windowReference: ObjectIdentifier(window))
  }
}
#endif
