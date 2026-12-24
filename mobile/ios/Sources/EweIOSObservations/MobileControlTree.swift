import Foundation

/// A control action supported by a mobile device host.
public enum MobileActionKind: String, Codable, Equatable, Hashable, Sendable {
  case click = "click"
  case typeText = "type-text"
  case scroll = "scroll"
  case toggle = "toggle"
  case activate = "activate"
}

/// Accessibility bounds in the host coordinate space.
public struct MobileControlBounds: Codable, Equatable, Sendable {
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

/// One discovered control node in the mobile accessibility hierarchy.
public struct MobileControlNodeReport: Codable, Equatable, Sendable {
  public let id: String
  public let parentId: String?
  public let authorId: String?
  public let accessibleLabel: String?
  public let role: String
  public let enabled: Bool?
  public let selected: Bool?
  public let checked: Bool?
  public let expanded: Bool?
  public let focused: Bool?
  public let hidden: Bool
  public let sensitive: Bool
  public let value: String?
  public let redactedValue: Bool
  public let bounds: MobileControlBounds?
  public let supportedActions: [MobileActionKind]

  public init(
    id: String,
    parentId: String? = nil,
    authorId: String? = nil,
    accessibleLabel: String? = nil,
    role: String,
    enabled: Bool? = nil,
    selected: Bool? = nil,
    checked: Bool? = nil,
    expanded: Bool? = nil,
    focused: Bool? = nil,
    hidden: Bool = false,
    sensitive: Bool = false,
    value: String? = nil,
    redactedValue: Bool = false,
    bounds: MobileControlBounds? = nil,
    supportedActions: [MobileActionKind] = []
  ) {
    let isSensitive = sensitive || Self.isSensitiveRole(role)
    self.id = id
    self.parentId = Self.nonEmpty(parentId)
    self.authorId = Self.nonEmpty(authorId)
    self.accessibleLabel = Self.nonEmpty(accessibleLabel)
    self.role = role
    self.enabled = enabled
    self.selected = selected
    self.checked = checked
    self.expanded = expanded
    self.focused = focused
    self.hidden = hidden
    self.sensitive = isSensitive
    self.value = isSensitive ? nil : value
    self.redactedValue = isSensitive ? true : redactedValue
    self.bounds = bounds
    self.supportedActions = supportedActions
  }

  /// Return true when a role holds private or secret user input.
  public static func isSensitiveRole(_ role: String) -> Bool {
    switch role.trimmingCharacters(in: .whitespacesAndNewlines).lowercased() {
    case "password",
      "secure-text-field",
      "secure_text_field",
      "secure-text-input",
      "xcuielementtypesecuretextfield":
      return true
    default:
      return false
    }
  }

  private static func nonEmpty(_ text: String?) -> String? {
    guard let text, !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
      return nil
    }
    return text
  }

  enum CodingKeys: String, CodingKey {
    case id
    case parentId = "parent_id"
    case authorId = "author_id"
    case accessibleLabel = "accessible_label"
    case role
    case enabled
    case selected
    case checked
    case expanded
    case focused
    case hidden
    case sensitive
    case value
    case redactedValue = "redacted_value"
    case bounds
    case supportedActions = "supported_actions"
  }

  public init(from decoder: Decoder) throws {
    let container = try decoder.container(keyedBy: CodingKeys.self)
    let id = try container.decode(String.self, forKey: .id)
    let parentId = try container.decodeIfPresent(String.self, forKey: .parentId)
    let authorId = try container.decodeIfPresent(String.self, forKey: .authorId)
    let accessibleLabel = try container.decodeIfPresent(String.self, forKey: .accessibleLabel)
    let role = try container.decode(String.self, forKey: .role)
    let enabled = try container.decodeIfPresent(Bool.self, forKey: .enabled)
    let selected = try container.decodeIfPresent(Bool.self, forKey: .selected)
    let checked = try container.decodeIfPresent(Bool.self, forKey: .checked)
    let expanded = try container.decodeIfPresent(Bool.self, forKey: .expanded)
    let focused = try container.decodeIfPresent(Bool.self, forKey: .focused)
    let hidden = try container.decodeIfPresent(Bool.self, forKey: .hidden) ?? false
    let sensitive = try container.decodeIfPresent(Bool.self, forKey: .sensitive) ?? false
    let value = try container.decodeIfPresent(String.self, forKey: .value)
    let redactedValue = try container.decodeIfPresent(Bool.self, forKey: .redactedValue) ?? false
    let bounds = try container.decodeIfPresent(MobileControlBounds.self, forKey: .bounds)
    let supportedActions =
      try container.decodeIfPresent([MobileActionKind].self, forKey: .supportedActions) ?? []
    self.init(
      id: id,
      parentId: parentId,
      authorId: authorId,
      accessibleLabel: accessibleLabel,
      role: role,
      enabled: enabled,
      selected: selected,
      checked: checked,
      expanded: expanded,
      focused: focused,
      hidden: hidden,
      sensitive: sensitive,
      value: value,
      redactedValue: redactedValue,
      bounds: bounds,
      supportedActions: supportedActions
    )
  }

  public func encode(to encoder: Encoder) throws {
    var container = encoder.container(keyedBy: CodingKeys.self)
    try container.encode(id, forKey: .id)
    try container.encodeIfPresent(parentId, forKey: .parentId)
    try container.encodeIfPresent(authorId, forKey: .authorId)
    try container.encodeIfPresent(accessibleLabel, forKey: .accessibleLabel)
    try container.encode(role, forKey: .role)
    try container.encodeIfPresent(enabled, forKey: .enabled)
    try container.encodeIfPresent(selected, forKey: .selected)
    try container.encodeIfPresent(checked, forKey: .checked)
    try container.encodeIfPresent(expanded, forKey: .expanded)
    try container.encodeIfPresent(focused, forKey: .focused)
    if hidden {
      try container.encode(true, forKey: .hidden)
    }
    let isSensitive = sensitive || Self.isSensitiveRole(role)
    if isSensitive {
      try container.encode(true, forKey: .sensitive)
      try container.encode(true, forKey: .redactedValue)
    } else {
      try container.encodeIfPresent(value, forKey: .value)
      if redactedValue {
        try container.encode(true, forKey: .redactedValue)
      }
    }
    try container.encodeIfPresent(bounds, forKey: .bounds)
    if !supportedActions.isEmpty {
      try container.encode(supportedActions, forKey: .supportedActions)
    }
  }
}

/// Complete mobile control hierarchy emitted by an iOS device observer.
public struct MobileControlTreeReport: Codable, Equatable, Sendable {
  public let device: String
  public let window: String
  public let scaleFactor: Double
  public let nodes: [MobileControlNodeReport]
  public let focusOrder: [String]

  public init(
    device: String = "ios",
    window: String,
    scaleFactor: Double = 1.0,
    nodes: [MobileControlNodeReport],
    focusOrder: [String] = []
  ) {
    self.device = device
    self.window = window
    self.scaleFactor = scaleFactor.isFinite && scaleFactor > 0.0 ? scaleFactor : 1.0
    self.nodes = nodes
    self.focusOrder = focusOrder
  }

  /// Encode this control tree into JavaScript Object Notation (JSON) bytes with sorted keys.
  public func encodeJSON() throws -> Data {
    let encoder = JSONEncoder()
    encoder.outputFormatting = [.sortedKeys]
    return try encoder.encode(self)
  }

  enum CodingKeys: String, CodingKey {
    case device
    case window
    case scaleFactor = "scale_factor"
    case nodes
    case focusOrder = "focus_order"
  }

  public init(from decoder: Decoder) throws {
    let container = try decoder.container(keyedBy: CodingKeys.self)
    let device = try container.decode(String.self, forKey: .device)
    let window = try container.decode(String.self, forKey: .window)
    let scaleFactor = try container.decodeIfPresent(Double.self, forKey: .scaleFactor) ?? 1.0
    let nodes = try container.decode([MobileControlNodeReport].self, forKey: .nodes)
    let focusOrder = try container.decodeIfPresent([String].self, forKey: .focusOrder) ?? []
    self.init(
      device: device,
      window: window,
      scaleFactor: scaleFactor,
      nodes: nodes,
      focusOrder: focusOrder
    )
  }

  public func encode(to encoder: Encoder) throws {
    var container = encoder.container(keyedBy: CodingKeys.self)
    try container.encode(device, forKey: .device)
    try container.encode(window, forKey: .window)
    try container.encode(scaleFactor, forKey: .scaleFactor)
    try container.encode(nodes, forKey: .nodes)
    if !focusOrder.isEmpty {
      try container.encode(focusOrder, forKey: .focusOrder)
    }
  }
}

#if os(iOS) && canImport(XCTest)
import XCTest

internal enum IOSControlTreeCapture {
  /// Capture the descendant accessibility hierarchy of one iOS window.
  @MainActor
  static func capture(
    window: XCUIElement,
    windowID: String,
    scaleFactor: Double
  ) throws -> MobileControlTreeReport {
    var nodes: [MobileControlNodeReport] = []
    var focusOrder: [String] = []
    let windowFrame = window.frame
    if let snapshot = try? window.snapshot() {
      appendSnapshot(
        snapshot,
        parentId: nil,
        windowFrame: windowFrame,
        nodes: &nodes,
        focusOrder: &focusOrder
      )
    } else {
      appendElement(
        window,
        parentId: nil,
        windowFrame: windowFrame,
        nodes: &nodes,
        focusOrder: &focusOrder
      )
    }
    return MobileControlTreeReport(
      device: "ios",
      window: windowID,
      scaleFactor: scaleFactor,
      nodes: nodes,
      focusOrder: focusOrder
    )
  }

  @MainActor
  private static func appendSnapshot(
    _ snapshot: XCUIElementSnapshot,
    parentId: String?,
    windowFrame: CGRect,
    nodes: inout [MobileControlNodeReport],
    focusOrder: inout [String]
  ) {
    let nodeId = "node-\(nodes.count)"
    let elementType = snapshot.elementType
    let role = roleName(for: elementType)
    let isSensitive = elementType == .secureTextField || MobileControlNodeReport.isSensitiveRole(role)
    let bounds = sanitizedBounds(snapshot.frame)
    let hidden = bounds == nil || (!windowFrame.isEmpty && !windowFrame.intersects(snapshot.frame))
    let label = preferredLabel(label: snapshot.label, title: snapshot.title)
    let value = isSensitive ? nil : stringValue(snapshot.value)
    let checked = checkedState(for: elementType, value: snapshot.value)
    let actions = supportedActions(for: elementType, enabled: snapshot.isEnabled)

    let node = MobileControlNodeReport(
      id: nodeId,
      parentId: parentId,
      authorId: snapshot.identifier,
      accessibleLabel: label,
      role: role,
      enabled: snapshot.isEnabled,
      selected: snapshot.isSelected,
      checked: checked,
      expanded: nil,
      focused: nil,
      hidden: hidden,
      sensitive: isSensitive,
      value: value,
      redactedValue: isSensitive,
      bounds: bounds,
      supportedActions: actions
    )
    nodes.append(node)
    if !hidden && snapshot.isEnabled && !actions.isEmpty {
      focusOrder.append(nodeId)
    }
    for child in snapshot.children {
      appendSnapshot(
        child,
        parentId: nodeId,
        windowFrame: windowFrame,
        nodes: &nodes,
        focusOrder: &focusOrder
      )
    }
  }

  @MainActor
  private static func appendElement(
    _ element: XCUIElement,
    parentId: String?,
    windowFrame: CGRect,
    nodes: inout [MobileControlNodeReport],
    focusOrder: inout [String]
  ) {
    guard element.exists else { return }
    let nodeId = "node-\(nodes.count)"
    let elementType = element.elementType
    let role = roleName(for: elementType)
    let isSensitive = elementType == .secureTextField || MobileControlNodeReport.isSensitiveRole(role)
    let frame = element.frame
    let bounds = sanitizedBounds(frame)
    let hidden = bounds == nil || (!windowFrame.isEmpty && !windowFrame.intersects(frame))
    let label = preferredLabel(label: element.label, title: element.title)
    let rawValue = isSensitive ? nil : element.value
    let value = isSensitive ? nil : stringValue(rawValue)
    let checked = checkedState(for: elementType, value: rawValue)
    let enabled = element.isEnabled
    let actions = supportedActions(for: elementType, enabled: enabled)

    let node = MobileControlNodeReport(
      id: nodeId,
      parentId: parentId,
      authorId: element.identifier,
      accessibleLabel: label,
      role: role,
      enabled: enabled,
      selected: element.isSelected,
      checked: checked,
      expanded: nil,
      focused: nil,
      hidden: hidden,
      sensitive: isSensitive,
      value: value,
      redactedValue: isSensitive,
      bounds: bounds,
      supportedActions: actions
    )
    nodes.append(node)
    if !hidden && enabled && !actions.isEmpty {
      focusOrder.append(nodeId)
    }
    for child in element.children(matching: .any).allElementsBoundByAccessibilityElement {
      appendElement(
        child,
        parentId: nodeId,
        windowFrame: windowFrame,
        nodes: &nodes,
        focusOrder: &focusOrder
      )
    }
  }

  private static func preferredLabel(label: String, title: String) -> String? {
    if !label.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
      return label
    }
    if !title.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
      return title
    }
    return nil
  }

  private static func stringValue(_ raw: Any?) -> String? {
    guard let raw else { return nil }
    if let text = raw as? String {
      return text.isEmpty ? nil : text
    }
    return nil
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

  private static func checkedState(for type: XCUIElement.ElementType, value: Any?) -> Bool? {
    guard type == .switch || type == .checkBox || type == .toggle || type == .radioButton else {
      return nil
    }
    if let flag = value as? Bool {
      return flag
    }
    if let number = value as? NSNumber {
      return number.intValue != 0
    }
    if let text = value as? String {
      switch text.trimmingCharacters(in: .whitespacesAndNewlines).lowercased() {
      case "1", "true", "on":
        return true
      case "0", "false", "off":
        return false
      default:
        return nil
      }
    }
    return nil
  }

  private static func supportedActions(
    for type: XCUIElement.ElementType,
    enabled: Bool
  ) -> [MobileActionKind] {
    guard enabled else { return [] }
    switch type {
    case .button, .link, .cell, .tab, .segmentedControl, .menuItem, .popUpButton:
      return [.click, .activate]
    case .textField, .secureTextField, .searchField, .textView:
      return [.click, .typeText]
    case .switch, .checkBox, .toggle, .radioButton:
      return [.click, .toggle]
    case .scrollView, .table, .collectionView, .outline, .webView:
      return [.scroll]
    default:
      return []
    }
  }

  private static func roleName(for type: XCUIElement.ElementType) -> String {
    switch type {
    case .application: return "XCUIElementTypeApplication"
    case .window: return "XCUIElementTypeWindow"
    case .group: return "XCUIElementTypeGroup"
    case .sheet: return "XCUIElementTypeSheet"
    case .drawer: return "XCUIElementTypeDrawer"
    case .alert: return "XCUIElementTypeAlert"
    case .dialog: return "XCUIElementTypeDialog"
    case .button: return "XCUIElementTypeButton"
    case .radioButton: return "XCUIElementTypeRadioButton"
    case .radioGroup: return "XCUIElementTypeRadioGroup"
    case .checkBox: return "XCUIElementTypeCheckBox"
    case .disclosureTriangle: return "XCUIElementTypeDisclosureTriangle"
    case .popUpButton: return "XCUIElementTypePopUpButton"
    case .comboBox: return "XCUIElementTypeComboBox"
    case .menuButton: return "XCUIElementTypeMenuButton"
    case .toolbarButton: return "XCUIElementTypeToolbarButton"
    case .popover: return "XCUIElementTypePopover"
    case .keyboard: return "XCUIElementTypeKeyboard"
    case .key: return "XCUIElementTypeKey"
    case .navigationBar: return "XCUIElementTypeNavigationBar"
    case .tabBar: return "XCUIElementTypeTabBar"
    case .tabGroup: return "XCUIElementTypeTabGroup"
    case .toolbar: return "XCUIElementTypeToolbar"
    case .statusBar: return "XCUIElementTypeStatusBar"
    case .table: return "XCUIElementTypeTable"
    case .tableRow: return "XCUIElementTypeTableRow"
    case .tableColumn: return "XCUIElementTypeTableColumn"
    case .outline: return "XCUIElementTypeOutline"
    case .outlineRow: return "XCUIElementTypeOutlineRow"
    case .browser: return "XCUIElementTypeBrowser"
    case .collectionView: return "XCUIElementTypeCollectionView"
    case .slider: return "XCUIElementTypeSlider"
    case .pageIndicator: return "XCUIElementTypePageIndicator"
    case .progressIndicator: return "XCUIElementTypeProgressIndicator"
    case .activityIndicator: return "XCUIElementTypeActivityIndicator"
    case .segmentedControl: return "XCUIElementTypeSegmentedControl"
    case .picker: return "XCUIElementTypePicker"
    case .pickerWheel: return "XCUIElementTypePickerWheel"
    case .switch: return "XCUIElementTypeSwitch"
    case .toggle: return "XCUIElementTypeToggle"
    case .link: return "XCUIElementTypeLink"
    case .image: return "XCUIElementTypeImage"
    case .icon: return "XCUIElementTypeIcon"
    case .searchField: return "XCUIElementTypeSearchField"
    case .scrollView: return "XCUIElementTypeScrollView"
    case .scrollBar: return "XCUIElementTypeScrollBar"
    case .staticText: return "XCUIElementTypeStaticText"
    case .textField: return "XCUIElementTypeTextField"
    case .secureTextField: return "XCUIElementTypeSecureTextField"
    case .datePicker: return "XCUIElementTypeDatePicker"
    case .textView: return "XCUIElementTypeTextView"
    case .menu: return "XCUIElementTypeMenu"
    case .menuItem: return "XCUIElementTypeMenuItem"
    case .menuBar: return "XCUIElementTypeMenuBar"
    case .menuBarItem: return "XCUIElementTypeMenuBarItem"
    case .map: return "XCUIElementTypeMap"
    case .webView: return "XCUIElementTypeWebView"
    case .cell: return "XCUIElementTypeCell"
    case .tab: return "XCUIElementTypeTab"
    case .other: return "XCUIElementTypeOther"
    default: return "XCUIElementTypeOther"
    }
  }
}
#endif
