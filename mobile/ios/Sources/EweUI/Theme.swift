import Foundation
import SwiftUI

/// Visual design system preset for native screens.
public enum EweDesignStyle: String, CaseIterable, Sendable {
  /// Native Apple iOS Human Interface Guidelines (HIG) surfaces, colors, and controls.
  case appleIOS = "iOS"
  /// Desktop GPUIKit flat surfaces, hairline borders, and hex palette.
  case gpuiKit = "GPUIKit"
}

private struct DesignStyleKey: EnvironmentKey {
  #if os(iOS)
    static let defaultValue: EweDesignStyle = .appleIOS
  #else
    static let defaultValue: EweDesignStyle = .gpuiKit
  #endif
}

public extension EnvironmentValues {
  var eweDesignStyle: EweDesignStyle {
    get { self[DesignStyleKey.self] }
    set { self[DesignStyleKey.self] = newValue }
  }
}

/// Length value parsed from a theme token.
enum ThemeDimension: Equatable, Sendable {
  case points(CGFloat)
  case percent(CGFloat)
}

/// Container axis parsed from a theme layout token.
enum ThemeLayoutAxis: Equatable, Sendable {
  case horizontal
  case vertical
}

/// Main-axis alignment parsed from justify-content.
enum ThemeJustify: String, Equatable, Sendable {
  case start
  case center
  case end
  case spaceBetween = "space-between"
  case spaceAround = "space-around"
}

/// Cross-axis alignment parsed from align-items or align-self.
enum ThemeAlign: String, Equatable, Sendable {
  case start
  case center
  case end
  case stretch
}

/// Flex direction parsed from flex-direction.
enum ThemeFlexDirection: String, Equatable, Sendable {
  case row
  case rowReverse = "row-reverse"
  case column
  case columnReverse = "column-reverse"
}

/// Border stroke pattern parsed from border-style.
enum ThemeBorderStyle: String, Equatable, Sendable {
  case solid
  case dashed
}

/// Positioning mode parsed from position.
enum ThemePosition: String, Equatable, Sendable {
  case absoluteFill = "absolute-fill"
  case absoluteBottom = "absolute-bottom"
  case absoluteEnd = "absolute-end"
  case absoluteStart = "absolute-start"
  case absoluteTopStart = "absolute-top-start"
  case absoluteBottomEnd = "absolute-bottom-end"
  case toast = "toast"

  var isAbsoluteOverlay: Bool {
    self != .toast
  }
}

/// Drop shadow preset parsed from box-shadow.
enum ThemeShadow: String, Equatable, Sendable {
  case small
  case medium
  case dialog
}

/// Four-corner radius values in cascading style sheets (CSS) order.
struct ThemeCornerRadii: Equatable, Sendable {
  var topLeading: CGFloat = 0
  var topTrailing: CGFloat = 0
  var bottomTrailing: CGFloat = 0
  var bottomLeading: CGFloat = 0

  var isZero: Bool {
    topLeading == 0 && topTrailing == 0 && bottomTrailing == 0 && bottomLeading == 0
  }

  var uniform: CGFloat? {
    guard topLeading == topTrailing, topLeading == bottomTrailing, topLeading == bottomLeading else {
      return nil
    }
    return topLeading
  }

  var rectangleRadii: RectangleCornerRadii {
    RectangleCornerRadii(
      topLeading: topLeading,
      bottomLeading: bottomLeading,
      bottomTrailing: bottomTrailing,
      topTrailing: topTrailing
    )
  }
}

/// Edge values for padding or margin.
struct ThemeEdgeInsets: Equatable, Sendable {
  var top: CGFloat = 0
  var leading: CGFloat = 0
  var bottom: CGFloat = 0
  var trailing: CGFloat = 0

  var isZero: Bool {
    top == 0 && leading == 0 && bottom == 0 && trailing == 0
  }

  var swiftUI: EdgeInsets {
    EdgeInsets(top: top, leading: leading, bottom: bottom, trailing: trailing)
  }
}

/// Typed style tokens resolved from utility classes for one appearance.
struct ResolvedStyle: Equatable {
  var layout: ThemeLayoutAxis?
  var layoutNarrow: ThemeLayoutAxis?
  var layoutBelowWide: ThemeLayoutAxis?
  var scrollHorizontal = false
  var hideBelowWide = false
  var hideWide = false
  var gridColumns: Int?
  var flexDirection: ThemeFlexDirection?
  var flexWrap = false
  var flexGrow: CGFloat?
  var flexShrink: CGFloat?
  var flexBasis: CGFloat?
  var gap: CGFloat?
  var buttonStyle: String?
  var buttonIcon: String?
  var buttonSymbol: String?
  var menuCheckedSymbol: String?

  var padding = ThemeEdgeInsets()
  var hasPadding = false
  var margin = ThemeEdgeInsets()
  var hasMargin = false

  var width: ThemeDimension?
  var height: ThemeDimension?
  var minWidth: CGFloat?
  var minHeight: CGFloat?
  var maxWidth: ThemeDimension?
  var maxHeight: ThemeDimension?
  var fillWidth = false
  var fillHeight = false

  var justifyContent: ThemeJustify?
  var alignItems: ThemeAlign?
  var alignSelf: ThemeAlign?

  var color: Color?
  var background: Color?
  var backgroundIsTransparent = false
  var keepButtonPalette = false
  var accentColor: Color?
  var drawingColor: Color?
  var drawingGridColor: Color?
  var plotGridIntervals: Int = 0
  var plotGridDashed: Bool = false
  var plotGridTop: CGFloat = 0
  var plotGridBottom: CGFloat = 0
  var plotGridVertical: Bool = false
  var plotGridAxis: Int? = nil
  var plotGridColor: Color?
  var plotGridAxisColor: Color?
  var plotStrokeWidth: CGFloat?
  var plotDotRadius: CGFloat?
  var plotInsetLeft: CGFloat = 0
  var plotInsetTop: CGFloat = 0
  var plotInsetBottom: CGFloat = 0
  var barCorners: String?
  var barRadius: CGFloat = 0
  var barGradient: String?
  var barEndColor: Color?
  var ribbonAlpha: Double?
  var ribbonFadedAlpha: Double?
  var stackBandLimit: CGFloat?
  var flowTextColor: Color?
  var flowMutedColor: Color?
  var flowGrowthColor: Color?
  var flowDeclineColor: Color?
  var placeholderColor: Color?
  var caretColor: Color?

  var borderColor: Color?
  var borderWidth: CGFloat?
  var borderTopWidth: CGFloat?
  var borderRightWidth: CGFloat?
  var borderBottomWidth: CGFloat?
  var borderLeftWidth: CGFloat?
  var borderStyle: ThemeBorderStyle = .solid
  var borderRadius = ThemeCornerRadii()

  var fontSize: CGFloat?
  var fontWeight: Font.Weight?
  var fontFamily: String?
  var tabularNums = false
  var lineHeight: CGFloat?
  var letterSpacing: CGFloat?
  var textAlign: TextAlignment?
  var textEllipsis = false
  var underline = false

  var opacity: Double?
  var overflowHidden = false
  var visuallyHidden = false
  var position: ThemePosition?
  var top: CGFloat?
  var right: CGFloat?
  var bottom: CGFloat?
  var left: CGFloat?
  var objectFitCover = false
  var pressShadow = false
  var carouselArrowOffset: CGFloat?
  var shadow: ThemeShadow?

  var isToast: Bool {
    position == .toast
  }

  var hasSideBorder: Bool {
    (borderTopWidth ?? 0) > 0 || (borderRightWidth ?? 0) > 0
      || (borderBottomWidth ?? 0) > 0 || (borderLeftWidth ?? 0) > 0
  }
}

/// Colors, fonts, and named utilities for one screen.
public struct EweTheme {
  public var colors: [UInt32: Color]
  public var fonts: [UInt32: Font]
  private var utilities: [String: [String: [String]]] = [:]

  public init(colors: [UInt32: Color] = [:], fonts: [UInt32: Font] = [:]) {
    self.colors = colors
    self.fonts = fonts
  }

  /// Load the data from GeneratedTheme.native_manifest in the Rust application.
  public init(manifest: Data, colors: [UInt32: Color] = [:], fonts: [UInt32: Font] = [:]) throws {
    self.init(colors: colors, fonts: fonts)
    utilities = try JSONDecoder().decode([String: [String: [String]]].self, from: manifest)
  }

  /// Load a named JavaScript Object Notation (JSON) manifest from a bundle.
  public init(
    resource name: String,
    bundle: Bundle = .main,
    subdirectory: String? = nil,
    colors: [UInt32: Color] = [:],
    fonts: [UInt32: Font] = [:]
  ) throws {
    guard let url = bundle.url(
      forResource: name,
      withExtension: "json",
      subdirectory: subdirectory
    ) else {
      throw ThemeResourceError.missing(name)
    }
    try self.init(manifest: Data(contentsOf: url), colors: colors, fonts: fonts)
  }

  /// Resolve raw supported key-value pairs for the utility classes.
  func values(_ classes: String, dark: Bool) -> [String: String] {
    var values: [String: String] = [:]
    let words = classes.split(whereSeparator: { $0.isWhitespace })
    for specific in [false, true] {
      for word in words where word.hasPrefix("ios-") == specific {
        let name = specific ? String(word.dropFirst(4)) : String(word)
        for (key, pair) in utilities[name] ?? [:] where pair.count == 2 {
          let value = pair[dark ? 1 : 0]
          if Self.supports(key, value) {
            values[key] = value
          }
        }
      }
    }
    return values
  }

  /// Resolve typed layout and visual tokens for the utility classes.
  func resolve(_ classes: String, dark: Bool, compact: Bool = false) -> ResolvedStyle {
    let raw = values(classes, dark: dark)
    var style = ResolvedStyle()

    if let value = raw["layout"] {
      style.layout = value == "horizontal" ? .horizontal : .vertical
    }
    if let value = raw["layout-below-wide"] {
      style.layoutBelowWide = value == "horizontal" ? .horizontal : .vertical
      if compact {
        style.layout = style.layoutBelowWide
      }
    }
    if let value = raw["layout-narrow"] {
      style.layoutNarrow = value == "horizontal" ? .horizontal : .vertical
      if compact {
        style.layout = style.layoutNarrow
      }
    }
    style.scrollHorizontal = raw["scroll-direction"] == "horizontal"
    style.hideBelowWide = raw["hide-below-wide"] == "true"
    style.hideWide = raw["hide-wide"] == "true"
    if let columns = raw["grid-columns"].flatMap(Int.init), columns > 0 {
      style.gridColumns = columns
    }
    style.buttonStyle = raw["button-style"]
    style.buttonIcon = raw["button-icon"]
    style.buttonSymbol = raw["button-symbol"]
    style.menuCheckedSymbol = raw["menu-checked-symbol"]
    if let value = raw["flex-direction"] {
      style.flexDirection = ThemeFlexDirection(rawValue: value)
    }
    style.flexWrap = raw["flex-wrap"] == "wrap"
    style.flexGrow = raw["flex-grow"].flatMap(Self.nonNegativeNumber)
    style.flexShrink = raw["flex-shrink"].flatMap(Self.nonNegativeNumber)
    style.flexBasis = raw["flex-basis"].flatMap(Self.length)
    style.gap = raw["gap"].flatMap(Self.length)

    applyPadding(raw, compact: compact, to: &style)
    applyMargin(raw, to: &style)

    style.width = raw["width"].flatMap(Self.dimension)
    if style.width == nil, let percent = raw["width-percent"].flatMap(Self.percentNumber) {
      style.width = .percent(percent)
    }
    style.height = raw["height"].flatMap(Self.dimension)
    style.minWidth = raw["min-width"].flatMap(Self.length)
    style.minHeight = raw["min-height"].flatMap(Self.length)
    style.maxWidth = raw["max-width"].flatMap(Self.dimension)
    style.maxHeight = raw["max-height"].flatMap(Self.dimension)
    style.fillWidth = raw["fill-width"] == "true"
    style.fillHeight = raw["fill-height"] == "true"

    style.justifyContent = raw["justify-content"].flatMap(ThemeJustify.init(rawValue:))
    style.alignItems = raw["align-items"].flatMap(ThemeAlign.init(rawValue:))
    style.alignSelf = raw["align-self"].flatMap(ThemeAlign.init(rawValue:))

    style.color = raw["color"].flatMap(Self.color)
    if let bgRaw = raw["background"] {
      style.background = Self.color(bgRaw)
      style.backgroundIsTransparent = Self.isTransparentColor(bgRaw)
    }
    style.keepButtonPalette = raw["keep-button-palette"] == "true"
    style.accentColor = raw["accent-color"].flatMap(Self.color)
    style.drawingColor = raw["drawing-color"].flatMap(Self.color)
    style.drawingGridColor = raw["drawing-grid-color"].flatMap(Self.color)
    style.plotGridIntervals = raw["plot-grid-intervals"].flatMap(Self.length).map { Int($0) } ?? 0
    style.plotGridDashed = raw["plot-grid-dashed"] == "true"
    style.plotGridTop = raw["plot-grid-top"].flatMap(Self.length) ?? 0
    style.plotGridBottom = raw["plot-grid-bottom"].flatMap(Self.length) ?? 0
    style.plotGridVertical = raw["plot-grid-direction"] == "vertical"
    style.plotGridAxis = raw["plot-grid-axis"].flatMap(Self.length).map { Int($0) }
    style.plotGridColor = raw["plot-grid-color"].flatMap(Self.color)
    style.plotGridAxisColor = raw["plot-grid-axis-color"].flatMap(Self.color) ?? style.plotGridColor
    style.plotStrokeWidth = raw["plot-stroke-width"].flatMap(Self.length)
    style.plotDotRadius = raw["plot-dot-radius"].flatMap(Self.length)
    style.plotInsetLeft = raw["plot-inset-left"].flatMap(Self.length) ?? 0
    style.plotInsetTop = raw["plot-inset-top"].flatMap(Self.length) ?? 0
    style.plotInsetBottom = raw["plot-inset-bottom"].flatMap(Self.length) ?? 0
    style.barCorners = raw["bar-corners"]
    style.barRadius = raw["bar-radius"].flatMap(Self.length) ?? 0
    style.barGradient = raw["bar-gradient"]
    style.barEndColor = raw["bar-end-color"].flatMap(Self.color)
    style.ribbonAlpha = raw["ribbon-alpha"].flatMap(Self.length).map { Double($0) }
    style.ribbonFadedAlpha = raw["ribbon-faded-alpha"].flatMap(Self.length).map { Double($0) }
    style.stackBandLimit = raw["stack-band-limit"].flatMap(Self.length)
    style.flowTextColor = raw["flow-text-color"].flatMap(Self.color)
    style.flowMutedColor = raw["flow-muted-color"].flatMap(Self.color)
    style.flowGrowthColor = raw["flow-growth-color"].flatMap(Self.color)
    style.flowDeclineColor = raw["flow-decline-color"].flatMap(Self.color)
    style.placeholderColor = raw["placeholder-color"].flatMap(Self.color)
    style.caretColor = raw["caret-color"].flatMap(Self.color)

    style.borderColor = raw["border-color"].flatMap(Self.color)
    style.borderWidth = raw["border-width"].flatMap(Self.length)
    style.borderTopWidth = raw["border-top-width"].flatMap(Self.length)
    style.borderRightWidth = raw["border-right-width"].flatMap(Self.length)
    style.borderBottomWidth = raw["border-bottom-width"].flatMap(Self.length)
    style.borderLeftWidth = raw["border-left-width"].flatMap(Self.length)
    if let borderStyle = raw["border-style"].flatMap(ThemeBorderStyle.init(rawValue:)) {
      style.borderStyle = borderStyle
    }
    if let radii = raw["border-radius"].flatMap(Self.cornerRadii) {
      style.borderRadius = radii
    }
    if let topRadius = raw["border-radius-top"].flatMap(Self.length) {
      style.borderRadius.topLeading = topRadius
      style.borderRadius.topTrailing = topRadius
    }

    style.fontSize = raw["font-size"].flatMap(Self.length)
    if compact, let narrowFontSize = raw["font-size-narrow"].flatMap(Self.length) {
      style.fontSize = narrowFontSize
    }
    style.fontWeight = raw["font-weight"].flatMap(Self.fontWeight)
    style.fontFamily = raw["font-family"]
    style.tabularNums = raw["font-variant-numeric"] == "tabular-nums"
    style.lineHeight = raw["line-height"].flatMap(Self.length)
    style.letterSpacing = raw["letter-spacing"].flatMap(Self.signedLength)
    style.textAlign = raw["text-align"].flatMap(Self.textAlignment)
    style.textEllipsis = raw["text-overflow"] == "ellipsis"
    style.underline = raw["underline"] == "true"

    style.opacity = raw["opacity"].flatMap(Self.opacity)
    style.overflowHidden = raw["overflow"] == "hidden"
    style.visuallyHidden = raw["visually-hidden"] == "true"
    style.position = raw["position"].flatMap(ThemePosition.init(rawValue:))
    style.top = raw["top"].flatMap(Self.signedLength)
    style.right = raw["right"].flatMap(Self.signedLength)
    style.bottom = raw["bottom"].flatMap(Self.signedLength)
    style.left = raw["left"].flatMap(Self.signedLength)
    style.objectFitCover = raw["object-fit"] == "cover"
    style.pressShadow = raw["press-shadow"] == "true"
    style.carouselArrowOffset = raw["carousel-arrow-offset"].flatMap(Self.signedLength)
    style.shadow = raw["box-shadow"].flatMap(ThemeShadow.init(rawValue:))
    let classTokens = classes.split(whereSeparator: { $0.isWhitespace })
    Self.applyBadgeTokens(&style, classTokens: classTokens)
    Self.applyJoinedEdgeTokens(&style, classTokens: classTokens)
    Self.applyDynamicColorFill(&style, classTokens: classTokens, dark: dark)
    return style
  }

  private func applyPadding(_ raw: [String: String], compact: Bool = false, to style: inout ResolvedStyle) {
    if let all = raw["padding"].flatMap(Self.length) {
      style.padding = ThemeEdgeInsets(top: all, leading: all, bottom: all, trailing: all)
      style.hasPadding = true
    }
    if compact, let narrow = raw["padding-narrow"].flatMap(Self.length) {
      style.padding = ThemeEdgeInsets(top: narrow, leading: narrow, bottom: narrow, trailing: narrow)
      style.hasPadding = true
    }
    if let horizontal = (raw["padding-horizontal"] ?? raw["padding-x"]).flatMap(Self.length) {
      style.padding.leading = horizontal
      style.padding.trailing = horizontal
      style.hasPadding = true
    }
    if let vertical = (raw["padding-vertical"] ?? raw["padding-y"]).flatMap(Self.length) {
      style.padding.top = vertical
      style.padding.bottom = vertical
      style.hasPadding = true
    }
    if let top = raw["padding-top"].flatMap(Self.length) {
      style.padding.top = top
      style.hasPadding = true
    }
    if let bottom = raw["padding-bottom"].flatMap(Self.length) {
      style.padding.bottom = bottom
      style.hasPadding = true
    }
    if let left = raw["padding-left"].flatMap(Self.length) {
      style.padding.leading = left
      style.hasPadding = true
    }
    if let right = raw["padding-right"].flatMap(Self.length) {
      style.padding.trailing = right
      style.hasPadding = true
    }
  }

  private func applyMargin(_ raw: [String: String], to style: inout ResolvedStyle) {
    if let all = raw["margin"].flatMap(Self.signedLength) {
      style.margin = ThemeEdgeInsets(top: all, leading: all, bottom: all, trailing: all)
      style.hasMargin = true
    }
    if let horizontal = raw["margin-horizontal"].flatMap(Self.signedLength) {
      style.margin.leading = horizontal
      style.margin.trailing = horizontal
      style.hasMargin = true
    }
    if let vertical = raw["margin-vertical"].flatMap(Self.signedLength) {
      style.margin.top = vertical
      style.margin.bottom = vertical
      style.hasMargin = true
    }
    if let top = raw["margin-top"].flatMap(Self.signedLength) {
      style.margin.top = top
      style.hasMargin = true
    }
    if let bottom = raw["margin-bottom"].flatMap(Self.signedLength) {
      style.margin.bottom = bottom
      style.hasMargin = true
    }
    if let left = (raw["margin-left"] ?? raw["margin-inline-start"]).flatMap(Self.signedLength) {
      style.margin.leading = left
      style.hasMargin = true
    }
    if let right = raw["margin-right"].flatMap(Self.signedLength) {
      style.margin.trailing = right
      style.hasMargin = true
    }
  }

  private static func supports(_ property: String, _ value: String) -> Bool {
    switch property {
    case "color", "background", "border-color", "accent-color", "drawing-color",
      "drawing-grid-color", "plot-grid-color", "plot-grid-axis-color", "bar-end-color",
      "flow-text-color", "flow-muted-color", "flow-growth-color", "flow-decline-color",
      "placeholder-color", "caret-color", "hover-background", "active-background",
      "top-rule-color":
      color(value) != nil
    case "plot-grid-intervals", "plot-grid-top", "plot-grid-bottom", "plot-grid-axis",
      "plot-stroke-width", "plot-dot-radius",
      "plot-inset-left", "plot-inset-top", "plot-inset-bottom",
      "bar-radius", "ribbon-alpha", "ribbon-faded-alpha", "stack-band-limit":
      length(value) != nil
    case "plot-grid-dashed":
      value == "true" || value == "false"
    case "plot-grid-direction":
      value == "horizontal" || value == "vertical"
    case "bar-corners":
      value == "top" || value == "all"
    case "bar-gradient":
      value == "across" || value == "down" || value == "diagonal"
    case "padding", "padding-narrow", "padding-top", "padding-bottom", "padding-left", "padding-right",
      "padding-horizontal", "padding-vertical", "padding-x", "padding-y",
      "gap", "border-width", "border-top-width", "border-right-width", "border-bottom-width",
      "border-left-width", "border-radius-top", "font-size", "font-size-narrow", "line-height",
      "min-width", "min-height", "flex-basis", "top-rule-width":
      length(value) != nil
    case "margin", "margin-top", "margin-bottom", "margin-left", "margin-right",
      "margin-horizontal", "margin-vertical", "margin-inline-start",
      "letter-spacing", "top", "right", "bottom", "left", "carousel-arrow-offset":
      signedLength(value) != nil
    case "width", "height", "max-width", "max-height":
      dimension(value) != nil
    case "width-percent":
      percentNumber(value) != nil
    case "border-radius":
      cornerRadii(value) != nil
    case "border-style":
      ThemeBorderStyle(rawValue: value) != nil
    case "font-weight":
      fontWeight(value) != nil
    case "font-family":
      !value.trimmingCharacters(in: .whitespaces).isEmpty
    case "font-variant-numeric":
      value == "tabular-nums"
    case "text-align":
      textAlignment(value) != nil
    case "text-overflow":
      value == "clip" || value == "ellipsis"
    case "opacity":
      opacity(value) != nil
    case "flex-grow", "flex-shrink":
      nonNegativeNumber(value) != nil
    case "flex-direction":
      ThemeFlexDirection(rawValue: value) != nil
    case "flex-wrap":
      value == "wrap" || value == "nowrap"
    case "layout", "layout-narrow", "layout-below-wide":
      value == "horizontal" || value == "vertical"
    case "scroll-direction":
      value == "horizontal" || value == "vertical"
    case "grid-columns":
      Int(value).map { $0 > 0 } ?? false
    case "button-style", "button-icon":
      !value.trimmingCharacters(in: .whitespaces).isEmpty
    case "button-symbol", "menu-checked-symbol":
      true
    case "justify-content":
      ThemeJustify(rawValue: value) != nil
    case "align-items", "align-self":
      ThemeAlign(rawValue: value) != nil
    case "overflow":
      value == "hidden" || value == "visible" || value == "scroll" || value == "auto"
    case "object-fit":
      value == "cover" || value == "contain" || value == "fill"
    case "position":
      !value.trimmingCharacters(in: .whitespaces).isEmpty
    case "box-shadow":
      ThemeShadow(rawValue: value) != nil
    case "fill-width", "fill-height", "underline", "visually-hidden", "hide-below-wide", "hide-wide",
      "press-shadow", "keep-button-palette":
      value == "true" || value == "false"
    default:
      false
    }
  }

  static func length(_ value: String) -> CGFloat? {
    guard let points = signedLength(value), points >= 0 else { return nil }
    return points
  }

  static func signedLength(_ value: String) -> CGFloat? {
    let number = value.hasSuffix("px") || value.hasSuffix("pt") ? String(value.dropLast(2)) : value
    guard let points = Double(number), points.isFinite else { return nil }
    return CGFloat(points)
  }

  static func dimension(_ value: String) -> ThemeDimension? {
    if value.hasSuffix("%") {
      guard let pct = percentNumber(String(value.dropLast())) else { return nil }
      return .percent(pct)
    }
    return length(value).map(ThemeDimension.points)
  }

  static func percentNumber(_ value: String) -> CGFloat? {
    guard let number = Double(value), number.isFinite, number >= 0, number <= 100 else {
      return nil
    }
    return CGFloat(number)
  }

  static func nonNegativeNumber(_ value: String) -> CGFloat? {
    guard let number = Double(value), number.isFinite, number >= 0 else { return nil }
    return CGFloat(number)
  }

  static func opacity(_ value: String) -> Double? {
    guard let number = Double(value), number.isFinite, number >= 0, number <= 1 else {
      return nil
    }
    return number
  }

  static func cornerRadii(_ value: String) -> ThemeCornerRadii? {
    let parts = value.split(whereSeparator: { $0.isWhitespace }).map(String.init)
    if parts.count == 1, let single = length(parts[0]) {
      return ThemeCornerRadii(
        topLeading: single, topTrailing: single, bottomTrailing: single, bottomLeading: single)
    }
    if parts.count == 4,
      let tl = length(parts[0]), let tr = length(parts[1]),
      let br = length(parts[2]), let bl = length(parts[3])
    {
      return ThemeCornerRadii(
        topLeading: tl, topTrailing: tr, bottomTrailing: br, bottomLeading: bl)
    }
    return nil
  }

  static func fontWeight(_ value: String) -> Font.Weight? {
    switch value.lowercased() {
    case "100", "ultralight": .ultraLight
    case "200", "thin": .thin
    case "300", "light": .light
    case "400", "regular", "normal": .regular
    case "500", "medium": .medium
    case "550", "600", "semibold": .semibold
    case "650", "700", "bold": .bold
    case "750", "800", "heavy": .heavy
    case "900", "black": .black
    default: nil
    }
  }

  static func textAlignment(_ value: String) -> TextAlignment? {
    switch value {
    case "left": .leading
    case "center": .center
    case "right": .trailing
    default: nil
    }
  }

  static func fontDesign(_ family: String?) -> Font.Design {
    guard let family = family?.lowercased() else { return .default }
    if family.contains("mono") || family.contains("menlo")
      || family.contains("monaco") || family.contains("consolas")
    {
      return .monospaced
    }
    return .default
  }

  static func color(_ string: String) -> Color? {
    guard let rgba = rgbaValue(string) else { return nil }
    func channel(_ shift: Int) -> Double { Double((rgba >> shift) & 255) / 255 }
    return Color(
      .sRGB, red: channel(24), green: channel(16), blue: channel(8), opacity: channel(0))
  }

  static func isTransparentColor(_ string: String) -> Bool {
    guard let rgba = rgbaValue(string) else { return false }
    return (rgba & 255) == 0
  }

  static func isWhiteHex(_ string: String) -> Bool {
    rgbaValue(string) == 0xFFFF_FFFF
  }

  #if os(iOS)
  /// Three-tier surface levels for native iOS Apple HIG and GPUIKit styles.
  enum IosSurfaceLevel {
    case canvas
    case card
    case nested
  }

  static func iosSurfaceBackground(
    _ level: IosSurfaceLevel, designStyle: EweDesignStyle, dark: Bool
  ) -> Color {
    switch (designStyle, dark, level) {
    case (.appleIOS, false, .canvas):
      return color("#F2F2F7") ?? Color(uiColor: .systemGroupedBackground)
    case (.appleIOS, false, .card):
      return color("#FAF9FB") ?? Color(uiColor: .secondarySystemGroupedBackground)
    case (.appleIOS, false, .nested):
      return color("#E8E8ED") ?? Color(uiColor: .systemGray5)
    case (.appleIOS, true, .canvas):
      return color("#0D0D10") ?? Color(uiColor: .systemGroupedBackground)
    case (.appleIOS, true, .card):
      return color("#1C1C1E") ?? Color(uiColor: .secondarySystemGroupedBackground)
    case (.appleIOS, true, .nested):
      return color("#2C2C2E") ?? Color(uiColor: .tertiarySystemGroupedBackground)
    case (.gpuiKit, false, .canvas):
      return color("#E4E5EA") ?? Color(uiColor: .systemGray5)
    case (.gpuiKit, false, .card):
      return color("#F7F7FA") ?? Color.white
    case (.gpuiKit, false, .nested):
      return color("#EAEBF0") ?? Color(uiColor: .systemGray5)
    case (.gpuiKit, true, .canvas):
      return color("#09090B") ?? Color(uiColor: .systemGroupedBackground)
    case (.gpuiKit, true, .card):
      return color("#18181B") ?? Color(uiColor: .secondarySystemGroupedBackground)
    case (.gpuiKit, true, .nested):
      return color("#242429") ?? Color(uiColor: .tertiarySystemGroupedBackground)
    }
  }

  static func iosSurfaceBorder(designStyle: EweDesignStyle, dark: Bool) -> Color {
    switch (designStyle, dark) {
    case (.appleIOS, _):
      return Color(uiColor: .separator)
    case (.gpuiKit, false):
      return color("#C4C6CE") ?? Color(uiColor: .separator)
    case (.gpuiKit, true):
      return color("#3F3F46") ?? Color(uiColor: .separator)
    }
  }
  #endif

  private static func rgbaValue(_ string: String) -> UInt32? {
    guard string.hasPrefix("#") else { return nil }
    var hex = String(string.dropFirst())
    if hex.count == 3 || hex.count == 4 {
      hex = hex.map { String(repeating: String($0), count: 2) }.joined()
    }
    if hex.count == 6 { hex += "ff" }
    guard hex.count == 8 else { return nil }
    return UInt32(hex, radix: 16)
  }

  static func applyBadgeTokens(_ style: inout ResolvedStyle, classTokens: [Substring]) {
    let isCount = classTokens.contains("badge-count")
    let isDot = classTokens.contains("badge-dot")
    let isIcon = classTokens.contains("badge-icon")
    guard isCount || isDot || isIcon else { return }

    let isXSmall = classTokens.contains("badge-xsmall")
    let isSmall = classTokens.contains("badge-small")
    let isLarge = classTokens.contains("badge-large")

    let badgeBackground: Color
    let badgeForeground: Color
    if classTokens.contains("badge-green") {
      badgeBackground = Color(.sRGB, red: 0.133, green: 0.773, blue: 0.369, opacity: 1)
      badgeForeground = .white
    } else if classTokens.contains("badge-blue") {
      badgeBackground = Color(.sRGB, red: 0.231, green: 0.510, blue: 0.965, opacity: 1)
      badgeForeground = .white
    } else if classTokens.contains("badge-cyan") {
      badgeBackground = Color(.sRGB, red: 0.024, green: 0.714, blue: 0.831, opacity: 1)
      badgeForeground = .white
    } else if classTokens.contains("badge-yellow") {
      badgeBackground = Color(.sRGB, red: 0.918, green: 0.702, blue: 0.031, opacity: 1)
      badgeForeground = Color(.sRGB, red: 0.09, green: 0.09, blue: 0.09, opacity: 1)
    } else {
      badgeBackground = Color(.sRGB, red: 0.937, green: 0.267, blue: 0.267, opacity: 1)
      badgeForeground = .white
    }

    if style.background == nil {
      style.background = badgeBackground
    }
    if style.borderRadius.isZero {
      style.borderRadius = ThemeCornerRadii(
        topLeading: 999, topTrailing: 999, bottomTrailing: 999, bottomLeading: 999)
    }

    if isDot {
      let diameter: CGFloat = isXSmall ? 6 : (isSmall ? 8 : (isLarge ? 12 : 10))
      if style.width == nil { style.width = .points(diameter) }
      if style.height == nil { style.height = .points(diameter) }
      style.color = .clear
      style.padding = ThemeEdgeInsets()
      style.hasPadding = true
    } else if isCount {
      let fontSize: CGFloat = isXSmall ? 9 : (isSmall ? 10 : (isLarge ? 12 : 11))
      let minSide: CGFloat = isXSmall ? 14 : (isSmall ? 16 : (isLarge ? 22 : 18))
      let padH: CGFloat = isXSmall ? 3 : (isSmall ? 4 : (isLarge ? 6 : 5))
      if style.fontSize == nil { style.fontSize = fontSize }
      if style.fontWeight == nil { style.fontWeight = .semibold }
      if style.color == nil { style.color = badgeForeground }
      if style.minWidth == nil { style.minWidth = minSide }
      if style.minHeight == nil { style.minHeight = minSide }
      if !style.hasPadding {
        style.padding = ThemeEdgeInsets(top: 1, leading: padH, bottom: 1, trailing: padH)
        style.hasPadding = true
      }
      style.textAlign = .center
      style.tabularNums = true
    } else if isIcon {
      let side: CGFloat = isXSmall ? 14 : (isSmall ? 16 : (isLarge ? 24 : 20))
      let pad: CGFloat = isLarge ? 4 : (isXSmall || isSmall ? 2 : 3)
      if style.color == nil { style.color = badgeForeground }
      if style.minWidth == nil { style.minWidth = side }
      if style.minHeight == nil { style.minHeight = side }
      if !style.hasPadding {
        style.padding = ThemeEdgeInsets(top: pad, leading: pad, bottom: pad, trailing: pad)
        style.hasPadding = true
      }
      style.alignItems = .center
      style.justifyContent = .center
    }
  }

  static func applyDynamicColorFill(
    _ style: inout ResolvedStyle, classTokens: [Substring], dark: Bool = false
  ) {
    for token in classTokens {
      let name = token.hasPrefix("ios-") ? token.dropFirst(4) : token
      guard name.hasPrefix("color-fill-") else { continue }
      let payload = name.dropFirst("color-fill-".count)
      let parts = payload.split(separator: "-", omittingEmptySubsequences: true)
      let hex: String
      if parts.count == 2 {
        hex = String(dark ? parts[1] : parts[0])
      } else if parts.count == 1 {
        hex = String(parts[0])
      } else {
        continue
      }
      if let parsed = color("#" + hex) {
        style.background = parsed
        style.backgroundIsTransparent = isTransparentColor("#" + hex)
        style.keepButtonPalette = true
      }
    }
  }

  static func applyJoinedEdgeTokens(_ style: inout ResolvedStyle, classTokens: [Substring]) {
    let overlap = -(style.borderWidth ?? 1)
    if classTokens.contains("joined-left") {
      style.borderRadius.topTrailing = 0
      style.borderRadius.bottomTrailing = 0
    } else if classTokens.contains("joined-center") {
      style.borderRadius = ThemeCornerRadii()
      style.margin.leading = overlap
      style.hasMargin = true
    } else if classTokens.contains("joined-right") {
      style.borderRadius.topLeading = 0
      style.borderRadius.bottomLeading = 0
      style.margin.leading = overlap
      style.hasMargin = true
    } else if classTokens.contains("joined-top") {
      style.borderRadius.bottomLeading = 0
      style.borderRadius.bottomTrailing = 0
    } else if classTokens.contains("joined-middle") {
      style.borderRadius = ThemeCornerRadii()
      style.margin.top = overlap
      style.hasMargin = true
    } else if classTokens.contains("joined-bottom") {
      style.borderRadius.topLeading = 0
      style.borderRadius.topTrailing = 0
      style.margin.top = overlap
      style.hasMargin = true
    }
  }
}

public enum ThemeResourceError: Error {
  /// The bundle does not contain the named theme file.
  case missing(String)
}

private struct PulseStyle: ViewModifier {
  let enabled: Bool
  @Environment(\.accessibilityReduceMotion) private var reduceMotion

  @ViewBuilder func body(content: Content) -> some View {
    if enabled && !reduceMotion {
      content.phaseAnimator([false, true]) { view, dim in
        view.opacity(dim ? 0.5 : 0.7)
      } animation: { _ in .easeInOut(duration: 2) }
    } else {
      content.opacity(enabled ? 0.7 : 1)
    }
  }
}

private struct SideBordersOverlay: View {
  let color: Color
  let top: CGFloat
  let right: CGFloat
  let bottom: CGFloat
  let left: CGFloat

  var body: some View {
    ZStack {
      if top > 0 {
        VStack(spacing: 0) {
          color.frame(height: top)
          Spacer(minLength: 0)
        }
      }
      if bottom > 0 {
        VStack(spacing: 0) {
          Spacer(minLength: 0)
          color.frame(height: bottom)
        }
      }
      if left > 0 {
        HStack(spacing: 0) {
          color.frame(width: left)
          Spacer(minLength: 0)
        }
      }
      if right > 0 {
        HStack(spacing: 0) {
          Spacer(minLength: 0)
          color.frame(width: right)
        }
      }
    }
    .allowsHitTesting(false)
  }
}

struct EweNodeStyle: ViewModifier {
  let theme: EweTheme
  let node: NodeRecord
  var sizeNode = false
  var applyPadding = true
  @Environment(\.colorScheme) private var scheme
  @Environment(\.horizontalSizeClass) private var horizontalSizeClass
  @Environment(\.eweDesignStyle) private var designStyle
  @ScaledMetric private var fontScale: CGFloat = 1

  static func resolvedCompactStyle(
    theme: EweTheme, node: NodeRecord, dark: Bool, compact: Bool,
    designStyle: EweDesignStyle = .gpuiKit
  ) -> (ResolvedStyle, ThemeEdgeInsets) {
    let classes = node.props[.utilityClasses]?.description ?? ""
    var style = theme.resolve(classes, dark: dark, compact: compact)
    let classTokens = classes.split(whereSeparator: { $0.isWhitespace })
    #if os(iOS)
    let isEmbeddedSearch =
      classTokens.contains("kit-combo-search") || classTokens.contains("select-search-input")
    if node.kind == .searchInput && !isEmbeddedSearch {
      style.background = nil
      style.backgroundIsTransparent = false
      style.borderColor = nil
      style.borderWidth = nil
      style.borderRadius = ThemeCornerRadii()
      style.padding = ThemeEdgeInsets()
      style.hasPadding = false
      style.height = nil
      style.minHeight = nil
      style.shadow = nil
    }
    if designStyle == .appleIOS {
      applyAppleIOSStyle(&style, node: node, classTokens: classTokens, dark: dark)
    } else if !dark {
      applyGpuiKitIOSLightStyle(&style, theme: theme, classes: classes, node: node, classTokens: classTokens)
    }
    EweTheme.applyJoinedEdgeTokens(&style, classTokens: classTokens)
    #endif
    if compact {
      if node.kind == .submitButton || node.kind == .cancelButton || node.kind == .destructiveButton {
        style.background = nil
        style.borderColor = nil
        style.borderWidth = 0
        style.borderRadius = ThemeCornerRadii()
        style.padding = ThemeEdgeInsets()
        style.hasPadding = false
        style.minWidth = nil
        style.minHeight = nil
      } else if node.kind == .button {
        if style.buttonSymbol == "×" || classTokens.contains("kit-dismiss")
          || classTokens.contains("kit-confirm-cross")
          || classTokens.contains("kit-dialog-close")
        {
          style.background = nil
          style.borderColor = nil
          style.borderWidth = 0
          style.borderRadius = ThemeCornerRadii()
          style.padding = ThemeEdgeInsets()
          style.hasPadding = false
          style.minWidth = nil
          style.minHeight = nil
        } else if classTokens.contains("explorer-card") || classTokens.contains("explorer-card-details") {
          style.minHeight = 56
          style.padding = ThemeEdgeInsets(top: 11, leading: 16, bottom: 11, trailing: 14)
          let r: CGFloat = designStyle == .appleIOS ? 12 : 10
          style.borderRadius = ThemeCornerRadii(
            topLeading: r, topTrailing: r, bottomTrailing: r, bottomLeading: r)
        } else if classTokens.contains("explorer-category-trigger") {
          style.minHeight = 38
          style.padding = ThemeEdgeInsets(top: 8, leading: 14, bottom: 8, trailing: 14)
          let r: CGFloat = designStyle == .appleIOS ? 12 : 10
          style.borderRadius = ThemeCornerRadii(
            topLeading: r, topTrailing: r, bottomTrailing: r, bottomLeading: r)
        } else if classTokens.contains("accordion-tool") || classTokens.contains("menu-trigger") {
          style.minHeight = designStyle == .appleIOS ? 36 : 34
          style.padding = ThemeEdgeInsets(
            top: designStyle == .appleIOS ? 7 : 6,
            leading: designStyle == .appleIOS ? 12 : 10,
            bottom: designStyle == .appleIOS ? 7 : 6,
            trailing: designStyle == .appleIOS ? 12 : 10)
          let r: CGFloat = designStyle == .appleIOS ? 10 : 8
          style.borderRadius = ThemeCornerRadii(
            topLeading: r, topTrailing: r, bottomTrailing: r, bottomLeading: r)
        } else if classTokens.contains("explorer-detail-action"),
          style.height == nil,
          !classTokens.contains(where: {
            $0.hasPrefix("kit-dt-") || $0.hasPrefix("kit-dp-") || $0.hasPrefix("co-")
              || $0.hasPrefix("picker-") || $0 == "color-swatch"
          })
        {
          style.minHeight = designStyle == .appleIOS ? 36 : 34
          style.padding = ThemeEdgeInsets(top: 6, leading: 12, bottom: 6, trailing: 12)
          let r: CGFloat = designStyle == .appleIOS ? 10 : 8
          style.borderRadius = ThemeCornerRadii(
            topLeading: r, topTrailing: r, bottomTrailing: r, bottomLeading: r)
        } else if classTokens.contains("accordion-header") {
          style.padding = ThemeEdgeInsets(top: 12, leading: 14, bottom: 12, trailing: 14)
        } else if (style.background != nil || style.borderColor != nil), !style.hasPadding,
          style.buttonStyle != "icon"
        {
          style.padding = ThemeEdgeInsets(
            top: designStyle == .appleIOS ? 8 : 7,
            leading: designStyle == .appleIOS ? 14 : 12,
            bottom: designStyle == .appleIOS ? 8 : 7,
            trailing: designStyle == .appleIOS ? 14 : 12)
        }
      } else if classTokens.contains("explorer-card-copy") {
        style.background = nil
        style.borderColor = nil
        style.borderWidth = 0
        style.padding = ThemeEdgeInsets()
      } else if classTokens.contains("explorer-card-open") {
        style.width = .points(14)
        style.height = .points(14)
        style.background = nil
        style.borderColor = nil
        style.borderWidth = 0
        style.borderRadius = ThemeCornerRadii()
        #if os(iOS)
        style.color = Color(uiColor: .secondaryLabel)
        #endif
      } else if classTokens.contains("explorer-card-title") {
        style.fontSize = 16
        style.fontWeight = .semibold
      } else if classTokens.contains("explorer-card-description") {
        style.fontSize = 13
        style.margin.top = 2
      } else if classTokens.contains("explorer-gallery") || classTokens.contains("explorer-results") {
        style.gap = 8
      } else if classTokens.contains("explorer-controls") {
        style.gap = 8
      } else if classTokens.contains("explorer-detail-sample") {
        style.padding = ThemeEdgeInsets(top: 14, leading: 12, bottom: 14, trailing: 12)
      } else if classTokens.contains("example-frame") || classTokens.contains("kit-alert-frame") {
        style.padding = ThemeEdgeInsets(top: 10, leading: 8, bottom: 10, trailing: 8)
      } else if classTokens.contains("kit-alert-column") {
        style.width = .percent(100)
        style.maxWidth = nil
        style.fillWidth = true
      } else if classTokens.contains("kit-alert-card") || classTokens.contains("kit-alert-card-large")
        || classTokens.contains("kit-alert-banner")
      {
        style.fillWidth = true
        style.padding = ThemeEdgeInsets(top: 10, leading: 12, bottom: 10, trailing: 10)
      }
      if classTokens.contains("picker-width") || classTokens.contains("picker-field")
        || classTokens.contains("kit-empty-header")
        || classTokens.contains("kit-empty-description")
      {
        style.maxWidth = .percent(100)
      }
      if classTokens.contains("picker-tile") {
        style.width = nil
        style.height = nil
        style.borderRadius = ThemeCornerRadii(
          topLeading: 3, topTrailing: 3, bottomTrailing: 3, bottomLeading: 3)
      }
      if classTokens.contains("picker-tabs") {
        style.fillWidth = true
      }
      if classTokens.contains("picker-tab") {
        style.width = nil
        style.flexGrow = 1
        style.fillWidth = true
        style.height = .points(28)
      }
      if classTokens.contains("picker-rule") {
        style.fillWidth = true
      }
      if classTokens.contains("picker-hex") {
        style.width = nil
        style.flexGrow = 1
        style.fillWidth = true
        style.height = .points(34)
        style.minHeight = 34
        style.padding = ThemeEdgeInsets(top: 4, leading: 10, bottom: 4, trailing: 10)
        style.hasPadding = true
      }
    }
    if classTokens.contains("att-wrapper") {
      style.padding.trailing = 0
      style.hasPadding = true
    }
    if classTokens.contains("att-scroll-content") {
      style.padding.trailing = 16
      style.hasPadding = true
    }
    if classTokens.contains("att-remove") || classTokens.contains("att-retry-image")
      || classTokens.contains("att-retry-file") || classTokens.contains("att-open")
      || classTokens.contains("att-link")
    {
      style.minWidth = nil
      style.minHeight = nil
    }
    if style.position == .absoluteFill {
      style.fillWidth = true
      style.fillHeight = true
    }
    if classTokens.contains("kit-form-prefix-trigger") {
      style.padding.leading = 0
      style.padding.trailing = 0
      style.hasPadding = true
    }
    if classTokens.contains("kit-form-h-xs") {
      style.height = .points(20)
      style.minHeight = 20
    }
    var padding = style.padding
    if case .length(let points, "pt") = node.props[.padding] {
      let inset = CGFloat(points)
      padding = ThemeEdgeInsets(top: inset, leading: inset, bottom: inset, trailing: inset)
    }
    return (style, padding)
  }

  #if os(iOS)
  private static func isPageSurfaceToken(_ hasExact: (String) -> Bool) -> Bool {
    hasExact("explorer-page") || hasExact("explorer-detail-body")
      || hasExact("catalog-page") || hasExact("explorer-shell") || hasExact("gallery-shell")
  }

  private static func isLevel2SurfaceToken(_ hasExact: (String) -> Bool) -> Bool {
    hasExact("example-frame") || hasExact("kit-alert-frame")
      || hasExact("att-frame")
      || hasExact("ms-chat-card") || hasExact("ms-preview-box")
      || hasExact("explorer-chart-case") || hasExact("gallery-preview")
  }

  private static func isCardSurfaceToken(_ hasExact: (String) -> Bool) -> Bool {
    hasExact("explorer-detail-sample") || hasExact("explorer-card")
      || hasExact("explorer-card-details") || hasExact("gallery-card")
      || hasExact("gallery-control-sample") || hasExact("kit-confirm-frame")
      || hasExact("accordion-group") || hasExact("popover")
  }

  private static func isNotificationBannerToken(_ hasExact: (String) -> Bool) -> Bool {
    hasExact("notification-card") || hasExact("kit-confirm-toast") || hasExact("att-toast")
  }

  private static func isEmbeddedSearchToken(_ hasExact: (String) -> Bool) -> Bool {
    hasExact("kit-combo-search") || hasExact("select-search-input")
  }

  private static func applyGpuiKitIOSLightStyle(
    _ style: inout ResolvedStyle,
    theme: EweTheme,
    classes: String,
    node: NodeRecord,
    classTokens: [Substring]
  ) {
    let hasExact: (String) -> Bool = { token in
      classTokens.contains(where: { $0 == token })
    }
    let hasClass: (String) -> Bool = { needle in
      classTokens.contains(where: { $0 == needle || $0.contains(needle) })
    }
    if node.kind == .searchInput && !isEmbeddedSearchToken(hasExact) {
      return
    }
    let cardBg = EweTheme.iosSurfaceBackground(.card, designStyle: .gpuiKit, dark: false)
    let nestedBg = EweTheme.iosSurfaceBackground(.nested, designStyle: .gpuiKit, dark: false)
    let border = EweTheme.iosSurfaceBorder(designStyle: .gpuiKit, dark: false)
    let isError = hasClass("error") || hasClass("invalid") || hasClass("danger")

    if node.kind == .stack {
      if isPageSurfaceToken(hasExact) {
        style.background = EweTheme.iosSurfaceBackground(.canvas, designStyle: .gpuiKit, dark: false)
        style.borderColor = nil
        return
      }
      if isLevel2SurfaceToken(hasExact) {
        style.background = nestedBg
        if !isError, style.borderColor != nil {
          style.borderColor = border
        }
        return
      }
      if hasExact("att-file") || hasExact("att-preview") {
        style.background = hasExact("att-custom") ? EweTheme.color("#F0F0F5") : cardBg
        if !isError, style.borderColor != nil {
          style.borderColor = border
        }
        return
      }
      if hasExact("att-subtle") {
        style.background = EweTheme.color("#ECECF0")
        return
      }
      if isCardSurfaceToken(hasExact) || hasExact("input-group") || hasExact("kit-combo-popup")
        || isNotificationBannerToken(hasExact)
      {
        style.background = cardBg
        if !isError, style.borderColor != nil {
          style.borderColor = border
        }
        return
      }
    }

    if !style.keepButtonPalette, !hasExact("color-swatch") {
      let raw = theme.values(classes, dark: false)
      if let bgRaw = raw["background"], EweTheme.isWhiteHex(bgRaw) {
        style.background = cardBg
      }
      if !isError, style.borderColor != nil, raw["border-color"] != nil {
        style.borderColor = border
      }
    }
  }

  private static func applyAppleIOSStyle(
    _ style: inout ResolvedStyle, node: NodeRecord, classTokens: [Substring], dark: Bool
  ) {
    let hasExact: (String) -> Bool = { token in
      classTokens.contains(where: { $0 == token })
    }
    let hasClass: (String) -> Bool = { needle in
      classTokens.contains(where: { $0 == needle || $0.contains(needle) })
    }
    let cardBg = EweTheme.iosSurfaceBackground(.card, designStyle: .appleIOS, dark: dark)
    let nestedBg = EweTheme.iosSurfaceBackground(.nested, designStyle: .appleIOS, dark: dark)
    let canvasBg = EweTheme.iosSurfaceBackground(.canvas, designStyle: .appleIOS, dark: dark)
    let border = EweTheme.iosSurfaceBorder(designStyle: .appleIOS, dark: dark)
    if node.kind == .submitButton || node.kind == .cancelButton || node.kind == .destructiveButton {
      style.background = nil
      style.borderColor = nil
      style.borderWidth = 0
      style.borderRadius = ThemeCornerRadii()
      style.padding = ThemeEdgeInsets()
      style.hasPadding = false
      style.minWidth = nil
      style.minHeight = nil
      return
    }
    if node.kind == .button {
      if hasExact("explorer-card") || hasExact("explorer-card-details") {
        style.background = cardBg
        style.color = Color(uiColor: .label)
        style.borderColor = border
        style.borderWidth = 0.5
        style.borderRadius = ThemeCornerRadii(
          topLeading: 12, topTrailing: 12, bottomTrailing: 12, bottomLeading: 12)
        return
      }
      if hasExact("explorer-category-trigger") {
        style.background = cardBg
        style.color = Color(uiColor: .label)
        style.borderColor = border
        style.borderWidth = 0.5
        style.borderRadius = ThemeCornerRadii(
          topLeading: 12, topTrailing: 12, bottomTrailing: 12, bottomLeading: 12)
        return
      }
      let isClose = style.buttonSymbol == "×" || hasClass("kit-dismiss")
        || hasClass("kit-confirm-cross") || hasClass("kit-dialog-close")
        || hasClass("kit-sheet-close-button")
      if isClose {
        style.background = nil
        style.borderColor = nil
        style.borderWidth = 0
        style.borderRadius = ThemeCornerRadii()
        style.padding = ThemeEdgeInsets()
        style.hasPadding = false
        style.minWidth = nil
        style.minHeight = nil
        return
      }
      if hasExact("att-remove") {
        style.background = dark ? EweTheme.color("#3A3A3C") : Color.white
        style.borderColor = dark ? EweTheme.color("#636366") : EweTheme.color("#C6C6C8")
        style.borderWidth = 0.75
        style.minWidth = nil
        style.minHeight = nil
        return
      }
      if hasExact("att-retry-image") || hasExact("att-retry-file") {
        style.minWidth = nil
        style.minHeight = nil
        return
      }
      if hasExact("att-link") {
        style.color = Color.accentColor
        style.underline = true
        style.fontWeight = .semibold
        style.minWidth = nil
        style.minHeight = nil
        return
      }
      if hasExact("att-open") {
        style.background = (dark ? EweTheme.color("#2C2C2E") ?? Color.black : Color.white).opacity(0.94)
        style.color = dark ? Color.white : Color(red: 0.09, green: 0.09, blue: 0.09)
        style.borderColor = dark ? EweTheme.color("#48484A") : border
        style.borderWidth = 0.75
        style.borderRadius = ThemeCornerRadii(topLeading: 8, topTrailing: 8, bottomTrailing: 8, bottomLeading: 8)
        style.height = .points(28)
        style.padding = ThemeEdgeInsets(top: 4, leading: 10, bottom: 4, trailing: 10)
        style.hasPadding = true
        style.fontSize = 12
        style.fontWeight = .medium
        style.minWidth = nil
        style.minHeight = nil
        return
      }
      if hasExact("kit-tabs-tool-btn") {
        let isAdd = node.props[.id]?.description == "tabs-dynamic-add"
        style.background =
          isAdd
          ? (dark
            ? Color(.sRGB, red: 10.0 / 255.0, green: 132.0 / 255.0, blue: 1.0, opacity: 0.22)
            : Color(.sRGB, red: 0.0, green: 122.0 / 255.0, blue: 1.0, opacity: 0.14))
          : cardBg
        style.color =
          isAdd
          ? (EweTheme.color(dark ? "#0A84FF" : "#007AFF") ?? Color.accentColor)
          : (EweTheme.color(dark ? "#F5F5F7" : "#1C1C1E") ?? Color(uiColor: .label))
        style.borderColor = isAdd ? nil : (EweTheme.color(dark ? "#38383A" : "#E5E5EA") ?? border)
        style.borderWidth = isAdd ? 0 : 1
        style.borderRadius = ThemeCornerRadii(
          topLeading: 999, topTrailing: 999, bottomTrailing: 999, bottomLeading: 999)
        style.padding = ThemeEdgeInsets(top: 8, leading: 16, bottom: 8, trailing: 16)
        style.hasPadding = true
        return
      }
      let isIcon = style.buttonStyle == "icon"
      let isCompactCustomButton =
        hasExact("color-swatch")
        || classTokens.contains(where: {
          $0.hasPrefix("kit-dt-") || $0.hasPrefix("kit-dp-") || $0.hasPrefix("co-")
            || $0.hasPrefix("picker-") || $0.hasPrefix("kit-form-")
            || $0.hasPrefix("dropdown-") || $0.hasPrefix("kit-dock-")
            || $0.hasPrefix("kit-tabs-") || $0.hasPrefix("kit-menu-")
            || $0.hasPrefix("input-gallery-")
        })
      let preservePalette =
        style.keepButtonPalette
        || style.backgroundIsTransparent
        || isCompactCustomButton
        || hasExact("keep-button-palette")
        || hasExact("bubble-button")
        || hasExact("calendar-month-day")
        || hasExact("kit-calendar-trigger")
        || hasExact("kit-carousel-button")
        || hasExact("breadcrumb-route")
        || hasExact("external-link")
      let isMenuItem =
        hasClass("menu-item") || hasClass("accordion-option") || hasExact("kit-combo-row")
      let isAccordionHeader = hasClass("accordion-header")
      let isDangerOutline = !preservePalette && !isMenuItem && !isAccordionHeader
        && (hasClass("danger-outline") || hasClass("outline-danger"))
      let isDanger = !isDangerOutline && !preservePalette && !isMenuItem && !isAccordionHeader
        && (hasClass("danger") || hasClass("destructive"))
      let isPrimary = !isDanger && !isDangerOutline && !isMenuItem && !isAccordionHeader
        && !preservePalette
        && (hasClass("primary") || hasClass("explorer-preview-primary")
          || classTokens.contains("button-primary"))
      let isSecondary = !isIcon && !isPrimary && !isDanger && !isDangerOutline
        && !isMenuItem && !isAccordionHeader && !preservePalette
        && (style.background != nil || style.borderColor != nil || hasClass("menu-trigger")
          || hasClass("accordion-tool") || hasClass("outline") || hasClass("secondary"))
      let isJoined = classTokens.contains(where: { $0.hasPrefix("joined-") })
      let buttonRadius: CGFloat = isJoined ? 10 : 999
      let isFixedSquare: Bool = {
        if case .points(let w) = style.width, case .points(let h) = style.height, abs(w - h) < 0.5 {
          return true
        }
        return false
      }()
      if hasExact("calendar-month-day") || hasExact("kit-dp-day") {
        let isSelectedDay =
          node.props[.checked] == .bool(true)
          || hasExact("calendar-selected") || hasClass("day-selected")
        if isSelectedDay {
          style.background = Color.accentColor.opacity(dark ? 0.30 : 0.16)
          style.color = Color.accentColor
          style.borderColor = nil
          style.borderWidth = 0
          style.borderRadius = ThemeCornerRadii(
            topLeading: 999, topTrailing: 999, bottomTrailing: 999, bottomLeading: 999)
        }
        return
      }
      if hasExact("status-bar") || hasExact("kit-status-bar") {
        style.height = nil
        style.minHeight = max(style.minHeight ?? 0, 44)
        style.padding = ThemeEdgeInsets(top: 8, leading: 12, bottom: 8, trailing: 12)
        style.hasPadding = true
      }
      if hasExact("kit-status-cmd") {
        style.height = nil
        style.minHeight = max(style.minHeight ?? 0, 44)
        style.padding = ThemeEdgeInsets(top: 6, leading: 8, bottom: 6, trailing: 8)
        style.hasPadding = true
      }
      if (isMenuItem || hasExact("kit-menu-row")) && !hasExact("kit-combo-row") {
        let isDestructiveRow =
          hasExact("kit-menu-danger") || hasClass("danger") || hasClass("destructive")
        let isDisabledRow = node.props[.enabled] == .bool(false)
        style.background = nil
        style.backgroundIsTransparent = true
        style.keepButtonPalette = true
        style.textAlign = .leading
        style.borderColor = nil
        style.borderWidth = 0
        style.borderRadius = ThemeCornerRadii()
        style.height = nil
        style.minHeight = 44
        style.fillWidth = true
        style.padding = ThemeEdgeInsets(top: 10, leading: 16, bottom: 10, trailing: 16)
        style.hasPadding = true
        style.fontSize = 17
        if isDestructiveRow {
          style.color = EweTheme.color(dark ? "#FF453A" : "#FF3B30") ?? Color(uiColor: .systemRed)
        } else if isDisabledRow {
          style.color =
            (EweTheme.color(dark ? "#98989D" : "#636366") ?? Color(uiColor: .secondaryLabel))
            .opacity(0.55)
        } else {
          style.color = EweTheme.color(dark ? "#F5F5F7" : "#1C1C1E") ?? Color(uiColor: .label)
        }
        return
      }
      if isPrimary {
        style.background = Color.accentColor
        style.color = Color.white
        style.borderColor = nil
        style.borderWidth = 0
        if !isFixedSquare {
          style.minHeight = max(style.minHeight ?? 0, 38)
        }
        style.borderRadius = ThemeCornerRadii(
          topLeading: buttonRadius, topTrailing: buttonRadius,
          bottomTrailing: buttonRadius, bottomLeading: buttonRadius)
      } else if isDanger {
        style.background = Color(uiColor: .systemRed)
        style.color = Color.white
        style.borderColor = nil
        style.borderWidth = 0
        if !isFixedSquare {
          style.minHeight = max(style.minHeight ?? 0, 38)
        }
        style.borderRadius = ThemeCornerRadii(
          topLeading: buttonRadius, topTrailing: buttonRadius,
          bottomTrailing: buttonRadius, bottomLeading: buttonRadius)
      } else if isDangerOutline {
        style.background = Color(uiColor: .systemRed).opacity(dark ? 0.22 : 0.12)
        style.color = Color(uiColor: .systemRed)
        style.borderColor = Color(uiColor: .systemRed).opacity(0.35)
        style.borderWidth = 0.5
        if !isFixedSquare {
          style.minHeight = max(style.minHeight ?? 0, 38)
        }
        style.borderRadius = ThemeCornerRadii(
          topLeading: buttonRadius, topTrailing: buttonRadius,
          bottomTrailing: buttonRadius, bottomLeading: buttonRadius)
      } else if isSecondary {
        style.background = Color(uiColor: .tertiarySystemFill)
        style.color = hasClass("outline") || hasClass("secondary") ? Color.accentColor : Color(uiColor: .label)
        style.borderColor = isJoined ? Color(uiColor: .separator) : nil
        style.borderWidth = isJoined ? 0.5 : 0
        if !isFixedSquare {
          style.minHeight = max(style.minHeight ?? 0, 36)
        }
        style.borderRadius = ThemeCornerRadii(
          topLeading: buttonRadius, topTrailing: buttonRadius,
          bottomTrailing: buttonRadius, bottomLeading: buttonRadius)
      } else if isMenuItem {
        if hasExact("kit-combo-row") {
          let isSelected = node.props[.checked] == .bool(true)
          if isSelected {
            style.background = Color.accentColor.opacity(dark ? 0.22 : 0.12)
          } else if hasExact("kit-combo-highlight") {
            style.background = Color(uiColor: .tertiarySystemFill)
          } else {
            style.background = Color.clear
          }
          style.borderRadius = ThemeCornerRadii(
            topLeading: 8, topTrailing: 8, bottomTrailing: 8, bottomLeading: 8)
          style.height = nil
          style.minHeight = max(style.minHeight ?? 0, 40)
        } else if hasClass("selected") {
          style.background = Color.accentColor.opacity(dark ? 0.24 : 0.14)
        }
        style.color = Color(uiColor: .label)
      } else if hasExact("kit-combo-trigger") {
        style.background = cardBg
        style.color = Color(uiColor: .label)
        style.borderColor = border
        style.borderWidth = 0.5
        style.borderRadius = ThemeCornerRadii(
          topLeading: 10, topTrailing: 10, bottomTrailing: 10, bottomLeading: 10)
        style.height = nil
        style.minHeight = max(style.minHeight ?? 0, 40)
      }
      return
    }

    if node.kind == .combobox {
      style.height = nil
      return
    }
    if node.kind == .searchInput && !isEmbeddedSearchToken(hasExact) {
      return
    }
    if node.kind == .textInput || node.kind == .searchInput {
      let isBorderlessControl =
        hasExact("input-group-control") || hasExact("picker-hex")
        || isEmbeddedSearchToken(hasExact)
      if isEmbeddedSearchToken(hasExact) {
        style.height = nil
        style.minHeight = max(style.minHeight ?? 0, 38)
        style.color = Color(uiColor: .label)
      } else if !isBorderlessControl {
        let isError = hasClass("error") || hasClass("invalid") || hasClass("danger")
        style.background = cardBg
        style.color = Color(uiColor: .label)
        if !isError {
          style.borderColor = border
        }
        style.borderWidth = isError ? 1 : 0.5
        style.borderRadius = ThemeCornerRadii(
          topLeading: 10, topTrailing: 10, bottomTrailing: 10, bottomLeading: 10)
        style.minHeight = max(style.minHeight ?? 0, 36)
        if !style.hasPadding {
          style.padding = ThemeEdgeInsets(top: 8, leading: 12, bottom: 8, trailing: 12)
          style.hasPadding = true
        }
      }
      return
    }

    if node.kind == .stack {
      let isPage = isPageSurfaceToken(hasExact)
      let isNotificationBanner = isNotificationBannerToken(hasExact)
      let isInputGroup = hasExact("input-group")
      let isSegmentedTrack =
        hasExact("kit-tabs-segmented") || hasExact("tabs-segmented")
      let isLevel2Surface = isLevel2SurfaceToken(hasExact)
      let isElevatedMessageSurface = hasExact("bubble-muted") || hasExact("msg-custom-surface")
      let isCardSurface = isCardSurfaceToken(hasExact)
      let isTabsTransparentWrapper =
        hasExact("kit-tabs-frame") || hasExact("kit-tabs-row-wrap")
        || hasExact("kit-tabs-underline-wrap") || hasExact("kit-tabs-segmented-track")
        || hasExact("kit-tabs-dynamic-col")
      let isMenuPopupWrapper =
        hasExact("kit-menu-popup") || hasExact("menu-entries") || hasExact("kit-menu-subpanel")
      if isPage {
        style.background = canvasBg
        style.borderColor = nil
      } else if isMenuPopupWrapper {
        style.background = nil
        style.borderColor = nil
        style.borderWidth = 0
        style.width = nil
        style.minWidth = nil
        style.padding = ThemeEdgeInsets()
        style.hasPadding = false
        style.gap = 0
      } else if hasExact("kit-menu-rule") || hasExact("menu-separator") {
        style.height = nil
        style.minHeight = nil
        style.margin = ThemeEdgeInsets()
        style.borderColor = nil
        style.borderWidth = 0
      } else if isTabsTransparentWrapper {
        style.background = nil
        style.borderColor = nil
        style.borderWidth = 0
        style.height = nil
        style.minHeight = nil
        style.padding = ThemeEdgeInsets()
        style.hasPadding = false
      } else if hasExact("kit-tabs-standard-bar") {
        style.background = cardBg
        style.borderColor = nil
        style.borderWidth = 0
        style.borderRadius = ThemeCornerRadii(
          topLeading: 12, topTrailing: 12, bottomTrailing: 12, bottomLeading: 12)
      } else if hasExact("kit-tabs-folder-box") {
        style.background = cardBg
        style.borderColor = EweTheme.color(dark ? "#38383A" : "#E5E5EA") ?? border
        style.borderWidth = 1
        style.borderRadius = ThemeCornerRadii(
          topLeading: 12, topTrailing: 12, bottomTrailing: 12, bottomLeading: 12)
      } else if hasExact("kit-tabs-folder-bar") {
        style.background = nestedBg
        style.borderColor = nil
        style.borderWidth = 0
        style.padding = ThemeEdgeInsets()
        style.hasPadding = false
      } else if hasExact("kit-tabs-folder-body") {
        style.background = cardBg
        style.borderColor = nil
        style.borderWidth = 0
      } else if hasExact("kit-tabs-dynamic-tools") {
        style.gap = 10
      } else if isInputGroup {
        let isError = hasClass("error") || hasClass("invalid") || hasClass("danger")
        style.background = cardBg
        if !isError {
          style.borderColor = border
        }
        style.borderWidth = isError ? 1 : 0.5
        style.borderRadius = ThemeCornerRadii(
          topLeading: 10, topTrailing: 10, bottomTrailing: 10, bottomLeading: 10)
      } else if hasExact("kit-combo-popup") {
        style.background = cardBg
        style.borderColor = border
        style.borderWidth = 0.5
        style.borderRadius = ThemeCornerRadii(
          topLeading: 12, topTrailing: 12, bottomTrailing: 12, bottomLeading: 12)
        style.padding = ThemeEdgeInsets(top: 6, leading: 6, bottom: 6, trailing: 6)
        style.hasPadding = true
      } else if hasExact("kit-combo-search-bar") {
        style.height = nil
        style.minHeight = max(style.minHeight ?? 0, 44)
        style.borderColor = border
        style.padding = ThemeEdgeInsets(top: 4, leading: 10, bottom: 4, trailing: 10)
        style.hasPadding = true
      } else if isSegmentedTrack {
        style.background = Color(uiColor: .tertiarySystemFill)
        style.borderRadius = ThemeCornerRadii(
          topLeading: 999, topTrailing: 999, bottomTrailing: 999, bottomLeading: 999)
        style.padding = ThemeEdgeInsets(top: 3, leading: 3, bottom: 3, trailing: 3)
        style.hasPadding = true
      } else if isNotificationBanner {
        style.background = cardBg
        style.borderColor = border
        style.borderWidth = 0.5
        style.borderRadius = ThemeCornerRadii(
          topLeading: 24, topTrailing: 24, bottomTrailing: 24, bottomLeading: 24)
        style.shadow = .medium
      } else if isElevatedMessageSurface {
        style.background = EweTheme.color(dark ? "#3A3A3C" : "#E5E5EA")
        style.borderColor = border
        style.borderWidth = 0.5
      } else if hasExact("att-wrapper") {
        style.padding = ThemeEdgeInsets(top: 6, leading: 0, bottom: 0, trailing: 0)
        style.hasPadding = true
      } else if hasExact("att-frame") {
        style.background = dark ? EweTheme.color("#161618") : nestedBg
        style.borderColor = dark ? EweTheme.color("#2C2C2E") : border
        style.borderWidth = 0.75
        style.borderRadius = ThemeCornerRadii(
          topLeading: 12, topTrailing: 12, bottomTrailing: 12, bottomLeading: 12)
      } else if hasExact("att-file") || hasExact("att-preview") {
        let isError = hasClass("error") || hasClass("invalid") || hasClass("danger")
        let isCustom = hasExact("att-custom")
        style.background = isCustom
          ? EweTheme.color(dark ? "#323236" : "#FAF9FB")
          : EweTheme.color(dark ? "#2C2C2E" : "#FAF9FB")
        if !isError {
          style.borderColor = dark ? EweTheme.color("#48484A") : border
        }
        style.borderWidth = (isError || hasExact("att-pending")) ? 1 : 0.75
        style.borderRadius = ThemeCornerRadii(
          topLeading: 10, topTrailing: 10, bottomTrailing: 10, bottomLeading: 10)
      } else if hasExact("att-subtle") {
        style.background = EweTheme.color(dark ? "#3A3A3C" : "#ECECF0")
      } else if isLevel2Surface {
        style.background = nestedBg
        style.borderColor = border
        style.borderWidth = 0.5
        style.borderRadius = ThemeCornerRadii(
          topLeading: 12, topTrailing: 12, bottomTrailing: 12, bottomLeading: 12)
      } else if isCardSurface {
        style.background = cardBg
        style.borderColor = border
        style.borderWidth = 0.5
        let radius: CGFloat = hasExact("explorer-detail-sample") || hasExact("explorer-card") ? 14 : 12
        style.borderRadius = ThemeCornerRadii(
          topLeading: radius, topTrailing: radius, bottomTrailing: radius, bottomLeading: radius)
      }
    }

    if node.kind == .text {
      if hasClass("description") || hasClass("caption") || hasClass("muted")
        || hasClass("subtitle")
      {
        style.color = Color(uiColor: .secondaryLabel)
      } else if hasClass("title") || hasClass("heading") || hasClass("label")
        || hasClass("result")
      {
        if !hasClass("info") && !hasClass("success") && !hasClass("warning")
          && !hasClass("error") && !hasClass("danger")
        {
          style.color = Color(uiColor: .label)
        }
      }
    }
  }
  #endif

  func body(content: Content) -> some View {
    let classes = node.props[.utilityClasses]?.description ?? ""
    let compact = horizontalSizeClass == .compact
    let (style, padding) = Self.resolvedCompactStyle(
      theme: theme, node: node, dark: scheme == .dark, compact: compact,
      designStyle: designStyle)
    var color = style.color
    if case .color(let token) = node.props[.color] { color = theme.colors[token] }
    var background = style.background
    if case .color(let token) = node.props[.background] { background = theme.colors[token] }

    var font = resolvedFont(style: style)
    if case .font(let token) = node.props[.font] { font = theme.fonts[token] }

    var view = AnyView(content)
    if let lineHeight = node.kind == .text ? style.lineHeight : nil {
      let points = lineHeight * fontScale
      if #available(iOS 26, macOS 26, *) {
        view = AnyView(view.lineHeight(.exact(points: points)))
      } else {
        view = AnyView(view.frame(minHeight: points))
      }
    }
    if let letterSpacing = style.letterSpacing {
      view = AnyView(view.tracking(letterSpacing))
    }
    if let textAlign = style.textAlign {
      view = AnyView(view.multilineTextAlignment(textAlign))
    } else if node.kind == .text {
      view = AnyView(view.multilineTextAlignment(.leading))
    }
    if style.textEllipsis {
      view = AnyView(view.truncationMode(.tail))
    }
    if style.underline {
      view = AnyView(view.underline(true))
    }
    if style.tabularNums {
      view = AnyView(view.monospacedDigit())
    }

    let centeredStack = node.kind == .stack && style.justifyContent == .center
    let size = NodeSize(node: node, style: style)
    if sizeNode && centeredStack {
      if applyPadding { view = AnyView(view.padding(padding.swiftUI)) }
      view = AnyView(view.modifier(size))
    } else {
      if sizeNode { view = AnyView(view.modifier(size)) }
      if applyPadding { view = AnyView(view.padding(padding.swiftUI)) }
    }

    var styled = AnyView(
      view
        .modifier(PulseStyle(enabled: classes.split(separator: " ").contains("animate-pulse")))
    )
    if let color {
      styled = AnyView(styled.foregroundColor(color))
    }
    if let accentColor = style.accentColor {
      styled = AnyView(styled.tint(accentColor))
    }

    let shape = UnevenRoundedRectangle(cornerRadii: style.borderRadius.rectangleRadii, style: .circular)
    if !style.borderRadius.isZero {
      styled = AnyView(styled.background(background ?? Color.clear, in: shape))
    } else {
      styled = AnyView(styled.background(background ?? Color.clear))
    }

    if let borderColor = style.borderColor {
      if style.hasSideBorder {
        styled = AnyView(
          styled.overlay(
            SideBordersOverlay(
              color: borderColor,
              top: style.borderTopWidth ?? 0,
              right: style.borderRightWidth ?? 0,
              bottom: style.borderBottomWidth ?? 0,
              left: style.borderLeftWidth ?? 0
            )
          )
        )
      } else {
        let lineWidth = style.borderWidth ?? 2
        if lineWidth > 0 {
          if style.borderStyle == .dashed {
            styled = AnyView(
              styled.overlay(
                shape.stroke(
                  borderColor,
                  style: StrokeStyle(lineWidth: lineWidth, dash: [4, 4])
                )
              )
            )
          } else {
            styled = AnyView(styled.overlay(shape.stroke(borderColor, lineWidth: lineWidth)))
          }
        }
      }
    }

    let classTokens = classes.split(whereSeparator: { $0.isWhitespace })
    let shouldClipRounded =
      !style.borderRadius.isZero
      && (style.overflowHidden
        || node.kind == .image
        || classTokens.contains("avatar")
        || classTokens.contains(where: { $0.hasPrefix("badge-") }))
    if shouldClipRounded {
      styled = AnyView(styled.clipShape(shape))
    } else if style.overflowHidden {
      styled = AnyView(styled.clipped())
    }

    if let shadow = style.shadow ?? (style.pressShadow ? .small : nil) {
      styled = applyShadow(shadow, to: styled)
    }

    if style.visuallyHidden {
      styled = AnyView(styled.frame(width: 1, height: 1).opacity(0))
    } else if let opacity = style.opacity {
      styled = AnyView(styled.opacity(opacity))
    } else if node.props[.enabled] == .bool(false) {
      styled = AnyView(styled.opacity(0.45))
    }

    styled = AnyView(styled.padding(style.margin.swiftUI))

    return styled.transformEnvironment(\.font) { current in
      if let font { current = font }
    }
  }

  private func resolvedFont(style: ResolvedStyle) -> Font? {
    let design = EweTheme.fontDesign(style.fontFamily)
    if let size = style.fontSize {
      let scaled = size * fontScale
      if let weight = style.fontWeight {
        return Font.system(size: scaled, weight: weight, design: design)
      }
      return Font.system(size: scaled, design: design)
    }
    if let weight = style.fontWeight {
      return Font.system(.body, design: design).weight(weight)
    }
    if design == .monospaced {
      return Font.system(.body, design: .monospaced)
    }
    return nil
  }

  private func applyShadow(_ shadow: ThemeShadow, to view: AnyView) -> AnyView {
    switch shadow {
    case .small:
      return AnyView(view.shadow(color: Color.black.opacity(0.08), radius: 2, x: 0, y: 1))
    case .medium:
      return AnyView(view.shadow(color: Color.black.opacity(0.14), radius: 6, x: 0, y: 3))
    case .dialog:
      return AnyView(view.shadow(color: Color.black.opacity(0.24), radius: 16, x: 0, y: 8))
    }
  }
}
