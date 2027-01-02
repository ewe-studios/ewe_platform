import EweWire
import FlatBuffers
import Foundation
import XCTest
@testable import EweUI

final class ReconnectControllerTests: XCTestCase {
  func testExponentialBackoffRespectsInitialAndMaxDelays() {
    let config = ReconnectConfig(
      initialDelay: .milliseconds(250),
      maxDelay: .milliseconds(3_000),
      maxSilentAttempts: 5,
      pingInterval: .seconds(15),
      showReconnectingStrip: false
    )
    XCTAssertEqual(config.delay(forAttempt: 0), .milliseconds(250))
    XCTAssertEqual(config.delay(forAttempt: 1), .milliseconds(500))
    XCTAssertEqual(config.delay(forAttempt: 2), .milliseconds(1_000))
    XCTAssertEqual(config.delay(forAttempt: 3), .milliseconds(2_000))
    XCTAssertEqual(config.delay(forAttempt: 4), .milliseconds(3_000))
    XCTAssertEqual(config.delay(forAttempt: 10), .milliseconds(3_000))
  }

  @MainActor func testSilentRetriesRecoverWithoutShowingModalOrStripInReleaseMode() {
    let controller = ReconnectController(
      config: ReconnectConfig(
        initialDelay: .milliseconds(250),
        maxDelay: .milliseconds(3_000),
        maxSilentAttempts: 3,
        showReconnectingStrip: false
      )
    )
    XCTAssertEqual(controller.state, .connected)
    XCTAssertFalse(controller.showsReconnectingStrip)
    XCTAssertFalse(controller.showsRetryModal)

    XCTAssertEqual(controller.recordFailure("Socket reset"), .milliseconds(250))
    XCTAssertEqual(controller.state, .reconnecting(attempt: 1, maxAttempts: 3))
    XCTAssertFalse(controller.showsReconnectingStrip)
    XCTAssertFalse(controller.showsRetryModal)

    XCTAssertEqual(controller.recordFailure("Still restarting"), .milliseconds(500))
    XCTAssertEqual(controller.state, .reconnecting(attempt: 2, maxAttempts: 3))
    XCTAssertFalse(controller.showsReconnectingStrip)
    XCTAssertFalse(controller.showsRetryModal)

    controller.markConnected()
    XCTAssertEqual(controller.state, .connected)
    XCTAssertEqual(controller.attempts, 0)
    XCTAssertFalse(controller.showsReconnectingStrip)
    XCTAssertFalse(controller.showsRetryModal)
  }

  @MainActor func testDevModeShowsTopReconnectingStripDuringRetriesAndHidesOnRecovery() {
    let controller = ReconnectController(
      config: ReconnectConfig(
        initialDelay: .milliseconds(100),
        maxDelay: .milliseconds(1_000),
        maxSilentAttempts: 3,
        showReconnectingStrip: true
      )
    )
    XCTAssertFalse(controller.showsReconnectingStrip)

    _ = controller.recordFailure("EOF")
    XCTAssertTrue(controller.showsReconnectingStrip)
    XCTAssertFalse(controller.showsRetryModal)

    controller.markConnected()
    XCTAssertFalse(controller.showsReconnectingStrip)
    XCTAssertFalse(controller.showsRetryModal)
  }

  @MainActor func testManualRetryEmitsExactAttemptSequenceWithoutOffByOne() {
    let controller = ReconnectController(
      config: ReconnectConfig(
        initialDelay: .milliseconds(250),
        maxDelay: .milliseconds(3_000),
        maxSilentAttempts: 3,
        showReconnectingStrip: true
      )
    )
    XCTAssertEqual(controller.recordFailure("drop 1"), .milliseconds(250))
    XCTAssertEqual(controller.recordFailure("drop 2"), .milliseconds(500))
    XCTAssertEqual(controller.recordFailure("drop 3"), .milliseconds(1_000))
    XCTAssertTrue(controller.showsReconnectingStrip)
    XCTAssertFalse(controller.showsRetryModal)

    XCTAssertNil(controller.recordFailure())
    XCTAssertEqual(controller.state, .exhausted(message: ReconnectController.defaultExhaustedMessage))
    XCTAssertFalse(controller.showsReconnectingStrip)
    XCTAssertTrue(controller.showsRetryModal)

    // Manual retry immediately enters attempt 1 of 3.
    controller.beginManualRetry()
    XCTAssertEqual(controller.attempts, 1)
    XCTAssertEqual(controller.state, .reconnecting(attempt: 1, maxAttempts: 3))
    XCTAssertTrue(controller.showsReconnectingStrip)
    XCTAssertFalse(controller.showsRetryModal)

    // Subsequent failures advance cleanly to 2, 3, then exhausted with no duplicate 1.
    XCTAssertEqual(controller.recordFailure("retry 1 failed"), .milliseconds(500))
    XCTAssertEqual(controller.state, .reconnecting(attempt: 2, maxAttempts: 3))

    XCTAssertEqual(controller.recordFailure("retry 2 failed"), .milliseconds(1_000))
    XCTAssertEqual(controller.state, .reconnecting(attempt: 3, maxAttempts: 3))

    XCTAssertNil(controller.recordFailure("retry 3 failed"))
    XCTAssertEqual(controller.state, .exhausted(message: "retry 3 failed"))
    XCTAssertTrue(controller.showsRetryModal)
  }

  @MainActor func testMaxReconnectDurationStopsRetriesAndShowsModalAtTwoMinutes() {
    var fakeClock: TimeInterval = 10
    let config = ReconnectConfig(
      initialDelay: .milliseconds(250),
      maxDelay: .milliseconds(3_000),
      maxSilentAttempts: 100,
      maxReconnectDuration: 120,
      showReconnectingStrip: true
    )
    XCTAssertEqual(config.idleTimeout, 120)
    let factory = URLSessionChannelFactory(reconnectConfig: config)
    XCTAssertEqual(factory.idleTimeout, 120)

    let controller = ReconnectController(config: config, now: { fakeClock })
    XCTAssertEqual(controller.recordFailure("transient"), .milliseconds(250))
    XCTAssertEqual(controller.state, .reconnecting(attempt: 1, maxAttempts: 100))
    XCTAssertFalse(controller.showsRetryModal)

    fakeClock += 119.5
    XCTAssertEqual(controller.recordFailure("still retrying"), .milliseconds(500))
    XCTAssertEqual(controller.state, .reconnecting(attempt: 2, maxAttempts: 100))

    fakeClock += 0.5
    XCTAssertNil(controller.recordFailure())
    XCTAssertEqual(controller.state, .exhausted(message: ReconnectController.defaultExhaustedMessage))
    XCTAssertTrue(controller.showsRetryModal)
    XCTAssertFalse(controller.showsReconnectingStrip)
  }

  @MainActor func testAutoRecoveryDismissesExhaustedModal() {
    let controller = ReconnectController(
      config: ReconnectConfig(maxSilentAttempts: 1, showReconnectingStrip: false)
    )
    _ = controller.recordFailure("drop 1")
    _ = controller.recordFailure("drop 2")
    XCTAssertTrue(controller.showsRetryModal)

    controller.markConnected()
    XCTAssertEqual(controller.state, .connected)
    XCTAssertFalse(controller.showsRetryModal)
  }

  @MainActor func testNodeStoreNonFatalInvalidInputAndBusyKeepControllerConnected() {
    let controller = ReconnectController(
      config: ReconnectConfig(maxSilentAttempts: 2, showReconnectingStrip: true)
    )
    let store = NodeStore()
    var observedCodes: [String] = []
    store.onError = { code, _ in
      observedCodes.append(code)
      if isTransportErrorCode(code) {
        _ = controller.recordFailure()
      }
    }

    XCTAssertTrue(store.receive(actionErrorFrame(.invalidinput, "Bad email")))
    XCTAssertTrue(store.receive(actionErrorFrame(.ratelimited, "Try again")))

    XCTAssertEqual(observedCodes, ["Invalidinput", "Ratelimited"])
    XCTAssertEqual(controller.state, .connected)
    XCTAssertFalse(controller.showsReconnectingStrip)
    XCTAssertFalse(controller.showsRetryModal)

    XCTAssertFalse(isTransportErrorCode("Busy"))
    XCTAssertTrue(isTransportErrorCode("Transport"))
    XCTAssertTrue(isTransportErrorCode("ChannelFailed"))
    XCTAssertTrue(isTransportErrorCode("ViewRecovery"))
    XCTAssertTrue(isTransportError(URLError(.networkConnectionLost)))
    XCTAssertFalse(isTransportError(CocoaError(.coderInvalidValue)))
  }

  @MainActor func testSinglePendingRetryCancelsPriorCallbackOnDuplicateError() {
    var scheduled: [(cancelled: Bool, fire: @MainActor () -> Void)] = []
    var cancelledCount = 0
    let retry = SinglePendingRetry()
    let scheduler: (Duration, @escaping @MainActor () -> Void) -> (() -> Void) = { _, action in
      let index = scheduled.count
      scheduled.append((false, action))
      return {
        if !scheduled[index].cancelled {
          scheduled[index].cancelled = true
          cancelledCount += 1
        }
      }
    }

    var executions = 0
    retry.schedule(delay: .milliseconds(250), using: scheduler) { executions += 1 }
    retry.schedule(delay: .milliseconds(500), using: scheduler) { executions += 1 }

    XCTAssertEqual(cancelledCount, 1)
    XCTAssertEqual(scheduled.count, 2)
    XCTAssertTrue(scheduled[0].cancelled)
    XCTAssertFalse(scheduled[1].cancelled)

    for entry in scheduled where !entry.cancelled {
      entry.fire()
    }
    XCTAssertEqual(executions, 1)
  }

  @MainActor func testManagedConnectionExhaustionRecoversViaRetryNowAndDeduplicatesSharedDrops() throws {
    @MainActor final class RetryableTestChannel: Channel {
      let onRetry: () -> Void
      init(onRetry: @escaping () -> Void) { self.onRetry = onRetry }
      func retryNow() { onRetry() }
      func close() {}
    }
    @MainActor final class ManagedTestAdapter: ConnectionAdapter {
      let backoff: ReconnectController
      let pendingRetry = SinglePendingRetry()
      var connectCalls = 0
      var events: ConnectionEvents?
      var queued: [@MainActor () -> Void] = []

      init(config: ReconnectConfig) {
        self.backoff = ReconnectController(config: config)
      }

      func open(endpoint: URL, events: ConnectionEvents) throws -> any Channel {
        self.events = events
        connectCalls += 1
        return RetryableTestChannel { [weak self] in
          guard let self else { return }
          self.pendingRetry.cancel()
          self.backoff.beginManualRetry()
          self.connectCalls += 1
        }
      }

      func simulateDrop() {
        let delay = backoff.recordFailure("drop")
        events?.disconnected("drop")
        if let delay {
          pendingRetry.schedule(
            delay: delay,
            using: { [weak self] _, fire in
              self?.queued.append(fire)
              return { self?.queued.removeAll() }
            },
            action: { [weak self] in self?.connectCalls += 1 }
          )
          if !queued.isEmpty {
            let next = queued.removeFirst()
            next()
          }
        } else {
          pendingRetry.cancel()
        }
      }
    }

    let config = ReconnectConfig(initialDelay: .milliseconds(10), maxDelay: .milliseconds(50), maxSilentAttempts: 2)
    let adapter = ManagedTestAdapter(config: config)
    let manager = ConnectionManager(adapters: ["websocket": adapter])
    defer { manager.close() }

    var physicalDrops = 0
    var physicalRecoveries = 0
    manager.onDisconnected = { _ in physicalDrops += 1 }
    manager.onRecovered = { physicalRecoveries += 1 }

    let url = try XCTUnwrap(URL(string: "wss://example.test/socket"))
    let first = try manager.acquire("websocket", endpoint: url, onError: { _ in })
    let second = try manager.acquire("websocket", endpoint: url, onError: { _ in })
    defer { first.close(); second.close() }
    XCTAssertEqual(adapter.connectCalls, 1)

    // Three drops: two silent retries then exhaustion (stops auto-retrying).
    adapter.simulateDrop()
    adapter.simulateDrop()
    adapter.simulateDrop()
    XCTAssertEqual(physicalDrops, 3)
    XCTAssertTrue(adapter.backoff.showsRetryModal)
    XCTAssertTrue(adapter.queued.isEmpty)
    XCTAssertEqual(adapter.connectCalls, 3)

    // Manual retryNow restarts the exhausted managed adapter immediately.
    first.retryNow()
    XCTAssertEqual(adapter.connectCalls, 4)
    XCTAssertFalse(adapter.backoff.showsRetryModal)

    // Fresh open notifies recovery once.
    adapter.backoff.markConnected()
    adapter.events?.opened()
    XCTAssertEqual(physicalRecoveries, 1)
    XCTAssertEqual(adapter.backoff.state, .connected)
  }

  @MainActor func testRealURLSessionChannelFactoryDoesNotCallOnOpenOnClosedPortAndExhausts() async throws {
    let config = ReconnectConfig(
      initialDelay: .milliseconds(20),
      maxDelay: .milliseconds(40),
      maxSilentAttempts: 2,
      maxReconnectDuration: 120,
      idleTimeout: 5,
      pingInterval: .zero,
      showReconnectingStrip: false
    )
    let sessionConfig = URLSessionConfiguration.ephemeral
    sessionConfig.timeoutIntervalForRequest = 2
    sessionConfig.timeoutIntervalForResource = 5
    let session = URLSession(configuration: sessionConfig)
    defer { session.invalidateAndCancel() }

    let factory = URLSessionChannelFactory(session: session, reconnectConfig: config)
    let manager = factory.connectionManager()
    defer { manager.close() }

    var openedCount = 0
    var disconnectedCount = 0
    let exhausted = expectation(description: "Exhausts after initial failure plus two silent retries")
    exhausted.expectedFulfillmentCount = 3

    manager.onRecovered = { openedCount += 1 }
    manager.onDisconnected = { _ in
      disconnectedCount += 1
      exhausted.fulfill()
    }

    let closedURL = try XCTUnwrap(URL(string: "ws://127.0.0.1:1/socket"))
    let handle = try manager.acquire("websocket", endpoint: closedURL, onError: { _ in })
    defer { handle.close() }

    await fulfillment(of: [exhausted], timeout: 5)
    try await Task.sleep(for: .milliseconds(200))

    XCTAssertEqual(openedCount, 0)
    XCTAssertEqual(disconnectedCount, 3)
  }

  private func actionErrorFrame(_ code: ewe_ui_ErrorCode, _ text: String) -> Data {
    var builder = FlatBufferBuilder()
    let messageOffset = builder.create(string: text)
    let error = ewe_ui_ActionError.createActionError(
      &builder, code: code, messageOffset: messageOffset
    )
    let control = ewe_ui_Control.createControl(&builder, errorOffset: error)
    let message = ewe_ui_Message.createMessage(&builder, controlOffset: control)
    let messages = builder.createVector(ofOffsets: [message])
    let body = ewe_ui_FrameMessage.createFrameMessage(&builder, ack: 1, messagesVectorOffset: messages)
    let frame = ewe_ui_Frame.createFrame(
      &builder, schemaVersion: 1, streamId: 1, sequenceId: 0, kindType: .framemessage, kindOffset: body
    )
    ewe_ui_Frame.finish(&builder, end: frame)
    return Data(builder.sizedByteArray)
  }
}
