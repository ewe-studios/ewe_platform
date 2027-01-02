import EweCore
import Foundation
import Observation

/// Configures automatic reconnection delays, retry limits, timeouts, keepalive pings, and dev strip display.
///
/// Defaults follow common client WebSocket backoff ranges (250 ms initial, 3000 ms cap,
/// 5 silent attempts), a 2-minute total reconnection ceiling and channel idle timeout (120 seconds),
/// nginx's 60-second read timeout for handshake/action limits, and match the server 15-second heartbeat interval.
public struct ReconnectConfig: Sendable, Equatable {
  public var initialDelay: Duration
  public var maxDelay: Duration
  public var maxSilentAttempts: Int
  public var maxReconnectDuration: TimeInterval
  public var idleTimeout: TimeInterval
  public var pingInterval: Duration
  public var handshakeTimeout: Duration
  public var actionTimeout: Duration
  public var showReconnectingStrip: Bool

  public static var defaultShowReconnectingStrip: Bool {
    #if DEBUG
      return true
    #else
      return false
    #endif
  }

  public init(
    initialDelay: Duration = .milliseconds(250),
    maxDelay: Duration = .milliseconds(3_000),
    maxSilentAttempts: Int = 5,
    maxReconnectDuration: TimeInterval = 120,
    idleTimeout: TimeInterval = 120,
    pingInterval: Duration = .seconds(15),
    handshakeTimeout: Duration = .seconds(60),
    actionTimeout: Duration = .seconds(60),
    showReconnectingStrip: Bool = ReconnectConfig.defaultShowReconnectingStrip
  ) {
    precondition(initialDelay >= .zero, "initialDelay must be non-negative")
    precondition(maxDelay >= initialDelay, "maxDelay must be at least initialDelay")
    precondition(maxSilentAttempts >= 1, "maxSilentAttempts must be at least 1")
    precondition(maxReconnectDuration > 0, "maxReconnectDuration must be positive")
    precondition(idleTimeout > 0, "idleTimeout must be positive")
    precondition(pingInterval >= .zero, "pingInterval must be non-negative")
    precondition(handshakeTimeout > .zero, "handshakeTimeout must be positive")
    precondition(actionTimeout > .zero, "actionTimeout must be positive")
    self.initialDelay = initialDelay
    self.maxDelay = maxDelay
    self.maxSilentAttempts = maxSilentAttempts
    self.maxReconnectDuration = maxReconnectDuration
    self.idleTimeout = idleTimeout
    self.pingInterval = pingInterval
    self.handshakeTimeout = handshakeTimeout
    self.actionTimeout = actionTimeout
    self.showReconnectingStrip = showReconnectingStrip
  }

  /// Compute bounded exponential backoff delay for a zero-based attempt index.
  public func delay(forAttempt attemptIndex: Int) -> Duration {
    let clamped = min(max(attemptIndex, 0), 30)
    let factor = Int64(1) << clamped
    let components = initialDelay.components
    let initialNanos = components.seconds * 1_000_000_000 + components.attoseconds / 1_000_000_000
    let maxComponents = maxDelay.components
    let maxNanos = maxComponents.seconds * 1_000_000_000 + maxComponents.attoseconds / 1_000_000_000
    if initialNanos == 0 { return .zero }
    let (product, overflow) = initialNanos.multipliedReportingOverflow(by: factor)
    let bounded = overflow ? maxNanos : min(product, maxNanos)
    return .nanoseconds(bounded)
  }
}

/// Represents the three user-visible connection states for remote screens.
public enum ReconnectState: Equatable, Sendable {
  /// Connection is healthy; show normal screen with no banner or modal.
  case connected
  /// Automatic background retries are active; keep the current screen visible.
  case reconnecting(attempt: Int, maxAttempts: Int)
  /// All automatic retries failed or timed out; show the last-resort floating retry modal.
  case exhausted(message: String)
}

/// Tracks reconnection attempts and transitions between connected, reconnecting, and exhausted.
@MainActor @Observable public final class ReconnectController {
  public static let defaultExhaustedMessage = "Something odd occurred, not your fault, please retry."

  public let config: ReconnectConfig
  public private(set) var state: ReconnectState = .connected
  public private(set) var attempts: Int = 0
  private let now: @Sendable () -> TimeInterval
  private var cycleStartedAt: TimeInterval?

  public init(
    config: ReconnectConfig = ReconnectConfig(),
    now: @escaping @Sendable () -> TimeInterval = { ProcessInfo.processInfo.systemUptime }
  ) {
    self.config = config
    self.now = now
  }

  /// True when the development-only top reconnecting strip must be visible.
  public var showsReconnectingStrip: Bool {
    guard config.showReconnectingStrip else { return false }
    if case .reconnecting = state { return true }
    return false
  }

  /// True when the last-resort floating retry modal must be visible.
  public var showsRetryModal: Bool {
    if case .exhausted = state { return true }
    return false
  }

  /// Record one transport failure and return the delay before the next retry attempt,
  /// or nil when retries are exhausted and background reconnection must stop.
  @discardableResult
  public func recordFailure(_ reason: String = "") -> Duration? {
    let current = now()
    let started = cycleStartedAt ?? current
    if cycleStartedAt == nil { cycleStartedAt = started }
    let elapsed = max(0, current - started)
    if attempts < config.maxSilentAttempts && elapsed < config.maxReconnectDuration {
      let wait = config.delay(forAttempt: attempts)
      attempts += 1
      state = .reconnecting(attempt: attempts, maxAttempts: config.maxSilentAttempts)
      return wait
    }
    attempts += 1
    let clean = reason.trimmingCharacters(in: .whitespacesAndNewlines)
    state = .exhausted(message: clean.isEmpty ? Self.defaultExhaustedMessage : clean)
    return nil
  }

  /// Reset retry state when the transport connects or recovers.
  public func markConnected() {
    attempts = 0
    cycleStartedAt = nil
    state = .connected
  }

  /// Start a fresh manual retry cycle with the immediate attempt counted as attempt 1.
  public func beginManualRetry() {
    attempts = 1
    cycleStartedAt = now()
    state = .reconnecting(attempt: 1, maxAttempts: config.maxSilentAttempts)
  }
}

/// Return true only for transport or recovery failures that require reconnection handling.
public func isTransportErrorCode(_ code: String) -> Bool {
  code == "Transport" || code == "ChannelFailed" || code == "ViewRecovery"
}

/// Return true when a thrown error indicates a network or socket transport failure.
public func isTransportError(_ error: Error) -> Bool {
  if error is URLError || error is ConnectionError {
    return true
  }
  if case CoreError.Transport = error {
    return true
  }
  return false
}

/// Ensures only one scheduled reconnect task is active at a time.
@MainActor public final class SinglePendingRetry {
  private var cancelCurrent: (() -> Void)?

  public init() {}

  public func schedule(
    delay: Duration,
    using scheduler: (Duration, @escaping @MainActor () -> Void) -> (() -> Void),
    action: @escaping @MainActor () -> Void
  ) {
    cancelCurrent?()
    cancelCurrent = scheduler(delay) { [weak self] in
      self?.cancelCurrent = nil
      action()
    }
  }

  public func cancel() {
    cancelCurrent?()
    cancelCurrent = nil
  }
}
