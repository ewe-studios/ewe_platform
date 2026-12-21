// Compile this entry point with the macOS observer to access its native window handles.
private struct CollectionRequest: Decodable {
    struct Group: Decodable {
        let id_prefix: String
        let role: ElementRole
    }
    let collect: [Group]
}

private struct Measurement: Encodable {
    let role: ElementRole
    let value: ObservedElement

    enum CodingKeys: CodingKey { case role }

    func encode(to encoder: Encoder) throws {
        try value.encode(to: encoder)
        var fields = encoder.container(keyedBy: CodingKeys.self)
        try fields.encode(role, forKey: .role)
    }
}

private struct ResultWindow: Encodable {
    let window: CGWindowID
    let window_bounds: ObservationBounds?
    var elements: [String: Measurement]

    init(_ result: DesktopObservation, required: [ElementSelector], frame: CGRect?) {
        window_bounds = frame.map { ObservationBounds(x: $0.minX, y: $0.minY, width: $0.width, height: $0.height) }
        window = result.window
        elements = [:]
        for selector in required {
            if let value = result.elements[selector.id] {
                elements[selector.id] = Measurement(role: selector.role, value: value)
            }
        }
    }

    mutating func collect(_ groups: [CollectionRequest.Group], in source: WindowObservation) throws {
        let changed = ObservationError.accessibilityWindowChanged(source.pid, source.id)
        guard let frame = window_bounds else { throw changed }
        let viewport = CGRect(x: frame.x, y: frame.y, width: frame.width, height: frame.height)
        var pending = [source.element]
        var visited = Set<AXUIElement>()
        var identifiers = Set<String>()
        while let item = pending.popLast() {
            guard visited.insert(item).inserted else { continue }
            var children: CFTypeRef?
            switch AXUIElementCopyAttributeValue(item, kAXChildrenAttribute as CFString, &children) {
            case .success:
                guard let nodes = children as? [AXUIElement] else { throw changed }
                pending.append(contentsOf: nodes)
            case .attributeUnsupported, .noValue: break
            default: throw changed
            }
            guard let id = attribute(item, kAXIdentifierAttribute) as? String, !id.isEmpty,
                  let role = attribute(item, kAXRoleAttribute) as? String,
                  let group = groups.first(where: {
                      matchesAccessibilityRole(role, expected: $0.role.accessibilityRole) && id.hasPrefix($0.id_prefix)
                  }),
                  let rect = elementBounds(item), !rect.isEmpty, viewport.intersects(rect)
            else { continue }
            guard identifiers.insert(id).inserted,
                  elements[id] == nil || elements[id]?.role == group.role else {
                throw ObservationValidationError.duplicateSelector(id)
            }
            if elements[id] != nil { continue }
            let node = ElementObservation(element: item)
            let selectable = group.role == .checkbox || group.role == .radioButton
            let state = selectable ? node.checkboxState : nil
            if selectable && state == nil { throw changed }
            let text = group.role == .textField ? node.value : node.text
            elements[id] = Measurement(role: group.role, value: ObservedElement(
                text: text ?? "",
                bounds: ObservationBounds(x: rect.minX, y: rect.minY, width: rect.width, height: rect.height),
                state: state,
                enabled: attribute(item, kAXEnabledAttribute) as? Bool
            ))
        }
    }
}

private extension ApplicationObservation {
    func inspect(_ request: DesktopObservationRequest, groups: [CollectionRequest.Group]) async throws -> ResultWindow {
        try request.validate()
        guard windowLayer == 0 || request.steps.isEmpty else { throw ObservationError.popupInputUnavailable }
        let timeout = Duration.milliseconds(request.timeoutMillis)
        var selected = request.window
        if !request.steps.isEmpty {
            let window = try await waitForWindow(id: selected, timeout: timeout) { $0 }
            selected = window.id
            try perform(request.steps, in: window)
        }
        return try await waitForWindow(id: selected, timeout: timeout) { window in
            guard selected == nil || selected == window.id,
                  var result = request.observation(in: window) else { return nil }
            let border = request.required.contains { $0.border != nil }
            if request.capture != nil || !request.pixels.isEmpty || border {
                let image: CGImage
                do {
                    image = try await window.capture()
                } catch ObservationError.accessibilityWindowChanged {
                    selected = window.id
                    return nil
                }
                guard request.pixels.allSatisfy({ $0.matches(image) }),
                      let sampled = request.sampleBorders(in: result, window: window, image: image)
                else { return nil }
                result = sampled
                if let path = request.capture {
                    try WindowObservation.writePNG(image, to: URL(fileURLWithPath: path))
                }
            }
            var output = ResultWindow(result, required: request.required, frame: window.bounds)
            if !groups.isEmpty { try output.collect(groups, in: window) }
            return output
        }
    }
}

let arguments = CommandLine.arguments
let popupPanel = arguments.count == 4 && arguments[3] == "--popup-panel"
guard arguments.count == 3 || popupPanel, let pid = Int32(arguments[1]) else {
    exit(EXIT_FAILURE)
}
do {
    let data = try Data(contentsOf: URL(fileURLWithPath: arguments[2]))
    let request = try JSONDecoder().decode(DesktopObservationRequest.self, from: data)
    let groups = try JSONDecoder().decode(CollectionRequest.self, from: data)
    let application = try ApplicationObservation(pid: pid, popupPanel: popupPanel)
    let observation = try await application.inspect(request, groups: groups.collect)
    FileHandle.standardOutput.write(try JSONEncoder().encode(observation))
} catch {
    FileHandle.standardError.write(Data("Cannot observe the desktop window: \(error)\n".utf8))
    exit(EXIT_FAILURE)
}
