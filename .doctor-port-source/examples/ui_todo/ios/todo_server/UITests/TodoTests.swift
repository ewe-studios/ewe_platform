import QuartzCore
import AVFoundation
import XCTest
import EweCore
import EweTodoCore
@testable import EweUI
import EweWire
import FlatBuffers

final class TodoTests: XCTestCase {
  @MainActor func testInputPauseExpiresAfterRestart() throws {
    guard let address = ProcessInfo.processInfo.environment["EWE_TODO_URL"] else {
      throw XCTSkip("Supply the Todo server address")
    }
    continueAfterFailure = false
    let app = XCUIApplication()
    app.launchEnvironment["EWE_TODO_URL"] = address
    app.launch()

    let pause = app.buttons["Pause input for one minute"]
    let title = app.staticTexts["Input paused on this device"].firstMatch
    let timer = app.staticTexts.matching(NSPredicate(format: "label ENDSWITH %@", "seconds remaining")).firstMatch
    XCTAssertTrue(pause.waitForExistence(timeout: 20))
    let enabled = XCTNSPredicateExpectation(predicate: NSPredicate(format: "enabled == true"), object: pause)
    XCTAssertEqual(XCTWaiter.wait(for: [enabled], timeout: 10), .completed)
    let started = ContinuousClock.now
    pause.tap()
    XCTAssertTrue(title.waitForExistence(timeout: 10))
    XCTAssertTrue(timer.exists)
    XCTAssertFalse(pause.isHittable)
    let blocked = XCTAttachment(screenshot: app.screenshot())
    blocked.name = "Input paused"
    blocked.lifetime = .keepAlways
    add(blocked)

    app.terminate()
    app.launch()
    XCTAssertTrue(title.waitForExistence(timeout: 15))
    XCTAssertTrue(title.waitForNonExistence(timeout: 65))
    XCTAssertGreaterThanOrEqual(started.duration(to: .now), .seconds(59))
    XCTAssertTrue(pause.isHittable)
    let resumed = XCTAttachment(screenshot: app.screenshot())
    resumed.name = "Input resumed"
    resumed.lifetime = .keepAlways
    add(resumed)
  }

  @MainActor func testIndependentWebSocket() async throws {
    let env = ProcessInfo.processInfo.environment
    guard let echo = env["EWE_SOCKET_ECHO"] else { throw XCTSkip("Supply a WebSocket echo endpoint") }
    let base = try XCTUnwrap(URL(string: try XCTUnwrap(env["EWE_TODO_URL"])))
    let manager = URLSessionChannelFactory(baseURL: base).connectionManager()
    defer { manager.close() }
    let reply = expectation(description: "The server renders the count after the application socket closes")
    let store = NodeStore()
    let sender = try SocketActionConnection(manager: manager, endpoint: base.appending(path: "socket"),
      onReply: { bytes in
        XCTAssertTrue(store.receive(bytes))
        XCTAssertTrue(store.records.values.contains { $0.text == "Open todos" })
        reply.fulfill()
      }, onError: { XCTFail($0) })
    defer { sender.close() }
    let core = try NativeCore.remote(platform: .ios, names: ["refresh_count"], transport: sender)
    let adapter = NativeActionCore(core, store: store)
    let caps = try await sender.send(request: core.helloFor(requestTag: sender.requestTag))
    try core.applyCapsFrame(frame: XCTUnwrap(caps))
    let socket = try await core.openWebSocket(endpoint: echo)
    for message in [SocketMessage.text(value: "hello"), .binary(value: Data([0, 255]))] {
      try await socket.send(message: message)
      let received = try await socket.receive()
      XCTAssertEqual(received, message)
    }
    socket.closeSocket()
    let event = EweCore.EventInput(nodeId: 0, eventName: "tap", value: "", checked: false, parentNode: 0, state: Data())
    _ = try await adapter.raw.trigger(reference: "server:refresh_count", event: event)
    await fulfillment(of: [reply], timeout: 10)
  }

  @MainActor func testSubscriptionReplayUsesTheOpenDelivery() async throws {
    let address = try XCTUnwrap(ProcessInfo.processInfo.environment["EWE_TODO_URL"])
    let base = try XCTUnwrap(URL(string: address))
    let manager = URLSessionChannelFactory(baseURL: base).connectionManager()
    defer { manager.close() }
    for transport in ["sse", "http", "websocket"] {
      let socket = transport == "websocket"
      let url = try XCTUnwrap(URL(string: socket ? "/socket" : "/live", relativeTo: base))
      let id = try manager.nextTag()
      let greeting = expectation(description: "\(transport) handshake")
      let expired = expectation(description: "\(transport) targeted expiry")
      var session: UInt64?
      func context(_ bytes: Data) {
        guard session == nil, let caps = SubscriptionFrames.caps(bytes), caps.subscriptionResume else { return }
        session = caps.streamId
        greeting.fulfill()
      }
      let handle = try manager.acquire(transport, endpoint: url, shared: true,
        onContext: context, onError: { XCTFail($0) }, receive: { bytes in
          if SubscriptionFrames.caps(bytes) != nil { context(bytes); return }
          var buffer = ByteBuffer(data: bytes)
          guard let frame: ewe_ui_Frame = try? getCheckedRoot(byteBuffer: &buffer, fileId: "EWF1"),
            let body = frame.kind(type: ewe_ui_FrameMessage.self), body.subscriptionId == id,
            body.messages(at: 0)?.control?.replayExpired?.streamId == 1 else { return }
          expired.fulfill()
        })
      defer { handle.close() }
      if socket { try await handle.send(SubscriptionFrames.hello(id)) }
      await fulfillment(of: [greeting], timeout: 10)
      try await handle.send(SubscriptionFrames.resume(session: try XCTUnwrap(session), id: id, stream: 1, after: UInt64.max))
      await fulfillment(of: [expired], timeout: 10)
    }
  }

  func testCountPublishedToOpenMobileAndWebViews() throws {
    let env = ProcessInfo.processInfo.environment
    guard let before = env["EWE_SHARED_COUNT_BEFORE"], let after = env["EWE_SHARED_COUNT_AFTER"] else {
      throw XCTSkip("This check runs with a browser and another native peer")
    }
    let app = XCUIApplication()
    app.launchEnvironment["EWE_TODO_URL"] = try XCTUnwrap(env["EWE_TODO_URL"])
    app.launch()
    XCTAssertTrue(app.staticTexts[before].waitForExistence(timeout: 20))
    print("iPhone subscribed at \(before)")
    XCTAssertTrue(app.staticTexts[after].waitForExistence(timeout: 90))
  }

  func testOrdinaryDataService() async throws {
    let base = try XCTUnwrap(ProcessInfo.processInfo.environment["EWE_DATA_URL"])
    let client = NativeHttpClient(client: URLSessionRpcClient())
    let id = "00000000-0000-4000-8000-000000000042"
    let todo = try await getTodo(client: client, baseUrl: base, id: id)
    XCTAssertEqual(todo.id, id)
    XCTAssertEqual(todo.title, "Buy milk")
    do {
      _ = try await getTodo(client: client, baseUrl: base, id: "00000000-0000-4000-8000-000000000999")
      XCTFail("Expected the service to return NotFound")
    } catch TodoServiceError.NotFound { }
    do {
      _ = try await getTodo(client: client, baseUrl: base, id: "42")
      XCTFail("Expected the client to reject a numeric identifier")
    } catch TodoServiceError.Failed(let detail) {
      XCTAssertTrue(detail.contains("UUID"))
    }
  }

  @MainActor func testBrowserPeerUpdatesRowsWithoutReplacingFilterOrDraft() async throws {
    let env = ProcessInfo.processInfo.environment
    guard let testAddress = env["EWE_TODO_PEER_TEST_URL"] else {
      throw XCTSkip("This check needs the browser peer test driver")
    }
    continueAfterFailure = false
    let driver = try XCTUnwrap(URL(string: testAddress))
    let allPlatforms = env["EWE_TODO_PEER_ANDROID"] == "1"
    let title = env["EWE_TODO_PEER_TITLE"] ?? "Browser peer todo"
    let count = Int(env["EWE_TODO_PEER_OPEN_COUNT"] ?? "0") ?? 0
    let label = "\(count) open \(count == 1 ? "todo" : "todos")"
    let app = XCUIApplication()
    app.launchEnvironment["EWE_TODO_URL"] = try XCTUnwrap(env["EWE_TODO_URL"])
    app.launch()
    let add = app.navigationBars["Todos"].buttons["Add"]
    XCTAssertTrue(add.waitForExistence(timeout: 20))

    func peer(_ action: String) async throws {
      var request = URLRequest(url: driver.appending(path: action))
      request.timeoutInterval = 120
      let (_, response) = try await URLSession.shared.data(for: request)
      XCTAssertEqual((response as? HTTPURLResponse)?.statusCode, 204)
    }

    let filters = app.segmentedControls.firstMatch
    let all = filters.coordinate(withNormalizedOffset: CGVector(dx: 1.0 / 6.0, dy: 0.5))
    let done = filters.coordinate(withNormalizedOffset: CGVector(dx: 5.0 / 6.0, dy: 0.5))
    let doneButton = filters.buttons["Done"]
    XCTAssertTrue(doneButton.waitForExistence(timeout: 5))
    done.tap()
    XCTAssertTrue(doneButton.isSelected)

    add.tap()
    let draft = app.textFields["Todo title"]
    XCTAssertTrue(draft.waitForExistence(timeout: 5))
    draft.tap()
    draft.typeText("Keep this draft")
    try await peer("add")
    XCTAssertEqual(draft.value as? String, "Keep this draft")
    app.buttons["Cancel"].tap()

    let row = app.staticTexts[title]
    XCTAssertFalse(row.exists)
    XCTAssertTrue(doneButton.isSelected)

    func checkBrowserOpenRow() {
      all.tap()
      XCTAssertTrue(row.waitForExistence(timeout: 10))
      XCTAssertTrue(app.buttons["Complete"].exists)
      done.tap()
      XCTAssertTrue(row.waitForNonExistence(timeout: 5))
      XCTAssertTrue(doneButton.isSelected)
    }

    if allPlatforms { checkBrowserOpenRow() }
    try await peer("toggle")
    XCTAssertTrue(row.waitForExistence(timeout: 10))
    XCTAssertTrue(app.buttons["Reopen"].exists)
    XCTAssertTrue(doneButton.isSelected)
    XCTAssertTrue(app.staticTexts[label].exists)

    if allPlatforms {
      try await peer("reopen")
      XCTAssertTrue(row.waitForNonExistence(timeout: 10))
      XCTAssertTrue(doneButton.isSelected)
      checkBrowserOpenRow()
      try await peer("toggle")
      XCTAssertTrue(row.waitForExistence(timeout: 10))
    }

    try await peer("delete-during-disconnect")
    XCTAssertTrue(row.waitForNonExistence(timeout: 15))
    XCTAssertTrue(app.buttons["Reconnect"].waitForNonExistence(timeout: 5))
    XCTAssertTrue(app.staticTexts[label].exists)

    if allPlatforms {
      all.tap()
      XCTAssertTrue(filters.buttons["All"].isSelected)

      try await peer("pause-browser")
      try await peer("hold-iphone-add")
      add.tap()
      XCTAssertTrue(draft.waitForExistence(timeout: 5))
      draft.tap()
      draft.typeText("iPhone peer todo\n")
      let ios = app.staticTexts["iPhone peer todo"]
      XCTAssertTrue(ios.waitForExistence(timeout: 10))
      XCTAssertTrue(app.staticTexts["Pending"].waitForExistence(timeout: 5))
      XCTAssertTrue(app.staticTexts[label].exists)
      try await peer("fail-iphone-add")
      let retry = app.buttons["Try again"]
      XCTAssertTrue(retry.waitForExistence(timeout: 10))
      try await peer("capture-iphone-retry")
      retry.tap()
      XCTAssertTrue(app.buttons["Complete"].waitForExistence(timeout: 10))
      try await peer("check-ios-add")

      app.buttons["Complete"].tap()
      XCTAssertTrue(app.buttons["Reopen"].waitForExistence(timeout: 5))
      try await peer("check-ios-complete")
      app.buttons["Reopen"].tap()
      XCTAssertTrue(app.buttons["Complete"].waitForExistence(timeout: 5))
      try await peer("check-ios-reopen")
      ios.swipeLeft()
      app.buttons["Delete"].tap()
      app.alerts.firstMatch.buttons["Confirm"].tap()
      XCTAssertTrue(ios.waitForNonExistence(timeout: 10))
      try await peer("check-ios-delete")

      let android = app.staticTexts["Android peer todo"]
      try await peer("android-pending-retry")
      XCTAssertTrue(android.waitForExistence(timeout: 10))
      XCTAssertTrue(app.buttons["Complete"].exists)
      try await peer("android-complete")
      XCTAssertTrue(app.buttons["Reopen"].waitForExistence(timeout: 10))
      try await peer("android-reopen")
      XCTAssertTrue(app.buttons["Complete"].waitForExistence(timeout: 10))
      try await peer("android-delete")
      XCTAssertTrue(android.waitForNonExistence(timeout: 10))
      XCTAssertTrue(app.staticTexts[label].exists)
    }
  }

  func testInvalidServerAddressDisplaysTheConfigurationError() {
    let app = XCUIApplication()
    app.launchEnvironment["EWE_TODO_URL"] = "missing/host"
    app.launch()
    XCTAssertTrue(app.staticTexts["Invalid Todo server address"].waitForExistence(timeout: 10))
  }

  func testAddTaskToFreshServerStore() {
    let app = XCUIApplication()
    app.launchEnvironment["EWE_TODO_URL"] =
      ProcessInfo.processInfo.environment["EWE_TODO_URL"] ?? "http://127.0.0.1:8180"
    app.launchEnvironment["EWE_TODO_SOCKET"] = ProcessInfo.processInfo.environment["EWE_TODO_SOCKET"]
    app.launchEnvironment["EWE_TODO_RPC"] = ProcessInfo.processInfo.environment["EWE_TODO_RPC"]
    app.launch()
    let add = app.navigationBars["Todos"].buttons["Add"]
    XCTAssertTrue(add.waitForExistence(timeout: 20))
    XCTAssertFalse(app.staticTexts["Device-only task"].exists)
    add.tap()
    let input = app.textFields["Todo title"]
    XCTAssertTrue(input.waitForExistence(timeout: 5))
    input.tap()
    input.typeText("Server integration task\n")
    XCTAssertTrue(app.staticTexts["Server integration task"].waitForExistence(timeout: 10))
    XCTAssertTrue(app.staticTexts["1 open todo"].waitForExistence(timeout: 5))
    app.buttons["Complete"].tap()
    XCTAssertTrue(app.buttons["Reopen"].waitForExistence(timeout: 5))
    XCTAssertTrue(app.staticTexts["0 open todos"].waitForExistence(timeout: 5))
    app.buttons["Reopen"].tap()
    XCTAssertTrue(app.staticTexts["1 open todo"].waitForExistence(timeout: 5))

    let search = app.searchFields["Search todos"]
    let row = app.staticTexts["Server integration task"]
    search.tap()
    search.typeText("missing")
    XCTAssertTrue(row.waitForNonExistence(timeout: 5))
    search.buttons.firstMatch.tap()
    XCTAssertTrue(row.waitForExistence(timeout: 5))
  }
}

extension TodoTests {
  @MainActor func testMathalleyKeepsTheServerSubscription() async throws {
    let environment = ProcessInfo.processInfo.environment
    guard let base = environment["EWE_TODO_URL"], let control = environment["EWE_GAME_PEER_URL"] else {
      throw XCTSkip("This test needs an isolated server and a second Todo client.")
    }
    let app = XCUIApplication()
    app.launchEnvironment["EWE_TODO_URL"] = base
    app.launch()
    let bar = app.navigationBars["Todos"]
    XCTAssertTrue(bar.waitForExistence(timeout: 20))
    bar.buttons["Add"].tap()
    let input = app.textFields["Todo title"]
    input.tap()
    input.typeText("Game owner task\n")
    XCTAssertTrue(app.staticTexts["Game owner task"].waitForExistence(timeout: 8))
    app.buttons["Open"].tap()
    app.buttons["Play Mathalley"].tap()
    XCTAssertTrue(app.descendants(matching: .any)["Mathalley game"].waitForExistence(timeout: 15))
    let (_, response) = try await URLSession.shared.data(from: XCTUnwrap(URL(string: control)))
    let status = try XCTUnwrap((response as? HTTPURLResponse)?.statusCode)
    XCTAssertTrue((200..<300).contains(status), "The second Todo client returned status \(status)")
    app.buttons["Back to Todos"].tap()
    XCTAssertTrue(app.staticTexts["Game peer task"].waitForExistence(timeout: 10))
    XCTAssertTrue(app.staticTexts["Game owner task"].exists)
    XCTAssertTrue(app.staticTexts["2 open todos"].exists)
    XCTAssertTrue(app.buttons["Open"].isSelected)
  }
}

extension TodoTests {
  @MainActor func testIndependentGameSoundOnAppleOutput() async throws {
    let core = try createLocalTodoCore(platform: .ios)
    let rate: UInt32 = 48_000
    let frames: UInt32 = 4096
    let game = try MathalleyGame(core: core, seed: 13, sampleRate: rate)
    let other = try MathalleyGame(core: core, seed: 13, sampleRate: rate)
    let music = try game.samples(atFrame: 0, count: frames)
    XCTAssertTrue(music.contains { abs($0) > 0.001 })
    XCTAssertEqual(try other.samples(atFrame: 0, count: frames), music)
    let layer = CAMetalLayer()
    layer.frame = CGRect(x: 0, y: 0, width: 64, height: 64)
    layer.drawableSize = layer.frame.size
    let surface = try await core.graphics().attach(name: "sound-check", layer: layer, width: 64, height: 64)
    try game.tap(x: 195, y: 422, width: 390, height: 844)
    try await game.draw(surface: surface, timestampNanos: 0)
    try await surface.remove()
    let cue = try game.samples(atFrame: 4096, count: frames)
    XCTAssertNotEqual(cue, try other.samples(atFrame: 4096, count: frames))
    try game.tap(x: 292, y: 798, width: 390, height: 844)
    try game.active(value: false)
    XCTAssertTrue(try game.samples(atFrame: 4096, count: frames).allSatisfy { $0 == 0 })
    try game.active(value: true)
    XCTAssertTrue(try game.samples(atFrame: 8192, count: frames).allSatisfy { $0 == 0 })
    try game.stopSound()
    XCTAssertThrowsError(try game.samples(atFrame: 12288, count: frames))
    let samples = try other.samples(atFrame: 12288, count: frames)
    XCTAssertTrue(samples.contains { abs($0) > 0.001 })

    try assertOfflineAudioOutput(samples: samples, rate: rate, frames: frames)
    try other.stopSound()
  }

  private func assertOfflineAudioOutput(samples: [Float], rate: UInt32, frames: UInt32) throws {
    let format = try XCTUnwrap(AVAudioFormat(standardFormatWithSampleRate: Double(rate), channels: 1))
    let input = try XCTUnwrap(AVAudioPCMBuffer(pcmFormat: format, frameCapacity: frames))
    input.frameLength = frames
    samples.withUnsafeBufferPointer { input.floatChannelData![0].update(from: $0.baseAddress!, count: $0.count) }
    let engine = AVAudioEngine()
    let player = AVAudioPlayerNode()
    engine.attach(player)
    engine.connect(player, to: engine.mainMixerNode, format: format)
    try engine.enableManualRenderingMode(.offline, format: format, maximumFrameCount: frames)
    try engine.start()
    defer { engine.stop() }
    player.scheduleBuffer(input, completionHandler: nil)
    player.play()
    let output = try XCTUnwrap(AVAudioPCMBuffer(pcmFormat: format, frameCapacity: frames))
    XCTAssertEqual(try engine.renderOffline(frames, to: output), .success)
    let rendered = UnsafeBufferPointer(start: output.floatChannelData![0], count: Int(output.frameLength))
    XCTAssertTrue(rendered.contains { abs($0) > 0.001 })
  }
}
