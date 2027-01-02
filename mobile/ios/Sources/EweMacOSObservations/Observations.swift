// Observe windows through macOS Accessibility and ScreenCaptureKit.
#if os(macOS)
import AppKit
import ApplicationServices
import Darwin
import EweObservationSupport
import Foundation
import ImageIO
import ScreenCaptureKit
import UniformTypeIdentifiers

public enum ObservationError: Error, CustomStringConvertible {
    case popupInputUnavailable
    case accessibilityPermission
    case screenRecordingPermission
    case processUnavailable(pid_t)
    case accessibilityTimeout(pid_t, AXError)
    case windowMissingFromScreenCaptureKit(pid_t, CGWindowID)
    case accessibilityWindowChanged(pid_t, CGWindowID)
    case deadlineExceeded(pid_t, CGWindowID?)
    case cannotWriteImage(URL)

    public var description: String {
        switch self {
        case .popupInputUnavailable:
            return "Popup panel observation does not accept input steps."
        case .accessibilityPermission:
            return "The observer needs macOS Accessibility access."
        case .screenRecordingPermission:
            return "The observer needs macOS Screen Recording access."
        case let .processUnavailable(pid):
            return "Process \(pid) is unavailable."
        case let .accessibilityTimeout(pid, error):
            return "Cannot set the Accessibility timeout for process \(pid): \(error.rawValue)."
        case let .windowMissingFromScreenCaptureKit(pid, id):
            return "ScreenCaptureKit no longer lists window \(id) for process \(pid)."
        case let .accessibilityWindowChanged(pid, id):
            return "Accessibility no longer matches the selected element for window \(id) in process \(pid)."
        case let .deadlineExceeded(pid, id):
            if let id { return "Window \(id) in process \(pid) did not meet the observation condition." }
            return "No matching onscreen window for process \(pid) before the deadline."
        case let .cannotWriteImage(url):
            return "Cannot write the window capture to \(url.path)."
        }
    }
}

public struct ApplicationObservation {
    public let pid: pid_t
    private let application: AXUIElement
    private let windowLayer: Int

    public init(pid: pid_t, messagingTimeout: Float = 1, popupPanel: Bool = false) throws {
        guard AXIsProcessTrusted() else { throw ObservationError.accessibilityPermission }
        guard pid > 0, kill(pid, 0) == 0 || errno == EPERM else {
            throw ObservationError.processUnavailable(pid)
        }
        self.pid = pid
        windowLayer = popupPanel ? Int(CGWindowLevelForKey(.popUpMenuWindow)) : 0
        application = AXUIElementCreateApplication(pid)
        let status = AXUIElementSetMessagingTimeout(application, messagingTimeout)
        guard status == .success else { throw ObservationError.accessibilityTimeout(pid, status) }
    }

    /// List Accessibility windows that each match exactly one onscreen window.
    public func windows() -> [WindowObservation] {
        matchedWindows(pid: pid, application: application, windowLayer: windowLayer)
    }

    /// Wait until a window meets the caller's observation condition.
    public func waitForWindow<Result>(
        id: CGWindowID? = nil,
        timeout: Duration,
        pollInterval: Duration = .milliseconds(50),
        observe: (WindowObservation) async throws -> Result?
    ) async throws -> Result {
        let clock = ContinuousClock()
        let deadline = clock.now.advanced(by: timeout)
        while true {
            try Task.checkCancellation()
            for window in windows() where id == nil || window.id == id {
                if let result = try await observe(window) { return result }
            }
            guard clock.now < deadline else { throw ObservationError.deadlineExceeded(pid, id) }
            try await clock.sleep(until: min(deadline, clock.now.advanced(by: pollInterval)))
        }
    }

    /// Wait for one validated request and return values from its selected window.
    public func observe(_ request: DesktopObservationRequest) async throws -> DesktopObservation {
        try request.validate()
        guard windowLayer == 0 || request.steps.isEmpty else {
            throw ObservationError.popupInputUnavailable
        }
        var selectedWindow = request.window
        if !request.steps.isEmpty {
            let window = try await waitForWindow(
                id: request.window,
                timeout: .milliseconds(request.timeoutMillis)
            ) { $0 }
            selectedWindow = window.id
            try perform(request.steps, in: window)
        }
        return try await waitForWindow(
            id: selectedWindow,
            timeout: .milliseconds(request.timeoutMillis)
        ) { window in
            guard selectedWindow == nil || selectedWindow == window.id else { return nil }
            guard let result = request.observation(in: window) else { return nil }
            let borderCheck = request.required.contains { $0.border != nil }
            if request.capture != nil || !request.pixels.isEmpty || borderCheck {
                let image: CGImage
                do {
                    image = try await window.capture()
                } catch ObservationError.accessibilityWindowChanged {
                    // Read fresh measurements from the same native window before the next capture.
                    selectedWindow = window.id
                    return nil
                }
                guard request.pixels.allSatisfy({ $0.matches(image) }) else { return nil }
                let sampled = request.sampleBorders(in: result, window: window, image: image)
                if let destination = request.capture {
                    try WindowObservation.writePNG(image, to: URL(fileURLWithPath: destination))
                }
                return sampled
            }
            return result
        }
    }

    /// Run each input step against the selected window.
    private func perform(_ steps: [WindowStep], in window: WindowObservation) throws {
        if let application = NSRunningApplication(processIdentifier: pid) {
            application.activate()
        }
        AXUIElementPerformAction(window.element, kAXRaiseAction as CFString)
        Thread.sleep(forTimeInterval: 0.15)
        for step in steps {
            switch step.kind {
            case .press:
                guard let id = step.id,
                      let element = window.findAny(id: id),
                      let bounds = element.bounds, !bounds.isEmpty else {
                    throw ObservationError.deadlineExceeded(pid, window.id)
                }
                press(element, bounds: bounds)
            case .typeText:
                guard let text = step.text else { continue }
                type(text)
            }
            Thread.sleep(forTimeInterval: 0.12)
        }
        // Let the last key or click reach the application before the observation poll.
        Thread.sleep(forTimeInterval: 0.3)
    }

    private func press(_ element: ElementObservation, bounds: CGRect) {
        if isTextInput(element.element),
           AXUIElementSetAttributeValue(element.element, kAXFocusedAttribute as CFString, kCFBooleanTrue) == .success {
            return
        }
        if AXUIElementPerformAction(element.element, kAXPressAction as CFString) == .success {
            return
        }
        click(at: CGPoint(x: bounds.midX, y: bounds.midY))
    }

    private func isTextInput(_ element: AXUIElement) -> Bool {
        guard let role = attribute(element, kAXRoleAttribute) as? String else { return false }
        return role == kAXTextFieldRole || role == kAXTextAreaRole || role == kAXComboBoxRole
    }

    private func click(at point: CGPoint) {
        let move = CGEvent(mouseEventSource: nil, mouseType: .mouseMoved,
                           mouseCursorPosition: point, mouseButton: .left)
        let down = CGEvent(mouseEventSource: nil, mouseType: .leftMouseDown,
                           mouseCursorPosition: point, mouseButton: .left)
        let up = CGEvent(mouseEventSource: nil, mouseType: .leftMouseUp,
                         mouseCursorPosition: point, mouseButton: .left)
        down?.setIntegerValueField(.mouseEventClickState, value: 1)
        up?.setIntegerValueField(.mouseEventClickState, value: 1)
        move?.post(tap: .cghidEventTap)
        Thread.sleep(forTimeInterval: 0.02)
        down?.post(tap: .cghidEventTap)
        Thread.sleep(forTimeInterval: 0.02)
        up?.post(tap: .cghidEventTap)
    }

    private func type(_ text: String) {
        for character in text {
            let lower = Character(character.lowercased())
            let code = Self.keys[lower] ?? 0
            let shift = character.isUppercase
            var units = Array(String(character).utf16)
            let down = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: true)
            let up = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: false)
            if shift {
                down?.flags = .maskShift
                up?.flags = .maskShift
            }
            down?.keyboardSetUnicodeString(stringLength: units.count, unicodeString: &units)
            up?.keyboardSetUnicodeString(stringLength: units.count, unicodeString: &units)
            down?.postToPid(pid)
            up?.postToPid(pid)
            Thread.sleep(forTimeInterval: 0.02)
        }
    }

    private static let keys: [Character: CGKeyCode] = [
        "a": 0, "s": 1, "d": 2, "f": 3, "h": 4, "g": 5, "z": 6, "x": 7,
        "c": 8, "v": 9, "b": 11, "q": 12, "w": 13, "e": 14, "r": 15, "y": 16,
        "t": 17, "1": 18, "2": 19, "3": 20, "4": 21, "6": 22, "5": 23, "=": 24,
        "9": 25, "7": 26, "-": 27, "8": 28, "0": 29, "]": 30, "o": 31, "u": 32,
        "[": 33, "i": 34, "p": 35, "l": 37, "j": 38, "'": 39, "k": 40, ";": 41,
        "\\": 42, ",": 43, "/": 44, "n": 45, "m": 46, ".": 47, " ": 49,
    ]
}

public struct WindowObservation {
    public let pid: pid_t
    public let id: CGWindowID
    fileprivate let element: AXUIElement
    fileprivate let application: AXUIElement
    fileprivate let windowLayer: Int

    public var title: String? { attribute(element, kAXTitleAttribute) as? String }
    public var bounds: CGRect? { elementBounds(element) }

    public func find(id: String, role: String) -> ElementObservation? {
        var pending = [element]
        var visited = Set<AXUIElement>()
        while let item = pending.popLast() {
            guard visited.insert(item).inserted else { continue }
            if let actual = attribute(item, kAXRoleAttribute) as? String,
               matchesAccessibilityRole(actual, expected: role),
               attribute(item, kAXIdentifierAttribute) as? String == id {
                return ElementObservation(element: item)
            }
            pending.append(contentsOf: attribute(item, kAXChildrenAttribute) as? [AXUIElement] ?? [])
        }
        return nil
    }

    /// Find a named element without a role check so an input can be clicked.
    public func findAny(id: String) -> ElementObservation? {
        var pending = [element]
        var visited = Set<AXUIElement>()
        while let item = pending.popLast() {
            guard visited.insert(item).inserted else { continue }
            if attribute(item, kAXIdentifierAttribute) as? String == id {
                return ElementObservation(element: item)
            }
            pending.append(contentsOf: attribute(item, kAXChildrenAttribute) as? [AXUIElement] ?? [])
        }
        return nil
    }

    /// Capture this Accessibility window through its matched Window Server identifier.
    public func capture() async throws -> CGImage {
        guard CGPreflightScreenCaptureAccess() else {
            throw ObservationError.screenRecordingPermission
        }
        let content = try await SCShareableContent.excludingDesktopWindows(true, onScreenWindowsOnly: true)
        guard let window = content.windows.first(where: {
            $0.windowID == id && $0.owningApplication?.processID == pid
        }) else {
            throw ObservationError.windowMissingFromScreenCaptureKit(pid, id)
        }
        guard matchedWindows(pid: pid, application: application, windowLayer: windowLayer).contains(where: {
            $0.id == id && $0.element == element
        }) else {
            throw ObservationError.accessibilityWindowChanged(pid, id)
        }
        let filter = SCContentFilter(desktopIndependentWindow: window)
        let config = SCStreamConfiguration()
        config.width = max(1, Int(window.frame.width))
        config.height = max(1, Int(window.frame.height))
        config.showsCursor = false
        return try await SCScreenshotManager.captureImage(contentFilter: filter, configuration: config)
    }

    public static func writePNG(_ image: CGImage, to url: URL) throws {
        guard let png = CGImageDestinationCreateWithURL(url as CFURL, UTType.png.identifier as CFString, 1, nil) else {
            throw ObservationError.cannotWriteImage(url)
        }
        CGImageDestinationAddImage(png, image, nil)
        guard CGImageDestinationFinalize(png) else { throw ObservationError.cannotWriteImage(url) }
    }
}

private extension DesktopObservationRequest {
    func observation(in window: WindowObservation) -> DesktopObservation? {
        for selector in absent where window.find(id: selector.id, role: selector.role.accessibilityRole) != nil {
            return nil
        }
        var elements: [String: ObservedElement] = [:]
        for selector in required {
            guard let element = window.find(id: selector.id, role: selector.role.accessibilityRole) else {
                return nil
            }
            let text: String
            if selector.role == .textField {
                text = element.value ?? ""
            } else if let value = element.text {
                text = value
            } else {
                return nil
            }
            let bounds = element.bounds.flatMap { rect -> ObservationBounds? in
                guard !rect.isEmpty else { return nil }
                return ObservationBounds(
                    x: rect.minX,
                    y: rect.minY,
                    width: rect.width,
                    height: rect.height
                )
            }
            if selector.requireBounds && bounds == nil { return nil }
            let hasSelection = selector.role == .checkbox || selector.role == .radioButton
            let state = hasSelection ? element.checkboxState : nil
            if hasSelection && state == nil { return nil }
            elements[selector.id] = ObservedElement(
                text: text,
                bounds: bounds,
                state: state,
                enabled: attribute(element.element, kAXEnabledAttribute) as? Bool
            )
        }
        if let textChange,
           let element = elements[textChange.name],
           element.text == textChange.previous {
            return nil
        }
        return DesktopObservation(window: window.id, elements: elements)
    }
}

private extension DesktopObservationRequest {
    /// Sample the left border of each requested element in the window image.
    func sampleBorders(
        in observation: DesktopObservation,
        window: WindowObservation,
        image: CGImage
    ) -> DesktopObservation? {
        let origin = window.bounds ?? .zero
        var elements = observation.elements
        for selector in required {
            guard let sample = selector.border else { continue }
            guard let element = elements[selector.id], let bounds = element.bounds else { return nil }
            let x = Int((bounds.x - origin.minX).rounded()) + 1
            let y = Int((bounds.y - origin.minY + bounds.height / 2).rounded())
            guard let color = sampleColor(image: image, x: x, y: y) else { return nil }
            guard sample.colors.contains(where: { expected in
                zip(color, expected).allSatisfy { actual, value in
                    abs(Int(actual) - Int(value)) <= Int(sample.tolerance)
                }
            }) else {
                return nil
            }
            elements[selector.id] = ObservedElement(
                text: element.text,
                bounds: element.bounds,
                border: color,
                state: element.state,
                enabled: element.enabled
            )
        }
        return DesktopObservation(window: observation.window, elements: elements)
    }
}

private func sampleColor(image: CGImage, x: Int, y: Int) -> [UInt8]? {
    guard x >= 0, y >= 0, x < image.width, y < image.height,
          let cropped = image.cropping(to: CGRect(x: x, y: y, width: 1, height: 1)),
          let space = CGColorSpace(name: CGColorSpace.sRGB) else {
        return nil
    }
    var bytes = [UInt8](repeating: 0, count: 4)
    return bytes.withUnsafeMutableBytes { buffer -> [UInt8]? in
        guard let context = CGContext(
            data: buffer.baseAddress,
            width: 1,
            height: 1,
            bitsPerComponent: 8,
            bytesPerRow: 4,
            space: space,
            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
        ) else {
            return nil
        }
        context.draw(cropped, in: CGRect(x: 0, y: 0, width: 1, height: 1))
        return Array(UnsafeRawBufferPointer(buffer).prefix(3))
    }
}

// AccessKit returns Heading for a named title. Other applications can return AXHeading.
// Menu items also act as buttons during desktop inspection.
private func matchesAccessibilityRole(_ actual: String, expected: String) -> Bool {
    actual == expected
        || (expected == kAXStaticTextRole && (actual == "Heading" || actual == "AXHeading"))
        || (expected == kAXButtonRole && actual == kAXMenuItemRole)
}

private extension ElementRole {
    var accessibilityRole: String {
        switch self {
        case .text: kAXStaticTextRole
        case .image: kAXImageRole
        case .textField: kAXTextFieldRole
        case .button: kAXButtonRole
        case .checkbox: kAXCheckBoxRole
        case .radioButton: kAXRadioButtonRole
        }
    }
}

private extension PixelSample {
    func matches(_ image: CGImage) -> Bool {
        guard let cropped = image.cropping(
            to: CGRect(
                x: image.width * xPercent / 100,
                y: image.height * yPercent / 100,
                width: 1,
                height: 1
            )
        ), let space = CGColorSpace(name: CGColorSpace.sRGB) else {
            return false
        }
        var bytes = [UInt8](repeating: 0, count: 4)
        let actual = bytes.withUnsafeMutableBytes { buffer -> [UInt8]? in
            guard let context = CGContext(
                data: buffer.baseAddress,
                width: 1,
                height: 1,
                bitsPerComponent: 8,
                bytesPerRow: 4,
                space: space,
                bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
            ) else {
                return nil
            }
            context.draw(cropped, in: CGRect(x: 0, y: 0, width: 1, height: 1))
            return Array(UnsafeRawBufferPointer(buffer).prefix(3))
        }
        guard let actual else { return false }
        return colors.contains { expected in
            zip(actual, expected).allSatisfy { channel, value in
                abs(Int(channel) - Int(value)) <= tolerance
            }
        }
    }
}

public struct ElementObservation {
    fileprivate let element: AXUIElement

    public var value: String? {
        attribute(element, kAXValueAttribute) as? String
    }

    public var checkboxState: String? {
        guard let value = attribute(element, kAXValueAttribute) else { return nil }
        if let number = value as? NSNumber {
            switch number.intValue {
            case 0: return "unchecked"
            case 1: return "checked"
            case 2: return "indeterminate"
            default: return nil
            }
        }
        guard let text = value as? String else { return nil }
        switch text.lowercased() {
        case "true", "1", "on", "axvalueon", "kaxvalueon": return "checked"
        case "mixed", "indeterminate", "2", "axvaluemixed", "kaxvaluemixed":
            return "indeterminate"
        case "false", "0", "off", "axvalueoff", "kaxvalueoff": return "unchecked"
        default: return nil
        }
    }

    public var text: String? {
        for name in [kAXValueAttribute, kAXTitleAttribute, kAXDescriptionAttribute] {
            if let text = attribute(element, name) as? String, !text.isEmpty { return text }
        }
        return nil
    }

    public var bounds: CGRect? { elementBounds(element) }
}

private func matchedWindows(pid: pid_t, application: AXUIElement, windowLayer: Int) -> [WindowObservation] {
    let elements = attribute(application, kAXWindowsAttribute) as? [AXUIElement] ?? []
    let accessible = elements.compactMap { element -> AccessibleWindow? in
        guard let bounds = elementBounds(element) else { return nil }
        return AccessibleWindow(element: element, title: attribute(element, kAXTitleAttribute) as? String,
                                bounds: bounds)
    }
    let onscreen = onscreenWindows(pid: pid, layer: windowLayer)
    return accessible.compactMap { window in
        let candidates = onscreen.filter { $0.matches(window) }
        guard candidates.count == 1, let candidate = candidates.first,
              accessible.filter(candidate.matches).count == 1 else { return nil }
        return WindowObservation(
            pid: pid,
            id: candidate.id,
            element: window.element,
            application: application,
            windowLayer: windowLayer
        )
    }
}

private struct AccessibleWindow {
    let element: AXUIElement
    let title: String?
    let bounds: CGRect
}

private struct OnscreenWindow {
    let id: CGWindowID
    let title: String?
    let bounds: CGRect

    func matches(_ window: AccessibleWindow) -> Bool {
        let frame = window.bounds
        if let title, let axTitle = window.title,
           !title.isEmpty, !axTitle.isEmpty, title != axTitle { return false }
        // Window Server bounds can round fractional Accessibility positions.
        return zip([frame.minX, frame.minY, frame.maxX, frame.maxY],
                   [bounds.minX, bounds.minY, bounds.maxX, bounds.maxY])
            .allSatisfy { abs($0 - $1) <= 1 }
    }
}

private func onscreenWindows(pid: pid_t, layer: Int) -> [OnscreenWindow] {
    let info = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID)
        as? [[String: Any]] ?? []
    return info.compactMap { item in
        guard item[kCGWindowOwnerPID as String] as? pid_t == pid,
              item[kCGWindowLayer as String] as? Int == layer,
              let id = item[kCGWindowNumber as String] as? CGWindowID,
              let dictionary = item[kCGWindowBounds as String] as? NSDictionary,
              let bounds = CGRect(dictionaryRepresentation: dictionary) else { return nil }
        return OnscreenWindow(id: id, title: item[kCGWindowName as String] as? String, bounds: bounds)
    }
}

private func attribute(_ element: AXUIElement, _ name: String) -> CFTypeRef? {
    var value: CFTypeRef?
    guard AXUIElementCopyAttributeValue(element, name as CFString, &value) == .success else { return nil }
    return value
}

private func elementBounds(_ element: AXUIElement) -> CGRect? {
    guard let position = attribute(element, kAXPositionAttribute), CFGetTypeID(position) == AXValueGetTypeID(),
          let size = attribute(element, kAXSizeAttribute), CFGetTypeID(size) == AXValueGetTypeID() else {
        return nil
    }
    var origin = CGPoint.zero
    var dimensions = CGSize.zero
    guard AXValueGetValue(position as! AXValue, .cgPoint, &origin),
          AXValueGetValue(size as! AXValue, .cgSize, &dimensions) else { return nil }
    return CGRect(origin: origin, size: dimensions)
}
#endif
