import Foundation
import SwiftUI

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
  var flexDirection: ThemeFlexDirection?
  var flexWrap = false
  var flexGrow: CGFloat?
  var flexShrink: CGFloat?
  var flexBasis: CGFloat?
  var gap: CGFloat?
  var buttonStyle: String?
  var buttonIcon: String?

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
  var accentColor: Color?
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
  var shadow: ThemeShadow?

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
    if let value = raw["layout-narrow"] {
      style.layoutNarrow = value == "horizontal" ? .horizontal : .vertical
      if compact {
        style.layout = style.layoutNarrow
      }
    }
    style.buttonStyle = raw["button-style"]
    style.buttonIcon = raw["button-icon"]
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
    style.background = raw["background"].flatMap(Self.color)
    style.accentColor = raw["accent-color"].flatMap(Self.color)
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
    style.shadow = raw["box-shadow"].flatMap(ThemeShadow.init(rawValue:))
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
    case "color", "background", "border-color", "accent-color", "placeholder-color",
      "caret-color", "hover-background", "active-background", "top-rule-color":
      color(value) != nil
    case "padding", "padding-narrow", "padding-top", "padding-bottom", "padding-left", "padding-right",
      "padding-horizontal", "padding-vertical", "padding-x", "padding-y",
      "gap", "border-width", "border-top-width", "border-right-width", "border-bottom-width",
      "border-left-width", "border-radius-top", "font-size", "font-size-narrow", "line-height",
      "min-width", "min-height", "flex-basis", "top-rule-width":
      length(value) != nil
    case "margin", "margin-top", "margin-bottom", "margin-left", "margin-right",
      "margin-horizontal", "margin-vertical", "margin-inline-start",
      "letter-spacing", "top", "right", "bottom", "left":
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
    case "layout", "layout-narrow":
      value == "horizontal" || value == "vertical"
    case "button-style", "button-icon":
      !value.trimmingCharacters(in: .whitespaces).isEmpty
    case "justify-content":
      ThemeJustify(rawValue: value) != nil
    case "align-items", "align-self":
      ThemeAlign(rawValue: value) != nil
    case "overflow":
      value == "hidden" || value == "visible"
    case "box-shadow":
      ThemeShadow(rawValue: value) != nil
    case "fill-width", "fill-height", "underline", "visually-hidden":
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
    guard string.hasPrefix("#") else { return nil }
    var hex = String(string.dropFirst())
    if hex.count == 3 || hex.count == 4 {
      hex = hex.map { String(repeating: String($0), count: 2) }.joined()
    }
    if hex.count == 6 { hex += "ff" }
    guard hex.count == 8, let rgba = UInt32(hex, radix: 16) else { return nil }
    func channel(_ shift: Int) -> Double { Double((rgba >> shift) & 255) / 255 }
    return Color(
      .sRGB, red: channel(24), green: channel(16), blue: channel(8), opacity: channel(0))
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
  @Environment(\.colorScheme) private var scheme
  @Environment(\.horizontalSizeClass) private var horizontalSizeClass
  @ScaledMetric private var fontScale: CGFloat = 1

  func body(content: Content) -> some View {
    let classes = node.props[.utilityClasses]?.description ?? ""
    let compact = horizontalSizeClass == .compact
    var style = theme.resolve(classes, dark: scheme == .dark, compact: compact)
    let classTokens = classes.split(whereSeparator: { $0.isWhitespace })
    #if os(iOS)
    if node.kind == .searchInput {
      style.background = nil
      style.borderColor = nil
      style.borderWidth = nil
      style.padding = ThemeEdgeInsets()
      style.hasPadding = false
    }
    #endif
    if compact {
      if node.kind == .button {
        if classTokens.contains("accordion-tool") || classTokens.contains("menu-trigger") {
          style.minHeight = 34
          style.padding = ThemeEdgeInsets(top: 6, leading: 10, bottom: 6, trailing: 10)
          style.borderRadius = ThemeCornerRadii(
            topLeading: 8, topTrailing: 8, bottomTrailing: 8, bottomLeading: 8)
        } else if classTokens.contains("explorer-detail-action") {
          style.minHeight = 34
          style.padding = ThemeEdgeInsets(top: 6, leading: 12, bottom: 6, trailing: 12)
          style.borderRadius = ThemeCornerRadii(
            topLeading: 8, topTrailing: 8, bottomTrailing: 8, bottomLeading: 8)
        } else if classTokens.contains("accordion-header") {
          style.padding = ThemeEdgeInsets(top: 12, leading: 14, bottom: 12, trailing: 14)
        }
      } else if classTokens.contains("explorer-detail-sample") {
        style.padding = ThemeEdgeInsets(top: 14, leading: 12, bottom: 14, trailing: 12)
      } else if classTokens.contains("example-frame") {
        style.padding = ThemeEdgeInsets(top: 10, leading: 8, bottom: 10, trailing: 8)
      }
    }

    var padding = style.padding
    if case .length(let points, "pt") = node.props[.padding] {
      let inset = CGFloat(points)
      padding = ThemeEdgeInsets(top: inset, leading: inset, bottom: inset, trailing: inset)
    }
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
      view = AnyView(view.padding(padding.swiftUI).modifier(size))
    } else {
      if sizeNode { view = AnyView(view.modifier(size)) }
      view = AnyView(view.padding(padding.swiftUI))
    }

    var styled = AnyView(
      view
        .modifier(PulseStyle(enabled: classes.split(separator: " ").contains("animate-pulse")))
        .foregroundColor(color)
    )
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

    if style.overflowHidden {
      if !style.borderRadius.isZero {
        styled = AnyView(styled.clipShape(shape))
      } else {
        styled = AnyView(styled.clipped())
      }
    }

    if let shadow = style.shadow {
      styled = applyShadow(shadow, to: styled)
    }

    if style.visuallyHidden {
      styled = AnyView(styled.frame(width: 1, height: 1).opacity(0))
    } else if let opacity = style.opacity {
      styled = AnyView(styled.opacity(opacity))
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
