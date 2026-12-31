import Foundation
import SwiftUI

@MainActor struct EweNavigationTitle: View {
  let node: NodeRecord
  var body: some View { Text(node.text ?? "").font(.title).accessibilityAddTraits(.isHeader) }
}

@MainActor struct EweSheetTitle: View {
  let node: NodeRecord
  var body: some View { Text(node.text ?? "").font(.headline).accessibilityAddTraits(.isHeader) }
}

@MainActor struct EweListFooter: View {
  let node: NodeRecord
  var body: some View { Text(node.text ?? "").font(.footnote).foregroundStyle(.secondary) }
}

@MainActor struct EweToolbarButton: View {
  let node: NodeRecord
  let action: () -> Void
  var body: some View {
    Button(node.text ?? "", action: action)
      .disabled(node.props[.enabled] == .bool(false))
      .accessibilityLabel(node.props[.a11yLabel]?.description ?? node.text ?? "")
  }
}

@MainActor struct EweSubmitButton: View {
  let node: NodeRecord
  var expandWidth = false
  let action: () -> Void
  @Environment(\.eweDesignStyle) private var designStyle
  @Environment(\.colorScheme) private var colorScheme

  var body: some View {
    let labelColor: Color =
      designStyle == .gpuiKit && colorScheme == .dark ? Color.black : Color.white
    Button(action: action) {
      Text(node.text ?? "")
        .fontWeight(.semibold)
        .lineLimit(1)
        .fixedSize(horizontal: !expandWidth, vertical: false)
        .padding(.horizontal, designStyle == .appleIOS ? 18 : 14)
        .padding(.vertical, designStyle == .appleIOS ? 11 : 8)
        .frame(maxWidth: expandWidth ? .infinity : nil, minHeight: designStyle == .appleIOS ? 44 : 34)
        .foregroundStyle(labelColor)
        .background {
          if designStyle == .appleIOS {
            Capsule().fill(Color.accentColor)
          } else {
            RoundedRectangle(cornerRadius: 6).fill(Color.primary)
          }
        }
        .contentShape(Rectangle())
    }
    .buttonStyle(.plain)
  }
}

@MainActor struct EweCancelButton: View {
  let node: NodeRecord
  var expandWidth = false
  let action: () -> Void
  @Environment(\.eweDesignStyle) private var designStyle

  var body: some View {
    Button(role: .cancel, action: action) {
      Text(node.text ?? "")
        .fontWeight(designStyle == .appleIOS ? .medium : .regular)
        .lineLimit(1)
        .fixedSize(horizontal: !expandWidth, vertical: false)
        .padding(.horizontal, designStyle == .appleIOS ? 18 : 14)
        .padding(.vertical, designStyle == .appleIOS ? 11 : 8)
        .frame(maxWidth: expandWidth ? .infinity : nil, minHeight: designStyle == .appleIOS ? 44 : 34)
        .foregroundStyle(.primary)
        .background {
          if designStyle == .appleIOS {
            #if os(iOS)
              Capsule().fill(Color(uiColor: .tertiarySystemFill))
            #else
              Capsule().fill(Color.secondary.opacity(0.16))
            #endif
          } else {
            RoundedRectangle(cornerRadius: 6)
              .stroke(Color.secondary.opacity(0.35), lineWidth: 1)
          }
        }
        .contentShape(Rectangle())
    }
    .buttonStyle(.plain)
  }
}

@MainActor struct EweDestructiveButton: View {
  let node: NodeRecord
  var expandWidth = false
  let action: () -> Void
  @Environment(\.eweDesignStyle) private var designStyle

  var body: some View {
    Button(role: .destructive, action: action) {
      Text(node.text ?? "")
        .fontWeight(.semibold)
        .lineLimit(1)
        .fixedSize(horizontal: !expandWidth, vertical: false)
        .padding(.horizontal, designStyle == .appleIOS ? 18 : 14)
        .padding(.vertical, designStyle == .appleIOS ? 11 : 8)
        .frame(maxWidth: expandWidth ? .infinity : nil, minHeight: designStyle == .appleIOS ? 44 : 34)
        .foregroundStyle(Color.white)
        .background {
          #if os(iOS)
            let red = Color(uiColor: .systemRed)
          #else
            let red = Color.red
          #endif
          if designStyle == .appleIOS {
            Capsule().fill(red)
          } else {
            RoundedRectangle(cornerRadius: 6).fill(red)
          }
        }
        .contentShape(Rectangle())
    }
    .buttonStyle(.plain)
  }
}

@MainActor struct EweCheckmarkButton: View {
  let node: NodeRecord
  let checked: Bool
  let action: () -> Void
  var body: some View {
    Button(action: action) {
      Image(systemName: checked ? "checkmark.circle.fill" : "circle")
        .font(.title3)
        .foregroundStyle(checked ? Color.secondary : Color.accentColor)
        .frame(minWidth: 44, minHeight: 44)
        .contentShape(Rectangle())
    }
    .buttonStyle(.borderless)
    .disabled(node.props[.enabled] == .bool(false))
    .accessibilityLabel(node.props[.a11yLabel]?.description ?? node.text ?? "")
  }
}

/// Native radio choice button that dispatches selection events.
@MainActor struct EweRadio<Children: View>: View {
  let node: NodeRecord
  let hasImageChild: Bool
  let children: Children
  let onSelect: () -> Void

  init(
    node: NodeRecord,
    hasImageChild: Bool = false,
    @ViewBuilder children: () -> Children,
    onSelect: @escaping () -> Void
  ) {
    self.node = node
    self.hasImageChild = hasImageChild
    self.children = children()
    self.onSelect = onSelect
  }

  private var checked: Bool { node.props[.checked] == .bool(true) }

  private var displayLabel: String? {
    if let text = node.text, !text.isEmpty { return text }
    if !hasImageChild, let a11y = node.props[.a11yLabel]?.description, !a11y.isEmpty {
      return a11y
    }
    return nil
  }

  var body: some View {
    Button(action: onSelect) {
      HStack(spacing: 8) {
        if !hasImageChild {
          Image(systemName: checked ? "largecircle.fill.circle" : "circle")
            .foregroundStyle(checked ? Color.accentColor : Color.secondary)
        }
        VStack(alignment: .leading, spacing: 2) {
          if let label = displayLabel {
            Text(label)
              .fixedSize(horizontal: false, vertical: true)
          }
          children
        }
      }
      .padding(.vertical, 2)
      .contentShape(Rectangle())
    }
    .buttonStyle(.plain)
    .accessibilityAddTraits(checked ? .isSelected : [])
    .accessibilityValue(checked ? "Selected" : "Unselected")
  }
}

/// Native pressable toggle button with pressed state.
@MainActor struct EweToggleButton<Children: View>: View {
  let node: NodeRecord
  let children: Children
  let onToggle: (Bool) -> Void

  init(node: NodeRecord, @ViewBuilder children: () -> Children, onToggle: @escaping (Bool) -> Void) {
    self.node = node
    self.children = children()
    self.onToggle = onToggle
  }

  private var checked: Bool { node.props[.checked] == .bool(true) }

  var body: some View {
    Toggle(
      isOn: Binding(
        get: { checked },
        set: { next in onToggle(next) }
      )
    ) {
      HStack(spacing: 6) {
        children
        if let label = node.text, !label.isEmpty {
          Text(label)
            .lineLimit(1)
            .fixedSize(horizontal: true, vertical: false)
        }
      }
    }
    .toggleStyle(.button)
    .accessibilityAddTraits(checked ? .isSelected : [])
  }
}

/// Multiline text editor with placeholder, read-only, and custom background support.
@MainActor struct EweTextarea: View {
  let node: NodeRecord
  let bridge: EventBridge
  @State private var text = ""
  @FocusState private var isFocused: Bool
  @Environment(\.eweSheetDraft) private var sheetDraft

  private var classTokens: [Substring] {
    (node.props[.utilityClasses]?.description ?? "").split(whereSeparator: { $0.isWhitespace })
  }

  private var placeholder: String {
    node.props[.placeholder]?.description ?? ""
  }

  private var isReadOnly: Bool {
    classTokens.contains("input-read-only")
  }

  private var wantsFocus: Bool {
    classTokens.contains("focus-on-update")
  }

  private var resolvedMinHeight: CGFloat {
    if case .length(let pts, "pt") = node.props[.height], pts > 0 { return CGFloat(pts) }
    if classTokens.contains("kit-form-bio") { return 118 }
    if classTokens.contains(where: { $0.hasPrefix("editor-") || $0.hasPrefix("kit-editor-") }) {
      return 180
    }
    return 80
  }

  var body: some View {
    if classTokens.contains("editor-code-surface") {
      EweCodeEditorView(node: node, bridge: bridge)
    } else {
      plainTextAreaBody
    }
  }

  @ViewBuilder
  private var plainTextAreaBody: some View {
    let binding = Binding<String>(
      get: { sheetDraft?.value(for: node) ?? text },
      set: { value in
        guard !isReadOnly else { return }
        if let sheetDraft {
          sheetDraft.set(value, for: node)
        } else {
          text = value
        }
        bridge.send(.change, node: node.id, value: value)
      }
    )
    ZStack(alignment: .topLeading) {
      if isReadOnly {
        ScrollView {
          Text(binding.wrappedValue)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.horizontal, 4)
            .padding(.vertical, 6)
        }
        .frame(minHeight: resolvedMinHeight)
      } else {
        TextEditor(text: binding)
          .scrollContentBackground(.hidden)
          .focused($isFocused)
          .frame(minHeight: resolvedMinHeight)
      }
      if binding.wrappedValue.isEmpty && !placeholder.isEmpty {
        Text(placeholder)
          .foregroundStyle(.secondary)
          .padding(.horizontal, 5)
          .padding(.vertical, 8)
          .allowsHitTesting(false)
      }
    }
    .onAppear {
      text = node.props[.value]?.description ?? ""
      if wantsFocus && !isReadOnly { isFocused = true }
    }
    .onChange(of: node.props[.value]) { _, updated in
      if sheetDraft != nil {
        sheetDraft?.set(nil, for: node)
      } else {
        let next = updated?.description ?? ""
        if next != text { text = next }
      }
    }
    .onChange(of: wantsFocus) { _, shouldFocus in
      if shouldFocus && !isReadOnly { isFocused = true }
    }
  }
}

/// Bounds, step, and scale rules for sliders and range sliders.
struct SliderSpec: Equatable, Sendable {
  let min: Double
  let max: Double
  let step: Double
  let logarithmic: Bool

  init(min: Double = 0, max: Double = 100, step: Double = 1, logarithmic: Bool = false) {
    let validMin = min.isFinite ? min : 0
    let validMax = max.isFinite && max > validMin ? max : validMin + 100
    let validStep = step.isFinite && step > 0 ? step : 1
    self.min = validMin
    self.max = validMax
    self.step = validStep
    self.logarithmic = logarithmic && validMin > 0 && validMax > validMin
  }

  @MainActor init(node: NodeRecord, fallback: NodeRecord? = nil) {
    let minVal = Self.parseDouble(node.props[.rangeMin] ?? fallback?.props[.rangeMin]) ?? 0
    let maxVal = Self.parseDouble(node.props[.rangeMax] ?? fallback?.props[.rangeMax]) ?? 100
    let stepVal = Self.parseDouble(node.props[.rangeStep] ?? fallback?.props[.rangeStep]) ?? 1
    let scaleName = (node.props[.sliderScale] ?? fallback?.props[.sliderScale])?.description.lowercased()
    self.init(min: minVal, max: maxVal, step: stepVal, logarithmic: scaleName == "logarithmic")
  }

  static func parseDouble(_ value: Value?) -> Double? {
    guard let text = value?.description, let parsed = Double(text), parsed.isFinite else {
      return nil
    }
    return parsed
  }

  func clamp(_ value: Double) -> Double {
    Swift.min(Swift.max(value, min), max)
  }

  func snap(_ value: Double) -> Double {
    let clamped = clamp(value)
    let steps = ((clamped - min) / step).rounded()
    return clamp(min + steps * step)
  }

  func fraction(for value: Double) -> Double {
    let clamped = clamp(value)
    if logarithmic {
      let denom = log(max) - log(min)
      guard denom > 0 else { return 0 }
      return Swift.min(Swift.max((log(clamped) - log(min)) / denom, 0), 1)
    }
    let span = max - min
    guard span > 0 else { return 0 }
    return Swift.min(Swift.max((clamped - min) / span, 0), 1)
  }

  func value(for fraction: Double) -> Double {
    let t = Swift.min(Swift.max(fraction, 0), 1)
    let raw: Double
    if logarithmic {
      raw = exp(log(min) + t * (log(max) - log(min)))
    } else {
      raw = min + t * (max - min)
    }
    return snap(raw)
  }

  func format(_ value: Double) -> String {
    let snapped = snap(value)
    if snapped.rounded() == snapped && step.rounded() == step {
      return String(Int64(snapped))
    }
    return String(format: "%g", snapped)
  }
}

/// Native single-thumb slider wired to wire bounds and change events.
@MainActor struct EweSlider: View {
  let node: NodeRecord
  let onChange: (String) -> Void
  @State private var current: Double = 0
  @State private var initialized = false
  @State private var isDragging = false
  @State private var lastSent: String? = nil
  @Environment(\.eweDesignStyle) private var designStyle

  private var spec: SliderSpec { SliderSpec(node: node) }

  private var propValue: Double {
    spec.clamp(SliderSpec.parseDouble(node.props[.value]) ?? spec.min)
  }

  private var isVertical: Bool {
    node.props[.axis] == .axis("Vertical")
  }

  private var isDisabled: Bool {
    node.props[.enabled] == .bool(false)
  }

  var body: some View {
    let activeSpec = spec
    let label = node.text ?? node.props[.a11yLabel]?.description ?? ""
    if let channel = ColorChannelKind.parse(node.props[.utilityClasses]?.description ?? "") {
      EweColorChannelSlider(
        channel: channel,
        spec: activeSpec,
        value: initialized ? current : propValue,
        disabled: isDisabled,
        label: label,
        onEditingChanged: { editing in
          isDragging = editing
        }
      ) { next in
        current = next
        initialized = true
        let formatted = activeSpec.format(next)
        if formatted != lastSent {
          lastSent = formatted
          onChange(formatted)
        }
      }
      .onAppear {
        current = propValue
        initialized = true
        lastSent = activeSpec.format(propValue)
      }
      .onChange(of: node.props[.value]) { _, _ in
        guard !isDragging else { return }
        current = propValue
        lastSent = activeSpec.format(propValue)
      }
      .accessibilityValue(activeSpec.format(initialized ? current : propValue))
    } else if isVertical {
      let fraction = activeSpec.fraction(for: initialized ? current : propValue)
      let thumbDiameter: CGFloat = designStyle == .appleIOS ? 24 : 16
      let trackThickness: CGFloat = designStyle == .appleIOS ? 6 : 4
      GeometryReader { proxy in
        let usableHeight = max(1, proxy.size.height - thumbDiameter)
        let activeHeight = CGFloat(fraction) * usableHeight
        let thumbY = usableHeight - activeHeight

        ZStack(alignment: .bottom) {
          Capsule()
            .fill(Color.secondary.opacity(0.24))
            .frame(width: trackThickness)
            .padding(.vertical, thumbDiameter / 2)

          Capsule()
            .fill(designStyle == .appleIOS ? Color.accentColor : Color.primary)
            .frame(width: trackThickness, height: activeHeight)
            .padding(.bottom, thumbDiameter / 2)

          Circle()
            .fill(Color.white)
            .overlay(
              Circle().stroke(
                designStyle == .appleIOS ? Color.black.opacity(0.08) : Color.primary,
                lineWidth: designStyle == .appleIOS ? 0.5 : 1.5))
            .shadow(
              color: designStyle == .appleIOS ? Color.black.opacity(0.18) : .clear,
              radius: 3, x: 0, y: 1.5)
            .frame(width: thumbDiameter, height: thumbDiameter)
            .offset(y: -(activeHeight))
            .frame(maxHeight: .infinity, alignment: .bottom)
            .offset(y: 0)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .center)
        .contentShape(Rectangle())
        .gesture(
          DragGesture(minimumDistance: 0)
            .onChanged { gesture in
              guard !isDisabled else { return }
              let t = 1.0 - Double((gesture.location.y - thumbDiameter / 2) / usableHeight)
              let next = activeSpec.value(for: t)
              current = next
              initialized = true
              onChange(activeSpec.format(next))
            }
        )
        .onAppear {
          _ = thumbY
          current = propValue
          initialized = true
        }
      }
      .frame(width: 32, height: 140)
      .onChange(of: node.props[.value]) { _, _ in
        current = propValue
      }
      .accessibilityLabel(label)
      .accessibilityValue(activeSpec.format(initialized ? current : propValue))
    } else if designStyle == .gpuiKit {
      let fraction = activeSpec.fraction(for: initialized ? current : propValue)
      GeometryReader { proxy in
        let thumbSize: CGFloat = 16
        let usableWidth = max(1, proxy.size.width - thumbSize)
        let thumbX = CGFloat(fraction) * usableWidth

        ZStack(alignment: .leading) {
          Capsule()
            .fill(Color.secondary.opacity(0.25))
            .frame(height: 4)
            .padding(.horizontal, thumbSize / 2)

          Capsule()
            .fill(Color.primary)
            .frame(width: max(0, thumbX), height: 4)
            .padding(.leading, thumbSize / 2)

          Circle()
            .fill(Color.white)
            .overlay(Circle().stroke(Color.primary, lineWidth: 1.5))
            .frame(width: thumbSize, height: thumbSize)
            .offset(x: thumbX)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
        .contentShape(Rectangle())
        .gesture(
          DragGesture(minimumDistance: 0)
            .onChanged { gesture in
              guard !isDisabled else { return }
              let t = Double((gesture.location.x - thumbSize / 2) / usableWidth)
              let next = activeSpec.value(for: t)
              current = next
              initialized = true
              onChange(activeSpec.format(next))
            }
        )
      }
      .frame(minHeight: 28)
      .onAppear {
        current = propValue
        initialized = true
      }
      .onChange(of: node.props[.value]) { _, _ in
        current = propValue
      }
      .accessibilityLabel(label)
      .accessibilityValue(activeSpec.format(initialized ? current : propValue))
    } else {
      Group {
        if activeSpec.logarithmic {
          Slider(
            value: Binding(
              get: { activeSpec.fraction(for: initialized ? current : propValue) },
              set: { fraction in
                let next = activeSpec.value(for: fraction)
                current = next
                initialized = true
                onChange(activeSpec.format(next))
              }
            ),
            in: 0...1
          ) {
            Text(label)
          }
        } else {
          Slider(
            value: Binding(
              get: { initialized ? current : propValue },
              set: { next in
                let snapped = activeSpec.snap(next)
                current = snapped
                initialized = true
                onChange(activeSpec.format(snapped))
              }
            ),
            in: activeSpec.min...activeSpec.max,
            step: activeSpec.step
          ) {
            Text(label)
          }
        }
      }
      .onAppear {
        current = propValue
        initialized = true
      }
      .onChange(of: node.props[.value]) { _, _ in
        current = propValue
      }
      .accessibilityValue(activeSpec.format(initialized ? current : propValue))
    }
  }
}

private enum ColorChannelKind {
  case hue
  case saturation(h: Double, l: Double)
  case lightness(h: Double, s: Double)
  case alpha(h: Double, s: Double, l: Double)

  static func parse(_ classes: String) -> ColorChannelKind? {
    let tokens = classes.split(whereSeparator: { $0.isWhitespace })
    func number(prefix: String, fallback: Double) -> Double {
      guard let token = tokens.first(where: { $0.hasPrefix(prefix) }),
        let parsed = Double(token.dropFirst(prefix.count)), parsed.isFinite
      else { return fallback }
      return parsed
    }
    if tokens.contains("picker-slider-hue") {
      return .hue
    }
    if tokens.contains("picker-slider-saturation") {
      return .saturation(
        h: number(prefix: "picker-hsla-h-", fallback: 0),
        l: number(prefix: "picker-hsla-l-", fallback: 50))
    }
    if tokens.contains("picker-slider-lightness") {
      return .lightness(
        h: number(prefix: "picker-hsla-h-", fallback: 0),
        s: number(prefix: "picker-hsla-s-", fallback: 100))
    }
    if tokens.contains("picker-slider-alpha") {
      return .alpha(
        h: number(prefix: "picker-hsla-h-", fallback: 0),
        s: number(prefix: "picker-hsla-s-", fallback: 100),
        l: number(prefix: "picker-hsla-l-", fallback: 50))
    }
    return nil
  }

  static func hslColor(h: Double, s: Double, l: Double, a: Double = 1.0) -> Color {
    let hue = ((h.truncatingRemainder(dividingBy: 360)) + 360).truncatingRemainder(dividingBy: 360)
    let sat = min(max(s, 0), 100) / 100.0
    let lit = min(max(l, 0), 100) / 100.0
    let c = (1.0 - abs(2.0 * lit - 1.0)) * sat
    let x = c * (1.0 - abs((hue / 60.0).truncatingRemainder(dividingBy: 2.0) - 1.0))
    let m = lit - c / 2.0
    let (r1, g1, b1): (Double, Double, Double)
    switch hue {
    case ..<60: (r1, g1, b1) = (c, x, 0)
    case ..<120: (r1, g1, b1) = (x, c, 0)
    case ..<180: (r1, g1, b1) = (0, c, x)
    case ..<240: (r1, g1, b1) = (0, x, c)
    case ..<300: (r1, g1, b1) = (x, 0, c)
    default: (r1, g1, b1) = (c, 0, x)
    }
    return Color(.sRGB, red: r1 + m, green: g1 + m, blue: b1 + m, opacity: min(max(a, 0), 1))
  }
}

@MainActor private struct EweColorChannelSlider: View {
  let channel: ColorChannelKind
  let spec: SliderSpec
  let value: Double
  let disabled: Bool
  let label: String
  var onEditingChanged: (Bool) -> Void = { _ in }
  let onChange: (Double) -> Void

  private var gradientColors: [Color] {
    switch channel {
    case .hue:
      return stride(from: 0.0, through: 360.0, by: 60.0).map {
        ColorChannelKind.hslColor(h: $0, s: 100, l: 50)
      }
    case .saturation(let h, let l):
      return [
        ColorChannelKind.hslColor(h: h, s: 0, l: l),
        ColorChannelKind.hslColor(h: h, s: 100, l: l),
      ]
    case .lightness(let h, let s):
      return [
        ColorChannelKind.hslColor(h: h, s: s, l: 0),
        ColorChannelKind.hslColor(h: h, s: s, l: 50),
        ColorChannelKind.hslColor(h: h, s: s, l: 100),
      ]
    case .alpha(let h, let s, let l):
      return [
        ColorChannelKind.hslColor(h: h, s: s, l: l, a: 0),
        ColorChannelKind.hslColor(h: h, s: s, l: l, a: 1),
      ]
    }
  }

  private var isAlpha: Bool {
    if case .alpha = channel { return true }
    return false
  }

  var body: some View {
    let fraction = spec.fraction(for: value)
    GeometryReader { proxy in
      let thumbSize: CGFloat = 20
      let trackHeight: CGFloat = 12
      let usableWidth = max(1, proxy.size.width - thumbSize)
      let thumbX = CGFloat(fraction) * usableWidth

      ZStack(alignment: .leading) {
        ZStack {
          if isAlpha {
            Canvas { context, size in
              let tile: CGFloat = 4
              let cols = Int(ceil(size.width / tile))
              let rows = Int(ceil(size.height / tile))
              for row in 0..<rows {
                for col in 0..<cols {
                  let dark = (row + col).isMultiple(of: 2)
                  let rect = CGRect(
                    x: CGFloat(col) * tile, y: CGFloat(row) * tile, width: tile, height: tile)
                  context.fill(
                    Path(rect),
                    with: .color(dark ? Color(.sRGB, white: 0.82, opacity: 1) : .white))
                }
              }
            }
          }
          LinearGradient(colors: gradientColors, startPoint: .leading, endPoint: .trailing)
        }
        .frame(height: trackHeight)
        .clipShape(Capsule())
        .overlay(Capsule().stroke(Color.primary.opacity(0.14), lineWidth: 0.5))
        .padding(.horizontal, thumbSize / 2)

        Circle()
          .fill(Color.white)
          .overlay(Circle().stroke(Color.primary.opacity(0.28), lineWidth: 1.5))
          .shadow(color: Color.black.opacity(0.22), radius: 2, x: 0, y: 1)
          .frame(width: thumbSize, height: thumbSize)
          .offset(x: thumbX)
      }
      .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
      .contentShape(Rectangle())
      .gesture(
        DragGesture(minimumDistance: 0, coordinateSpace: .local)
          .onChanged { gesture in
            guard !disabled else { return }
            onEditingChanged(true)
            let t = Double((gesture.location.x - thumbSize / 2) / usableWidth)
            let next = spec.value(for: t)
            onChange(next)
          }
          .onEnded { gesture in
            guard !disabled else { return }
            let t = Double((gesture.location.x - thumbSize / 2) / usableWidth)
            let next = spec.value(for: t)
            onChange(next)
            onEditingChanged(false)
          }
      )
    }
    .frame(minHeight: 28)
    .accessibilityLabel(label)
  }
}

/// Native dual-thumb range slider that updates its lower and upper child endpoints.
@MainActor struct EweRangeSlider: View {
  let node: NodeRecord
  let endpoints: [NodeRecord]
  let onChange: (UInt32, String) -> Void
  @State private var lowerValue: Double = 0
  @State private var upperValue: Double = 100
  @State private var initialized = false
  @Environment(\.eweDesignStyle) private var designStyle

  private var spec: SliderSpec { SliderSpec(node: node, fallback: endpoints.first) }

  private func endpointBounds(spec: SliderSpec) -> (Double, Double) {
    let rawLower = SliderSpec.parseDouble(endpoints.first?.props[.value]) ?? spec.min
    let rawUpper = SliderSpec.parseDouble(endpoints.dropFirst().first?.props[.value]) ?? spec.max
    let clampedLower = spec.clamp(rawLower)
    let clampedUpper = Swift.max(clampedLower, spec.clamp(rawUpper))
    return (clampedLower, clampedUpper)
  }

  var body: some View {
    let activeSpec = spec
    let bounds = endpointBounds(spec: activeSpec)
    let low = initialized ? lowerValue : bounds.0
    let high = initialized ? upperValue : bounds.1
    let lowFraction = activeSpec.fraction(for: low)
    let highFraction = activeSpec.fraction(for: high)
    let disabled = node.props[.enabled] == .bool(false)
    let isIOS = designStyle == .appleIOS
    let thumbDiameter: CGFloat = isIOS ? 26 : 16
    let trackHeight: CGFloat = isIOS ? 6 : 4
    let fillColor: Color = isIOS ? Color.accentColor : Color.primary

    GeometryReader { proxy in
      let trackWidth = max(1, proxy.size.width - thumbDiameter)
      let lowX = CGFloat(lowFraction) * trackWidth
      let highX = CGFloat(highFraction) * trackWidth

      ZStack(alignment: .leading) {
        Capsule()
          .fill(Color.secondary.opacity(0.24))
          .frame(height: trackHeight)
          .padding(.horizontal, thumbDiameter / 2)

        Capsule()
          .fill(fillColor)
          .frame(width: max(0, highX - lowX), height: trackHeight)
          .offset(x: lowX + thumbDiameter / 2)

        Circle()
          .fill(Color.white)
          .overlay(
            Circle().stroke(
              isIOS ? Color.black.opacity(0.08) : Color.primary,
              lineWidth: isIOS ? 0.5 : 1.5))
          .shadow(
            color: isIOS ? Color.black.opacity(0.18) : .clear,
            radius: 3, x: 0, y: 1.5)
          .frame(width: thumbDiameter, height: thumbDiameter)
          .offset(x: lowX)
          .gesture(
            DragGesture(minimumDistance: 0)
              .onChanged { gesture in
                guard !disabled, let lowerNode = endpoints.first else { return }
                let fraction = Double((gesture.location.x - thumbDiameter / 2) / trackWidth)
                let candidate = Swift.min(activeSpec.value(for: fraction), high)
                if candidate != lowerValue || !initialized {
                  lowerValue = candidate
                  upperValue = high
                  initialized = true
                  onChange(lowerNode.id, activeSpec.format(candidate))
                }
              }
          )
          .accessibilityLabel(endpoints.first?.props[.a11yLabel]?.description ?? "Minimum")
          .accessibilityValue(activeSpec.format(low))

        Circle()
          .fill(Color.white)
          .overlay(
            Circle().stroke(
              isIOS ? Color.black.opacity(0.08) : Color.primary,
              lineWidth: isIOS ? 0.5 : 1.5))
          .shadow(
            color: isIOS ? Color.black.opacity(0.18) : .clear,
            radius: 3, x: 0, y: 1.5)
          .frame(width: thumbDiameter, height: thumbDiameter)
          .offset(x: highX)
          .gesture(
            DragGesture(minimumDistance: 0)
              .onChanged { gesture in
                guard !disabled, let upperNode = endpoints.dropFirst().first else { return }
                let fraction = Double((gesture.location.x - thumbDiameter / 2) / trackWidth)
                let candidate = Swift.max(activeSpec.value(for: fraction), low)
                if candidate != upperValue || !initialized {
                  lowerValue = low
                  upperValue = candidate
                  initialized = true
                  onChange(upperNode.id, activeSpec.format(candidate))
                }
              }
          )
          .accessibilityLabel(endpoints.dropFirst().first?.props[.a11yLabel]?.description ?? "Maximum")
          .accessibilityValue(activeSpec.format(high))
      }
      .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
    }
    .frame(minHeight: 32)
    .onAppear {
      lowerValue = bounds.0
      upperValue = bounds.1
      initialized = true
    }
    .onChange(of: endpoints.first?.props[.value]) { _, _ in
      let updated = endpointBounds(spec: spec)
      lowerValue = updated.0
      upperValue = updated.1
    }
    .onChange(of: endpoints.dropFirst().first?.props[.value]) { _, _ in
      let updated = endpointBounds(spec: spec)
      lowerValue = updated.0
      upperValue = updated.1
    }
  }
}

/// Native select picker when options carry values, or a child container otherwise.
@MainActor struct EweSelect<Children: View>: View {
  let node: NodeRecord
  let optionNodes: [NodeRecord]
  let children: Children
  let spacing: CGFloat?
  let alignment: HorizontalAlignment
  let onSelect: (String) -> Void

  init(
    node: NodeRecord,
    optionNodes: [NodeRecord],
    spacing: CGFloat?,
    alignment: HorizontalAlignment,
    onSelect: @escaping (String) -> Void,
    @ViewBuilder children: () -> Children
  ) {
    self.node = node
    self.optionNodes = optionNodes
    self.spacing = spacing
    self.alignment = alignment
    self.onSelect = onSelect
    self.children = children()
  }

  private var usesNativeMenu: Bool {
    node.actions[.change] != nil
      && !optionNodes.isEmpty
      && optionNodes.allSatisfy { $0.props[.value] != nil && $0.actions[.tap] == nil }
  }

  var body: some View {
    if usesNativeMenu {
      let selectedValue = node.props[.value]?.description ?? ""
      let selectedLabel =
        optionNodes.first(where: { $0.props[.value]?.description == selectedValue })?.text
        ?? node.props[.placeholder]?.description
        ?? node.text
        ?? selectedValue
      Menu {
        ForEach(optionNodes, id: \.renderIdentity) { option in
          let optionValue = option.props[.value]?.description ?? ""
          Button {
            onSelect(optionValue)
          } label: {
            if optionValue == selectedValue {
              Label(option.text ?? optionValue, systemImage: "checkmark")
            } else {
              Text(option.text ?? optionValue)
            }
          }
          .disabled(option.props[.enabled] == .bool(false))
        }
      } label: {
        HStack(spacing: 6) {
          Text(selectedLabel)
            .lineLimit(1)
          Image(systemName: "chevron.up.chevron.down")
            .font(.system(size: 11, weight: .semibold))
            .foregroundStyle(.secondary)
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 7)
        .frame(minHeight: 36)
        .background(Color.secondary.opacity(0.1), in: RoundedRectangle(cornerRadius: 8))
      }
      .accessibilityValue(selectedLabel)
    } else {
      VStack(alignment: alignment, spacing: spacing) {
        children
      }
      .accessibilityValue(node.props[.value]?.description ?? "")
    }
  }
}

/// Native combobox that renders its children or a standalone editable text field.
@MainActor struct EweCombobox<Children: View>: View {
  let node: NodeRecord
  let hasChildren: Bool
  let spacing: CGFloat?
  let alignment: HorizontalAlignment
  let bridge: EventBridge
  let children: Children
  @State private var query = ""

  init(
    node: NodeRecord,
    hasChildren: Bool,
    spacing: CGFloat?,
    alignment: HorizontalAlignment,
    bridge: EventBridge,
    @ViewBuilder children: () -> Children
  ) {
    self.node = node
    self.hasChildren = hasChildren
    self.spacing = spacing
    self.alignment = alignment
    self.bridge = bridge
    self.children = children()
  }

  var body: some View {
    if hasChildren {
      VStack(alignment: alignment, spacing: spacing) {
        children
      }
      .accessibilityValue(node.props[.value]?.description ?? "")
    } else {
      let binding = Binding<String>(
        get: { query },
        set: { value in
          query = value
          bridge.send(.change, node: node.id, value: value)
        }
      )
      TextField(node.props[.placeholder]?.description ?? node.text ?? "", text: binding)
        .textFieldStyle(.roundedBorder)
        .onSubmit { bridge.send(.submit, node: node.id, value: query) }
        .onAppear { query = node.props[.value]?.description ?? "" }
        .onChange(of: node.props[.value]) { _, updated in
          let next = updated?.description ?? ""
          if next != query { query = next }
        }
    }
  }
}
