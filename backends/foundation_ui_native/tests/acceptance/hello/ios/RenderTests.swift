import EweIOSObservations
import Foundation
import XCTest

final class RenderTests: XCTestCase {
  private let mailbox = URL(string: "__HELLO_MAILBOX__")!
  private let server = "__HELLO_ENDPOINT__"

  private struct Greetings: Codable {
    let localText: String
    let serverText: String
    let localTop: Double
    let serverTop: Double
    let windowIdentifier: String?
    let windowBounds: [Double]
  }

  @MainActor
  func testObserveRenderedText() async throws {
    let app = XCUIApplication()
    app.launch()
    let window = ApplicationWindow(application: app)
    let observation = try await window.waitForText(named: ["shared-hello"], timeout: .seconds(10))
    let text = try XCTUnwrap(observation.elements["shared-hello"]).text

    let renderedText = XCTAttachment(string: text)
    renderedText.name = "EweRenderedText"
    renderedText.lifetime = .keepAlways
    add(renderedText)

    let image = XCTAttachment(screenshot: try XCTUnwrap(window.screenshot()))
    image.name = "EweRenderedScreen"
    image.lifetime = .keepAlways
    add(image)
  }

  @MainActor
  func testReceiveServerUpdate() async throws {
    let app = XCUIApplication()
    app.launchEnvironment["EWE_HELLO_SERVER"] = server
    app.launch()
    let window = ApplicationWindow(application: app)
    let names = ["local-hello", "shared-hello"]
    let initial = try await window.waitForText(named: names, timeout: .seconds(20))
    let greetings = try readGreetings(initial)
    try await publish(greetings, phase: "observed-initial")
    let updated = try await window.waitForText(
      named: names, changing: ("shared-hello", greetings.serverText), timeout: .seconds(20))
    try await publish(readGreetings(updated), phase: "observed-update")
    try await waitForFinish()
  }

  private func readGreetings(_ observation: WindowObservation) throws -> Greetings {
    let local = try XCTUnwrap(observation.elements["local-hello"])
    let remote = try XCTUnwrap(observation.elements["shared-hello"])
    let bounds = observation.windowBounds
    return Greetings(localText: local.text, serverText: remote.text,
      localTop: Double(local.bounds.minY), serverTop: Double(remote.bounds.minY),
      windowIdentifier: observation.windowIdentifier,
      windowBounds: [Double(bounds.minX), Double(bounds.minY),
        Double(bounds.width), Double(bounds.height)])
  }

  private func publish(_ observed: Greetings, phase: String) async throws {
    let payload = try JSONEncoder().encode(observed).map { String(format: "%02x", $0) }.joined()
    _ = try await request("\(phase)/\(payload)")
  }

  private func waitForFinish() async throws {
    let deadline = Date().addingTimeInterval(20)
    while Date() < deadline {
      switch try await request("next") {
      case "wait": try await Task.sleep(for: .milliseconds(150))
      case "finish": return
      default: throw URLError(.badServerResponse)
      }
    }
    throw URLError(.timedOut)
  }

  private func request(_ path: String) async throws -> String {
    let url = mailbox.appending(path: path)
    let (bytes, response) = try await URLSession.shared.data(from: url)
    guard (response as? HTTPURLResponse)?.statusCode == 200 else {
      throw URLError(.badServerResponse)
    }
    return String(decoding: bytes, as: UTF8.self)
  }
}
