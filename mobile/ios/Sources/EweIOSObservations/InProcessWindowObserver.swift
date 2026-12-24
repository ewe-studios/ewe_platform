import Foundation

/// Raster encoding for one captured mobile window frame.
public enum FrameEncoding: String, Codable, Equatable, Hashable, Sendable {
  case losslessPng = "lossless-png"
  case lossyObservationStream = "lossy-observation-stream"

  /// Return true only when this encoding satisfies the lossless PNG visual assertion invariant.
  public var assertionEligible: Bool {
    self == .losslessPng
  }
}

/// Configuration limits for in-process mobile window capture and live streaming.
public struct InProcessCaptureConfig: Codable, Equatable, Sendable {
  public let maxPngBytes: Int
  public let maxStreamFps: Double
  public let maxBufferedFrames: Int
  public let includeAccessibilityAudit: Bool

  public init(
    maxPngBytes: Int = 16 * 1024 * 1024,
    maxStreamFps: Double = 10.0,
    maxBufferedFrames: Int = 4,
    includeAccessibilityAudit: Bool = false
  ) {
    self.maxPngBytes = max(1, maxPngBytes)
    self.maxStreamFps = maxStreamFps.isFinite && maxStreamFps > 0.0 ? maxStreamFps : 1.0
    self.maxBufferedFrames = max(1, maxBufferedFrames)
    self.includeAccessibilityAudit = includeAccessibilityAudit
  }

  enum CodingKeys: String, CodingKey {
    case maxPngBytes = "max_png_bytes"
    case maxStreamFps = "max_stream_fps"
    case maxBufferedFrames = "max_buffered_frames"
    case includeAccessibilityAudit = "include_accessibility_audit"
  }
}

/// Synchronized control tree and lossless Portable Network Graphics (PNG) frame from one render pass.
public struct SynchronizedWindowFrame: Codable, Equatable, Sendable {
  public let device: String
  public let window: String
  public let revision: UInt64
  public let scaleFactor: Double
  public let width: Int
  public let height: Int
  public let encoding: FrameEncoding
  public let assertionEligible: Bool
  public let controlTree: MobileControlTreeReport
  public let pngBase64: String

  public init(
    device: String = "ios",
    window: String,
    revision: UInt64,
    scaleFactor: Double,
    width: Int,
    height: Int,
    encoding: FrameEncoding = .losslessPng,
    controlTree: MobileControlTreeReport,
    pngBase64: String
  ) {
    self.device = device
    self.window = window
    self.revision = revision
    self.scaleFactor = scaleFactor.isFinite && scaleFactor > 0.0 ? scaleFactor : 1.0
    self.width = max(0, width)
    self.height = max(0, height)
    self.encoding = encoding
    self.assertionEligible = encoding.assertionEligible
    self.controlTree = controlTree
    self.pngBase64 = pngBase64
  }

  public init(
    device: String = "ios",
    window: String,
    revision: UInt64,
    scaleFactor: Double,
    width: Int,
    height: Int,
    encoding: FrameEncoding = .losslessPng,
    controlTree: MobileControlTreeReport,
    pngData: Data
  ) {
    self.init(
      device: device,
      window: window,
      revision: revision,
      scaleFactor: scaleFactor,
      width: width,
      height: height,
      encoding: encoding,
      controlTree: controlTree,
      pngBase64: pngData.base64EncodedString()
    )
  }

  /// Decode the Base64 PNG payload back into raw bytes.
  public func decodedPngData() -> Data? {
    Data(base64Encoded: pngBase64)
  }

  /// Encode this synchronized frame into JavaScript Object Notation (JSON) bytes with sorted keys.
  public func encodeJSON() throws -> Data {
    let encoder = JSONEncoder()
    encoder.outputFormatting = [.sortedKeys]
    return try encoder.encode(self)
  }

  enum CodingKeys: String, CodingKey {
    case device
    case window
    case revision
    case scaleFactor = "scale_factor"
    case width
    case height
    case encoding
    case assertionEligible = "assertion_eligible"
    case controlTree = "control_tree"
    case pngBase64 = "png_base64"
  }
}

/// One throttled live observation frame emitted without ReplayKit consent prompts.
/// Live observation frames never feed visual assertions.
public struct LiveObservationFrame: Codable, Equatable, Sendable {
  public let sequence: UInt64
  public let timestampMillis: Int64
  public let width: Int
  public let height: Int
  public let scaleFactor: Double
  public let encoding: FrameEncoding
  public let assertionEligible: Bool
  public let payloadBase64: String
  public let droppedFrames: UInt64

  public init(
    sequence: UInt64,
    timestampMillis: Int64,
    width: Int,
    height: Int,
    scaleFactor: Double,
    payloadData: Data,
    droppedFrames: UInt64
  ) {
    self.sequence = sequence
    self.timestampMillis = timestampMillis
    self.width = max(0, width)
    self.height = max(0, height)
    self.scaleFactor = scaleFactor.isFinite && scaleFactor > 0.0 ? scaleFactor : 1.0
    self.encoding = .lossyObservationStream
    self.assertionEligible = false
    self.payloadBase64 = payloadData.base64EncodedString()
    self.droppedFrames = droppedFrames
  }

  enum CodingKeys: String, CodingKey {
    case sequence
    case timestampMillis = "timestamp_millis"
    case width
    case height
    case scaleFactor = "scale_factor"
    case encoding
    case assertionEligible = "assertion_eligible"
    case payloadBase64 = "payload_base64"
    case droppedFrames = "dropped_frames"
  }
}

/// Typed errors raised by in-process window capture.
public enum InProcessCaptureError: Error, Equatable, Sendable {
  case emptyWindowBounds
  case pngEncodingFailed
  case pngExceedsByteLimit(actual: Int, limit: Int)
}

/// Request payload for one in-process mobile control action.
public struct InProcessActionRequest: Codable, Equatable, Sendable {
  public let targetId: String
  public let action: MobileActionKind
  public let text: String?
  public let scrollDx: Double?
  public let scrollDy: Double?

  public init(
    targetId: String,
    action: MobileActionKind,
    text: String? = nil,
    scrollDx: Double? = nil,
    scrollDy: Double? = nil
  ) {
    self.targetId = targetId
    self.action = action
    self.text = text
    self.scrollDx = scrollDx
    self.scrollDy = scrollDy
  }

  enum CodingKeys: String, CodingKey {
    case targetId = "target_id"
    case action
    case text
    case scrollDx = "scroll_dx"
    case scrollDy = "scroll_dy"
  }
}

/// Receipt returned after executing one in-process mobile control action.
/// Receipts never echo typed text or password values.
public struct InProcessActionReceipt: Codable, Equatable, Sendable {
  public let device: String
  public let targetId: String
  public let action: MobileActionKind
  public let applied: Bool
  public let revision: UInt64
  public let focusPreserved: Bool
  public let error: String?

  public init(
    device: String = "ios",
    targetId: String,
    action: MobileActionKind,
    applied: Bool,
    revision: UInt64,
    focusPreserved: Bool,
    error: String? = nil
  ) {
    self.device = device
    self.targetId = targetId
    self.action = action
    self.applied = applied
    self.revision = revision
    self.focusPreserved = focusPreserved
    self.error = error
  }

  /// Encode this action receipt into JSON bytes with sorted keys.
  public func encodeJSON() throws -> Data {
    let encoder = JSONEncoder()
    encoder.outputFormatting = [.sortedKeys]
    return try encoder.encode(self)
  }

  enum CodingKeys: String, CodingKey {
    case device
    case targetId = "target_id"
    case action
    case applied
    case revision
    case focusPreserved = "focus_preserved"
    case error
  }
}

/// Incoming JSON command envelope for the unified 7-command mobile bridge protocol.
private struct InProcessBridgeCommandEnvelope: Decodable {
  let command: String
  let window: String?
  let revision: UInt64?
  let includeAccessibilityAudit: Bool?
  let request: InProcessActionRequest?
  let maxFps: UInt32?
  let maxBufferedFrames: Int?
  let maxFrameBytes: Int?

  enum CodingKeys: String, CodingKey {
    case command
    case window
    case revision
    case includeAccessibilityAudit = "include_accessibility_audit"
    case request
    case maxFps = "max_fps"
    case maxBufferedFrames = "max_buffered_frames"
    case maxFrameBytes = "max_frame_bytes"
  }
}

private struct InProcessBridgeErrorResponse: Encodable {
  let ok: Bool
  let error: String
}

private struct CaptureControlTreeResponse: Encodable {
  let ok: Bool
  let controlTree: MobileControlTreeReport

  enum CodingKeys: String, CodingKey {
    case ok
    case controlTree = "control_tree"
  }
}

private struct CaptureLosslessPngResponse: Encodable {
  let ok: Bool
  let pngBase64: String
  let width: UInt32
  let height: UInt32
  let encoding: String

  enum CodingKeys: String, CodingKey {
    case ok
    case pngBase64 = "png_base64"
    case width
    case height
    case encoding
  }
}

private struct CaptureSynchronizedFrameResponse: Encodable {
  let ok: Bool
  let frame: SynchronizedWindowFrame
}

private struct PerformActionResponse: Encodable {
  let ok: Bool
  let receipt: InProcessActionReceipt
}

private struct LiveStreamStateResponse: Encodable {
  let ok: Bool
  let running: Bool
  let droppedFrames: UInt64

  enum CodingKeys: String, CodingKey {
    case ok
    case running
    case droppedFrames = "dropped_frames"
  }
}

private struct DrainedLiveFrameWire: Encodable {
  let sequence: UInt64
  let timestampMs: UInt64
  let width: UInt32
  let height: UInt32
  let encoding: String
  let assertionEligible: Bool
  let payloadBase64: String

  enum CodingKeys: String, CodingKey {
    case sequence
    case timestampMs = "timestamp_ms"
    case width
    case height
    case encoding
    case assertionEligible = "assertion_eligible"
    case payloadBase64 = "payload_base64"
  }
}

private struct DrainLiveStreamResponse: Encodable {
  let ok: Bool
  let running: Bool
  let droppedFrames: UInt64
  let frames: [DrainedLiveFrameWire]

  enum CodingKeys: String, CodingKey {
    case ok
    case running
    case droppedFrames = "dropped_frames"
    case frames
  }
}

private func encodeBridgeResponse<T: Encodable>(_ value: T) -> String {
  let encoder = JSONEncoder()
  encoder.outputFormatting = [.sortedKeys]
  guard let data = try? encoder.encode(value), let json = String(data: data, encoding: .utf8) else {
    return "{\"error\":\"Failed to encode bridge response\",\"ok\":false}"
  }
  return json
}

private func encodeBridgeError(_ message: String) -> String {
  encodeBridgeResponse(InProcessBridgeErrorResponse(ok: false, error: message))
}

#if canImport(UIKit) && os(iOS)
import QuartzCore
import UIKit

/// In-process iOS observer that walks UIWindow views and captures lossless PNG snapshots on @MainActor.
@MainActor
public final class InProcessIOSWindowObserver {
  public let config: InProcessCaptureConfig
  internal var liveStreamer: InProcessIOSFrameStreamer?

  public init(config: InProcessCaptureConfig = InProcessCaptureConfig()) {
    self.config = config
  }

  /// Walk the active UIWindow and UIView hierarchy into a normalized MobileControlTreeReport.
  /// Secure text fields always redact their values and never leak password text.
  public func captureControlTree(window: UIWindow, name: String) -> MobileControlTreeReport {
    var nodes: [MobileControlNodeReport] = []
    var focusOrder: [String] = []
    let scale = Self.displayScale(for: window)
    appendView(
      window,
      in: window,
      parentId: nil,
      nodes: &nodes,
      focusOrder: &focusOrder
    )
    return MobileControlTreeReport(
      device: "ios",
      window: name,
      scaleFactor: scale,
      nodes: nodes,
      focusOrder: focusOrder
    )
  }

  /// Render the live UIWindow into lossless PNG bytes via UIGraphicsImageRenderer.
  public func captureLosslessPng(window: UIWindow) throws -> Data {
    let bounds = window.bounds
    guard !bounds.isEmpty, bounds.width > 0.0, bounds.height > 0.0 else {
      throw InProcessCaptureError.emptyWindowBounds
    }
    let format = UIGraphicsImageRendererFormat()
    format.scale = CGFloat(Self.displayScale(for: window))
    format.opaque = window.isOpaque
    let renderer = UIGraphicsImageRenderer(bounds: bounds, format: format)
    let image = renderer.image { _ in
      _ = window.drawHierarchy(in: bounds, afterScreenUpdates: true)
    }
    guard let data = image.pngData() else {
      throw InProcessCaptureError.pngEncodingFailed
    }
    if data.count > config.maxPngBytes {
      throw InProcessCaptureError.pngExceedsByteLimit(actual: data.count, limit: config.maxPngBytes)
    }
    return data
  }

  /// Capture both the control tree and a lossless PNG frame on the same @MainActor turn.
  public func captureSynchronizedFrame(
    window: UIWindow,
    name: String,
    revision: UInt64
  ) throws -> SynchronizedWindowFrame {
    let scale = Self.displayScale(for: window)
    let controlTree = captureControlTree(window: window, name: name)
    let pngData = try captureLosslessPng(window: window)
    let width = Int((Double(window.bounds.width) * scale).rounded())
    let height = Int((Double(window.bounds.height) * scale).rounded())
    return SynchronizedWindowFrame(
      device: "ios",
      window: name,
      revision: revision,
      scaleFactor: scale,
      width: width,
      height: height,
      encoding: .losslessPng,
      controlTree: controlTree,
      pngData: pngData
    )
  }

  /// Dispatch one control action directly against a UIView in the live UIWindow.
  /// Never copies typed text or password values into the returned receipt.
  public func performAction(
    window: UIWindow,
    request: InProcessActionRequest,
    nextRevision: UInt64
  ) -> InProcessActionReceipt {
    let previousFirstResponder = Self.findFirstResponder(in: window)
    let trimmedTarget = request.targetId.trimmingCharacters(in: .whitespacesAndNewlines)
    guard !trimmedTarget.isEmpty else {
      return InProcessActionReceipt(
        device: "ios",
        targetId: request.targetId,
        action: request.action,
        applied: false,
        revision: nextRevision,
        focusPreserved: true,
        error: "target_id must not be empty"
      )
    }

    guard let targetView = Self.findView(withAccessibilityIdentifier: trimmedTarget, in: window) else {
      return InProcessActionReceipt(
        device: "ios",
        targetId: request.targetId,
        action: request.action,
        applied: false,
        revision: nextRevision,
        focusPreserved: Self.findFirstResponder(in: window) === previousFirstResponder,
        error: "Target view '\(trimmedTarget)' not found"
      )
    }

    if Self.isEffectivelyHidden(targetView, in: window) {
      return InProcessActionReceipt(
        device: "ios",
        targetId: request.targetId,
        action: request.action,
        applied: false,
        revision: nextRevision,
        focusPreserved: Self.findFirstResponder(in: window) === previousFirstResponder,
        error: "Target view '\(trimmedTarget)' is hidden"
      )
    }

    if !Self.isEnabled(targetView) {
      return InProcessActionReceipt(
        device: "ios",
        targetId: request.targetId,
        action: request.action,
        applied: false,
        revision: nextRevision,
        focusPreserved: Self.findFirstResponder(in: window) === previousFirstResponder,
        error: "Target view '\(trimmedTarget)' is disabled"
      )
    }

    var dispatchError: String?
    switch request.action {
    case .click, .activate:
      if let toggle = targetView as? UISwitch {
        toggle.setOn(!toggle.isOn, animated: false)
        toggle.sendActions(for: .valueChanged)
      } else if let control = targetView as? UIControl {
        control.sendActions(for: .touchUpInside)
      } else {
        dispatchError =
          "Target view '\(trimmedTarget)' does not support \(request.action.rawValue)"
      }

    case .toggle:
      if let toggle = targetView as? UISwitch {
        toggle.setOn(!toggle.isOn, animated: false)
        toggle.sendActions(for: .valueChanged)
      } else if let button = targetView as? UIButton {
        button.isSelected.toggle()
        button.sendActions(for: .touchUpInside)
      } else {
        dispatchError = "Target view '\(trimmedTarget)' does not support toggle"
      }

    case .typeText:
      guard let textValue = request.text else {
        dispatchError = "Action 'type-text' requires a text payload"
        break
      }
      if let textField = targetView as? UITextField {
        textField.text = textValue
        textField.sendActions(for: .editingChanged)
      } else if let textView = targetView as? UITextView {
        textView.text = textValue
        NotificationCenter.default.post(name: UITextView.textDidChangeNotification, object: textView)
      } else {
        dispatchError = "Target view '\(trimmedTarget)' does not support type-text"
      }

    case .scroll:
      if let scrollView = targetView as? UIScrollView {
        let rawDx = request.scrollDx ?? 0.0
        let rawDy = request.scrollDy ?? 0.0
        let dx = rawDx.isFinite ? rawDx : 0.0
        let dy = rawDy.isFinite ? rawDy : 0.0
        var offset = scrollView.contentOffset
        offset.x += CGFloat(dx)
        offset.y += CGFloat(dy)
        scrollView.setContentOffset(offset, animated: false)
      } else {
        dispatchError = "Target view '\(trimmedTarget)' does not support scroll"
      }
    }

    let focusPreserved = Self.findFirstResponder(in: window) === previousFirstResponder
    return InProcessActionReceipt(
      device: "ios",
      targetId: request.targetId,
      action: request.action,
      applied: dispatchError == nil,
      revision: nextRevision,
      focusPreserved: focusPreserved,
      error: dispatchError
    )
  }

  /// Decode one JSON action request, execute it on @MainActor, and return a JSON-encoded receipt.
  public func performActionJson(
    window: UIWindow,
    requestJson: String,
    nextRevision: UInt64
  ) -> String {
    let receipt: InProcessActionReceipt
    do {
      let requestData = Data(requestJson.utf8)
      let request = try JSONDecoder().decode(InProcessActionRequest.self, from: requestData)
      receipt = performAction(window: window, request: request, nextRevision: nextRevision)
    } catch {
      receipt = InProcessActionReceipt(
        device: "ios",
        targetId: "",
        action: .click,
        applied: false,
        revision: nextRevision,
        focusPreserved: true,
        error: "Invalid action request JSON"
      )
    }
    guard let data = try? receipt.encodeJSON(), let json = String(data: data, encoding: .utf8) else {
      return "{\"action\":\"click\",\"applied\":false,\"device\":\"ios\",\"error\":\"Failed to encode action receipt\",\"focus_preserved\":true,\"revision\":\(nextRevision),\"target_id\":\"\"}"
    }
    return json
  }

  /// Dispatch one JSON command through the unified 7-command mobile bridge protocol.
  public func dispatchCommandJson(window: UIWindow, commandJson: String) -> String {
    let command: InProcessBridgeCommandEnvelope
    do {
      command = try JSONDecoder().decode(
        InProcessBridgeCommandEnvelope.self,
        from: Data(commandJson.utf8)
      )
    } catch {
      return encodeBridgeError("Invalid command JSON")
    }

    let windowName = Self.nonEmpty(command.window) ?? "main"
    switch command.command {
    case "capture-control-tree":
      let tree = captureControlTree(window: window, name: windowName)
      return encodeBridgeResponse(CaptureControlTreeResponse(ok: true, controlTree: tree))

    case "capture-lossless-png":
      do {
        let pngData = try captureLosslessPng(window: window)
        let scale = Self.displayScale(for: window)
        let width = UInt32(max(0, Int((Double(window.bounds.width) * scale).rounded())))
        let height = UInt32(max(0, Int((Double(window.bounds.height) * scale).rounded())))
        return encodeBridgeResponse(
          CaptureLosslessPngResponse(
            ok: true,
            pngBase64: pngData.base64EncodedString(),
            width: width,
            height: height,
            encoding: FrameEncoding.losslessPng.rawValue
          )
        )
      } catch {
        return encodeBridgeError(Self.describeCaptureError(error))
      }

    case "capture-synchronized-frame":
      do {
        let revision = command.revision ?? 0
        let frame = try captureSynchronizedFrame(
          window: window,
          name: windowName,
          revision: revision
        )
        return encodeBridgeResponse(CaptureSynchronizedFrameResponse(ok: true, frame: frame))
      } catch {
        return encodeBridgeError(Self.describeCaptureError(error))
      }

    case "perform-action":
      guard let request = command.request else {
        return encodeBridgeError("Missing required field 'request'")
      }
      let revision = command.revision ?? 0
      let receipt = performAction(window: window, request: request, nextRevision: revision)
      return encodeBridgeResponse(PerformActionResponse(ok: true, receipt: receipt))

    case "start-live-stream":
      liveStreamer?.stop()
      let maxFps = command.maxFps.map { Double(max(1, $0)) } ?? config.maxStreamFps
      let maxBuffered = command.maxBufferedFrames.map { max(1, $0) } ?? config.maxBufferedFrames
      let maxFrameBytes = command.maxFrameBytes.map { max(1, $0) } ?? config.maxPngBytes
      let streamConfig = InProcessCaptureConfig(
        maxPngBytes: maxFrameBytes,
        maxStreamFps: maxFps,
        maxBufferedFrames: maxBuffered,
        includeAccessibilityAudit: config.includeAccessibilityAudit
      )
      let streamer = InProcessIOSFrameStreamer(config: streamConfig)
      liveStreamer = streamer
      streamer.start(window: window) { _ in }
      return encodeBridgeResponse(
        LiveStreamStateResponse(
          ok: true,
          running: streamer.isRunning,
          droppedFrames: streamer.droppedFrames
        )
      )

    case "drain-live-stream":
      guard let streamer = liveStreamer else {
        return encodeBridgeResponse(
          DrainLiveStreamResponse(ok: true, running: false, droppedFrames: 0, frames: [])
        )
      }
      let drained = streamer.drainBufferedFrames().map { frame in
        DrainedLiveFrameWire(
          sequence: frame.sequence,
          timestampMs: UInt64(max(0, frame.timestampMillis)),
          width: UInt32(max(0, frame.width)),
          height: UInt32(max(0, frame.height)),
          encoding: frame.encoding.rawValue,
          assertionEligible: frame.assertionEligible,
          payloadBase64: frame.payloadBase64
        )
      }
      return encodeBridgeResponse(
        DrainLiveStreamResponse(
          ok: true,
          running: streamer.isRunning,
          droppedFrames: streamer.droppedFrames,
          frames: drained
        )
      )

    case "stop-live-stream":
      let dropped = liveStreamer?.droppedFrames ?? 0
      liveStreamer?.stop()
      liveStreamer = nil
      return encodeBridgeResponse(
        LiveStreamStateResponse(ok: true, running: false, droppedFrames: dropped)
      )

    default:
      return encodeBridgeError("Unsupported command '\(command.command)'")
    }
  }

  private static func describeCaptureError(_ error: Error) -> String {
    if let captureError = error as? InProcessCaptureError {
      switch captureError {
      case .emptyWindowBounds:
        return "Window bounds are empty"
      case .pngEncodingFailed:
        return "PNG encoding failed"
      case .pngExceedsByteLimit(let actual, let limit):
        return "PNG frame size \(actual) exceeds limit \(limit)"
      }
    }
    return "Capture failed"
  }

  private static func findView(
    withAccessibilityIdentifier identifier: String,
    in root: UIView
  ) -> UIView? {
    if root.accessibilityIdentifier == identifier {
      return root
    }
    for subview in root.subviews {
      if let match = findView(withAccessibilityIdentifier: identifier, in: subview) {
        return match
      }
    }
    return nil
  }

  private static func isEffectivelyHidden(_ view: UIView, in window: UIWindow) -> Bool {
    var current: UIView? = view
    while let node = current {
      if node.isHidden || node.alpha <= 0.0 {
        return true
      }
      if node === window {
        break
      }
      current = node.superview
    }
    return false
  }

  private static func findFirstResponder(in view: UIView) -> UIView? {
    if view.isFirstResponder {
      return view
    }
    for subview in view.subviews {
      if let responder = findFirstResponder(in: subview) {
        return responder
      }
    }
    return nil
  }

  private func appendView(
    _ view: UIView,
    in window: UIWindow,
    parentId: String?,
    nodes: inout [MobileControlNodeReport],
    focusOrder: inout [String]
  ) {
    let nodeId = "node-\(nodes.count)"
    let isSensitive = Self.isSecureInput(view)
    let role = Self.roleName(for: view, isSensitive: isSensitive)
    let rectInWindow = view.convert(view.bounds, to: window)
    let bounds = Self.sanitizedBounds(rectInWindow)
    let hidden = view.isHidden || view.alpha <= 0.0 || bounds == nil
    let enabled = Self.isEnabled(view)
    let selected = Self.isSelected(view)
    let checked = Self.checkedState(for: view)
    let focused = view.isFirstResponder || view.isFocused
    let label = Self.accessibleLabel(for: view, isSensitive: isSensitive)
    let value = isSensitive ? nil : Self.textValue(for: view)
    let actions = Self.supportedActions(for: view, enabled: enabled)

    let node = MobileControlNodeReport(
      id: nodeId,
      parentId: parentId,
      authorId: view.accessibilityIdentifier,
      accessibleLabel: label,
      role: role,
      enabled: enabled,
      selected: selected,
      checked: checked,
      expanded: nil,
      focused: focused,
      hidden: hidden,
      sensitive: isSensitive,
      value: value,
      redactedValue: isSensitive,
      bounds: bounds,
      supportedActions: actions
    )
    nodes.append(node)
    if !hidden && enabled && (!actions.isEmpty || focused) {
      focusOrder.append(nodeId)
    }

    if let accessibilityElements = view.accessibilityElements {
      for element in accessibilityElements {
        if let accessibilityElement = element as? UIAccessibilityElement {
          appendAccessibilityElement(
            accessibilityElement,
            in: window,
            parentId: nodeId,
            nodes: &nodes,
            focusOrder: &focusOrder
          )
        }
      }
    }

    for subview in view.subviews {
      appendView(
        subview,
        in: window,
        parentId: nodeId,
        nodes: &nodes,
        focusOrder: &focusOrder
      )
    }
  }

  private func appendAccessibilityElement(
    _ element: UIAccessibilityElement,
    in window: UIWindow,
    parentId: String,
    nodes: inout [MobileControlNodeReport],
    focusOrder: inout [String]
  ) {
    let nodeId = "node-\(nodes.count)"
    let frameInWindow = window.convert(element.accessibilityFrame, from: nil)
    let bounds = Self.sanitizedBounds(frameInWindow)
    let hidden = !element.isAccessibilityElement || bounds == nil
    let traits = element.accessibilityTraits
    let enabled = !traits.contains(.notEnabled)
    let selected = traits.contains(.selected)
    let role = Self.roleName(forTraits: traits)
    let isSensitive = MobileControlNodeReport.isSensitiveRole(role)
    let actions: [MobileActionKind] =
      enabled && (traits.contains(.button) || traits.contains(.link)) ? [.click, .activate] : []

    let node = MobileControlNodeReport(
      id: nodeId,
      parentId: parentId,
      authorId: element.accessibilityIdentifier,
      accessibleLabel: element.accessibilityLabel,
      role: role,
      enabled: enabled,
      selected: selected,
      checked: nil,
      expanded: nil,
      focused: nil,
      hidden: hidden,
      sensitive: isSensitive,
      value: isSensitive ? nil : element.accessibilityValue,
      redactedValue: isSensitive,
      bounds: bounds,
      supportedActions: actions
    )
    nodes.append(node)
    if !hidden && enabled && !actions.isEmpty {
      focusOrder.append(nodeId)
    }
  }

  fileprivate static func displayScale(for window: UIWindow) -> Double {
    let traitScale = Double(window.traitCollection.displayScale)
    if traitScale.isFinite && traitScale > 0.0 {
      return traitScale
    }
    let screenScale = Double(window.screen.scale)
    return screenScale.isFinite && screenScale > 0.0 ? screenScale : 1.0
  }

  private static func isSecureInput(_ view: UIView) -> Bool {
    if let textField = view as? UITextField, textField.isSecureTextEntry {
      return true
    }
    if let textView = view as? UITextView, textView.isSecureTextEntry {
      return true
    }
    if let traits = view as? UITextInputTraits, traits.isSecureTextEntry == true {
      return true
    }
    return false
  }

  private static func roleName(for view: UIView, isSensitive: Bool) -> String {
    if isSensitive {
      return "XCUIElementTypeSecureTextField"
    }
    switch view {
    case is UIWindow:
      return "XCUIElementTypeWindow"
    case is UISwitch:
      return "XCUIElementTypeSwitch"
    case is UISlider:
      return "XCUIElementTypeSlider"
    case is UISegmentedControl:
      return "XCUIElementTypeSegmentedControl"
    case is UIButton:
      return "XCUIElementTypeButton"
    case is UISearchBar:
      return "XCUIElementTypeSearchField"
    case is UITextField:
      return "XCUIElementTypeTextField"
    case is UITextView:
      return "XCUIElementTypeTextView"
    case is UILabel:
      return "XCUIElementTypeStaticText"
    case is UIImageView:
      return "XCUIElementTypeImage"
    case is UITableView:
      return "XCUIElementTypeTable"
    case is UICollectionView:
      return "XCUIElementTypeCollectionView"
    case is UIScrollView:
      return "XCUIElementTypeScrollView"
    default:
      return roleName(forTraits: view.accessibilityTraits)
    }
  }

  private static func roleName(forTraits traits: UIAccessibilityTraits) -> String {
    if traits.contains(.button) {
      return "XCUIElementTypeButton"
    }
    if traits.contains(.link) {
      return "XCUIElementTypeLink"
    }
    if traits.contains(.searchField) {
      return "XCUIElementTypeSearchField"
    }
    if traits.contains(.staticText) {
      return "XCUIElementTypeStaticText"
    }
    if traits.contains(.image) {
      return "XCUIElementTypeImage"
    }
    return "XCUIElementTypeOther"
  }

  private static func isEnabled(_ view: UIView) -> Bool {
    if let control = view as? UIControl {
      return control.isEnabled
    }
    if view.accessibilityTraits.contains(.notEnabled) {
      return false
    }
    return view.isUserInteractionEnabled
  }

  private static func isSelected(_ view: UIView) -> Bool? {
    if let control = view as? UIControl {
      return control.isSelected
    }
    if view.accessibilityTraits.contains(.selected) {
      return true
    }
    return nil
  }

  private static func checkedState(for view: UIView) -> Bool? {
    if let toggle = view as? UISwitch {
      return toggle.isOn
    }
    return nil
  }

  private static func accessibleLabel(for view: UIView, isSensitive: Bool) -> String? {
    if let label = nonEmpty(view.accessibilityLabel) {
      return label
    }
    if isSensitive {
      if let textField = view as? UITextField {
        return nonEmpty(textField.placeholder)
      }
      return nil
    }
    if let label = view as? UILabel {
      return nonEmpty(label.text)
    }
    if let button = view as? UIButton {
      return nonEmpty(button.currentTitle)
    }
    if let textField = view as? UITextField {
      return nonEmpty(textField.placeholder)
    }
    return nil
  }

  private static func textValue(for view: UIView) -> String? {
    if let textField = view as? UITextField {
      return nonEmpty(textField.text)
    }
    if let textView = view as? UITextView {
      return nonEmpty(textView.text)
    }
    if let toggle = view as? UISwitch {
      return toggle.isOn ? "1" : "0"
    }
    if let slider = view as? UISlider {
      return String(slider.value)
    }
    return nonEmpty(view.accessibilityValue)
  }

  private static func supportedActions(for view: UIView, enabled: Bool) -> [MobileActionKind] {
    guard enabled else { return [] }
    switch view {
    case is UISwitch:
      return [.click, .toggle]
    case is UITextField, is UITextView:
      return [.click, .typeText]
    case is UIButton, is UISegmentedControl:
      return [.click, .activate]
    case is UIScrollView:
      return [.scroll]
    default:
      if view.accessibilityTraits.contains(.button) || view.accessibilityTraits.contains(.link) {
        return [.click, .activate]
      }
      return []
    }
  }

  private static func sanitizedBounds(_ rect: CGRect) -> MobileControlBounds? {
    let x = Double(rect.minX)
    let y = Double(rect.minY)
    let width = Double(rect.width)
    let height = Double(rect.height)
    guard x.isFinite, y.isFinite, width.isFinite, height.isFinite, width >= 0.0, height >= 0.0
    else {
      return nil
    }
    return MobileControlBounds(x: x, y: y, width: width, height: height)
  }

  private static func nonEmpty(_ text: String?) -> String? {
    guard let text, !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
      return nil
    }
    return text
  }
}

/// Throttled CADisplayLink live observation streamer with a bounded drop-oldest ring buffer.
/// Never invokes ReplayKit or displays operating system recording consent prompts.
@MainActor
public final class InProcessIOSFrameStreamer {
  public let config: InProcessCaptureConfig
  public private(set) var droppedFrames: UInt64 = 0
  public private(set) var isRunning: Bool = false

  private var displayLink: CADisplayLink?
  private var proxy: DisplayLinkProxy?
  private weak var targetWindow: UIWindow?
  private var onFrame: (@MainActor (LiveObservationFrame) -> Void)?
  private var bufferedFrames: [LiveObservationFrame] = []
  private var nextSequence: UInt64 = 0
  private var lastEmitTimestamp: CFTimeInterval = 0.0

  public init(config: InProcessCaptureConfig = InProcessCaptureConfig()) {
    self.config = config
  }

  /// Start emitting throttled live observation frames from the given window.
  public func start(
    window: UIWindow,
    onFrame: @escaping @MainActor (LiveObservationFrame) -> Void
  ) {
    stop()
    self.targetWindow = window
    self.onFrame = onFrame
    self.isRunning = true
    self.lastEmitTimestamp = 0.0

    let linkProxy = DisplayLinkProxy { [weak self] link in
      self?.handleDisplayLinkTick(link)
    }
    let link = CADisplayLink(target: linkProxy, selector: #selector(DisplayLinkProxy.onTick(_:)))
    let clampedFps = Float(min(max(config.maxStreamFps, 1.0), 120.0))
    if #available(iOS 15.0, *) {
      link.preferredFrameRateRange = CAFrameRateRange(
        minimum: 1.0,
        maximum: clampedFps,
        preferred: clampedFps
      )
    } else {
      link.preferredFramesPerSecond = Int(clampedFps.rounded())
    }
    link.add(to: .main, forMode: .common)
    self.proxy = linkProxy
    self.displayLink = link
  }

  /// Stop the live observation stream and release the CADisplayLink cleanly.
  public func stop() {
    displayLink?.invalidate()
    displayLink = nil
    proxy = nil
    targetWindow = nil
    onFrame = nil
    bufferedFrames.removeAll(keepingCapacity: false)
    isRunning = false
  }

  /// Drain all queued observation frames from the bounded ring buffer.
  public func drainBufferedFrames() -> [LiveObservationFrame] {
    let drained = bufferedFrames
    bufferedFrames.removeAll(keepingCapacity: true)
    return drained
  }

  private func handleDisplayLinkTick(_ link: CADisplayLink) {
    guard isRunning, let window = targetWindow else {
      stop()
      return
    }
    let minInterval = 1.0 / config.maxStreamFps
    if lastEmitTimestamp > 0.0 && (link.timestamp - lastEmitTimestamp) < minInterval {
      return
    }
    let bounds = window.bounds
    guard !bounds.isEmpty, bounds.width > 0.0, bounds.height > 0.0 else {
      return
    }
    lastEmitTimestamp = link.timestamp

    let scale = InProcessIOSWindowObserver.displayScale(for: window)
    let format = UIGraphicsImageRendererFormat()
    format.scale = CGFloat(scale)
    format.opaque = window.isOpaque
    let renderer = UIGraphicsImageRenderer(bounds: bounds, format: format)
    let image = renderer.image { _ in
      _ = window.drawHierarchy(in: bounds, afterScreenUpdates: false)
    }
    guard let payload = image.jpegData(compressionQuality: 0.75), payload.count <= config.maxPngBytes
    else {
      return
    }

    if bufferedFrames.count >= config.maxBufferedFrames {
      bufferedFrames.removeFirst(bufferedFrames.count - config.maxBufferedFrames + 1)
      droppedFrames &+= 1
    }

    let sequence = nextSequence
    nextSequence &+= 1
    let timestampMillis = Int64((Date().timeIntervalSince1970 * 1000.0).rounded())
    let width = Int((Double(bounds.width) * scale).rounded())
    let height = Int((Double(bounds.height) * scale).rounded())
    let frame = LiveObservationFrame(
      sequence: sequence,
      timestampMillis: timestampMillis,
      width: width,
      height: height,
      scaleFactor: scale,
      payloadData: payload,
      droppedFrames: droppedFrames
    )
    bufferedFrames.append(frame)
    onFrame?(frame)
  }
}

@MainActor
private final class DisplayLinkProxy: NSObject {
  private let callback: @MainActor (CADisplayLink) -> Void

  init(callback: @escaping @MainActor (CADisplayLink) -> Void) {
    self.callback = callback
  }

  @objc func onTick(_ link: CADisplayLink) {
    callback(link)
  }
}
#endif
