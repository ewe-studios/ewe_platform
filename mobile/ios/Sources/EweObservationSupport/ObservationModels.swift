import Foundation

/// A named text change that an observer must detect.
public struct NamedTextChange: Sendable, Equatable {
  public let name: String
  public let previous: String

  public init(name: String, previous: String) {
    self.name = name
    self.previous = previous
  }
}

/// A request to observe named text and an optional update.
public struct NamedTextRequest: Sendable {
  public let names: [String]
  public let changing: NamedTextChange?

  public init(names: [String], changing: NamedTextChange? = nil) {
    self.names = names
    self.changing = changing
  }

  /// Check that names are present, unique, and include the requested change.
  public func validate() throws {
    guard !names.isEmpty else { throw ObservationValidationError.emptyNames }
    guard names.allSatisfy({ !$0.isEmpty }) else {
      throw ObservationValidationError.emptySelectorName
    }
    let uniqueNames = Set(names)
    guard uniqueNames.count == names.count else {
      throw ObservationValidationError.duplicateNames(
        names.filter { name in
          names.firstIndex(of: name) != names.lastIndex(of: name)
        }.reduce(into: []) { result, name in
          if !result.contains(name) { result.append(name) }
        })
    }
    if let changing, !uniqueNames.contains(changing.name) {
      throw ObservationValidationError.unknownChangeName(changing.name)
    }
  }
}

/// A named element role used by desktop window observers.
public enum ElementRole: String, Codable, Sendable {
  case text
  case image
  case textField = "text_field"
  case button
  case checkbox
  case radioButton = "radio_button"
}

/// Compare a sampled border pixel with accepted colors.
public struct BorderSample: Codable, Equatable, Sendable {
  public let colors: [[UInt8]]
  public let tolerance: UInt8

  public init(colors: [[UInt8]], tolerance: UInt8) {
    self.colors = colors
    self.tolerance = tolerance
  }
}

/// Select an element by its application-defined name and role.
public struct ElementSelector: Codable, Equatable, Sendable {
  public let id: String
  public let role: ElementRole
  public let requireBounds: Bool
  public let border: BorderSample?

  public init(id: String, role: ElementRole, requireBounds: Bool, border: BorderSample? = nil) {
    self.id = id
    self.role = role
    self.requireBounds = requireBounds
    self.border = border
  }

  enum CodingKeys: String, CodingKey {
    case id
    case role
    case requireBounds = "require_bounds"
    case border
  }
}

/// One input action before an observation.
public struct WindowStep: Decodable, Sendable {
  public enum Kind: String, Decodable, Sendable {
    case press
    case typeText = "type_text"
  }

  public let kind: Kind
  public let id: String?
  public let text: String?

  public init(kind: Kind, id: String? = nil, text: String? = nil) {
    self.kind = kind
    self.id = id
    self.text = text
  }
}

/// Wait for a named element to show different text.
public struct TextChange: Codable, Equatable, Sendable {
  public let name: String
  public let previous: String

  public init(name: String, previous: String) {
    self.name = name
    self.previous = previous
  }

  enum CodingKeys: String, CodingKey {
    case name = "id"
    case previous
  }
}

/// Compare one captured pixel with accepted red, green, and blue values.
public struct PixelSample: Codable, Equatable, Sendable {
  public let xPercent: Int
  public let yPercent: Int
  public let colors: [[UInt8]]
  public let tolerance: UInt8

  public init(xPercent: Int, yPercent: Int, colors: [[UInt8]], tolerance: UInt8) {
    self.xPercent = xPercent
    self.yPercent = yPercent
    self.colors = colors
    self.tolerance = tolerance
  }

  enum CodingKeys: String, CodingKey {
    case xPercent = "x_percent"
    case yPercent = "y_percent"
    case colors
    case tolerance
  }
}

/// A validated request for one desktop window observation.
public struct DesktopObservationRequest: Decodable, Sendable {
  public let window: UInt32?
  public let required: [ElementSelector]
  public let absent: [ElementSelector]
  public let textChange: TextChange?
  public let capture: String?
  public let pixels: [PixelSample]
  public let steps: [WindowStep]
  public let timeoutMillis: Int64

  public init(
    window: UInt32?,
    required: [ElementSelector],
    absent: [ElementSelector],
    textChange: TextChange?,
    capture: String?,
    pixels: [PixelSample],
    steps: [WindowStep] = [],
    timeoutMillis: Int64
  ) {
    self.window = window
    self.required = required
    self.absent = absent
    self.textChange = textChange
    self.capture = capture
    self.pixels = pixels
    self.steps = steps
    self.timeoutMillis = timeoutMillis
  }

  enum CodingKeys: String, CodingKey {
    case window
    case required
    case absent
    case textChange = "text_change"
    case capture
    case pixels
    case steps
    case timeoutMillis = "timeout_millis"
  }

  public init(from decoder: Decoder) throws {
    let values = try decoder.container(keyedBy: CodingKeys.self)
    window = try values.decodeIfPresent(UInt32.self, forKey: .window)
    required = try values.decode([ElementSelector].self, forKey: .required)
    absent = try values.decode([ElementSelector].self, forKey: .absent)
    textChange = try values.decodeIfPresent(TextChange.self, forKey: .textChange)
    capture = try values.decodeIfPresent(String.self, forKey: .capture)
    pixels = try values.decodeIfPresent([PixelSample].self, forKey: .pixels) ?? []
    steps = try values.decodeIfPresent([WindowStep].self, forKey: .steps) ?? []
    timeoutMillis = try values.decode(Int64.self, forKey: .timeoutMillis)
  }

  /// Check the selectors, update condition, pixel coordinates, and timeout.
  public func validate() throws {
    guard timeoutMillis > 0 else { throw ObservationValidationError.invalidTimeout }
    let requiredNames = try uniqueSelectorNames(required)
    let absentNames = try uniqueSelectorNames(absent)
    if let conflict = requiredNames.intersection(absentNames).sorted().first {
      throw ObservationValidationError.conflictingSelector(conflict)
    }
    if let textChange, !requiredNames.contains(textChange.name) {
      throw ObservationValidationError.unknownChangeName(textChange.name)
    }
    for sample in pixels {
      guard (0..<100).contains(sample.xPercent), (0..<100).contains(sample.yPercent) else {
        throw ObservationValidationError.invalidPixelCoordinate(sample.xPercent, sample.yPercent)
      }
      guard !sample.colors.isEmpty, sample.colors.allSatisfy({ $0.count == 3 }) else {
        throw ObservationValidationError.invalidPixelColor
      }
    }
  }

  private func uniqueSelectorNames(_ selectors: [ElementSelector]) throws -> Set<String> {
    var names = Set<String>()
    for selector in selectors {
      guard !selector.id.isEmpty else { throw ObservationValidationError.emptySelectorName }
      guard names.insert(selector.id).inserted else {
        throw ObservationValidationError.duplicateSelector(selector.id)
      }
    }
    return names
  }
}

/// A bounds value shared by Apple observation adapters.
public struct ObservationBounds: Codable, Equatable, Sendable {
  public let x: Double
  public let y: Double
  public let width: Double
  public let height: Double

  public init(x: Double, y: Double, width: Double, height: Double) {
    self.x = x
    self.y = y
    self.width = width
    self.height = height
  }
}

/// A named text value returned by a window observer.
public struct ObservedElement: Codable, Equatable, Sendable {
  public let text: String
  public let bounds: ObservationBounds?
  public let border: [UInt8]?
  public let state: String?
  public let enabled: Bool?

  public init(
    text: String, bounds: ObservationBounds?, border: [UInt8]? = nil, state: String? = nil,
    enabled: Bool? = nil
  ) {
    self.text = text
    self.bounds = bounds
    self.border = border
    self.state = state
    self.enabled = enabled
  }
}

/// Values measured in one native desktop window.
public struct DesktopObservation: Codable, Equatable, Sendable {
  public let window: UInt32
  public let elements: [String: ObservedElement]

  public init(window: UInt32, elements: [String: ObservedElement]) {
    self.window = window
    self.elements = elements
  }
}

/// A validation failure for a named observation request.
public enum ObservationValidationError: Error, Equatable {
  case emptyNames
  case duplicateNames([String])
  case unknownChangeName(String)
  case emptySelectorName
  case duplicateSelector(String)
  case conflictingSelector(String)
  case invalidTimeout
  case invalidPixelCoordinate(Int, Int)
  case invalidPixelColor
}
