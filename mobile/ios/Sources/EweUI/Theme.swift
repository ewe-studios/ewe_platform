import Foundation
import SwiftUI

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

  private static func supports(_ property: String, _ value: String) -> Bool {
    switch property {
    case "color", "background", "border-color": color(value) != nil
    case "justify-content": value == "center"
    case "max-width", "max-height": value == "100%"
    default: length(value) != nil
    }
  }

  static func length(_ value: String) -> CGFloat? {
    let number = value.hasSuffix("px") || value.hasSuffix("pt") ? String(value.dropLast(2)) : value
    guard let points = Double(number), points.isFinite, points >= 0 else { return nil }
    return CGFloat(points)
  }

  static func color(_ string: String) -> Color? {
    guard string.hasPrefix("#") else { return nil }
    var hex = String(string.dropFirst())
    if hex.count == 3 || hex.count == 4 { hex = hex.map { String(repeating: String($0), count: 2) }.joined() }
    if hex.count == 6 { hex += "ff" }
    guard hex.count == 8, let rgba = UInt32(hex, radix: 16) else { return nil }
    func channel(_ shift: Int) -> Double { Double((rgba >> shift) & 255) / 255 }
    return Color(.sRGB, red: channel(24), green: channel(16), blue: channel(8), opacity: channel(0))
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

struct EweNodeStyle: ViewModifier {
  let theme: EweTheme
  let node: NodeRecord
  var sizeNode = false
  @Environment(\.colorScheme) private var scheme
  @ScaledMetric private var fontScale: CGFloat = 1

  func body(content: Content) -> some View {
    let classes = node.props[.utilityClasses]?.description ?? ""
    let values = theme.values(classes, dark: scheme == .dark)
    var padding = values["padding"].flatMap(EweTheme.length) ?? 0
    if case .length(let points, "pt") = node.props[.padding] { padding = CGFloat(points) }
    var color = values["color"].flatMap(EweTheme.color)
    if case .color(let token) = node.props[.color] { color = theme.colors[token] }
    var background = values["background"].flatMap(EweTheme.color)
    if case .color(let token) = node.props[.background] { background = theme.colors[token] }
    let fontSize = values["font-size"].flatMap(EweTheme.length)
    var font = fontSize.map { Font.system(size: $0 * fontScale) }
    if case .font(let token) = node.props[.font] { font = theme.fonts[token] }
    let radius = values["border-radius"].flatMap(EweTheme.length) ?? 0
    let border = values["border-color"].flatMap(EweTheme.color)
    let lineHeight = node.kind == .text ? values["line-height"].flatMap(EweTheme.length) : nil
    var view = AnyView(content)
    if let lineHeight {
      let points = lineHeight * fontScale
      if #available(iOS 26, macOS 26, *) {
        view = AnyView(view.lineHeight(.exact(points: points)))
      } else {
        view = AnyView(view.frame(minHeight: points))
      }
    }
    let centeredStack = node.kind == .stack && values["justify-content"] == "center"
    let size = NodeSize(
      node: node, limitWidth: values["max-width"] == "100%",
      limitHeight: values["max-height"] == "100%")
    if sizeNode && centeredStack {
      view = AnyView(view.padding(padding).modifier(size))
    } else {
      if sizeNode { view = AnyView(view.modifier(size)) }
      view = AnyView(view.padding(padding))
    }
    let styled = view
      .modifier(PulseStyle(enabled: classes.split(separator: " ").contains("animate-pulse")))
      .foregroundColor(color)
    if radius > 0 {
      view = AnyView(styled.background(
        background ?? Color.clear, in: RoundedRectangle(cornerRadius: radius, style: .circular)))
    } else {
      view = AnyView(styled.background(background ?? Color.clear))
    }
    if let border {
      view = AnyView(view.overlay(
        RoundedRectangle(cornerRadius: radius, style: .circular)
          .stroke(border, lineWidth: 2)))
    }
    return view.transformEnvironment(\.font) { if let font { $0 = font } }
  }
}
