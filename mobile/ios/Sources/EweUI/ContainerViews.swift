import SwiftUI

/// Configurable layout and auto-dismiss timing for hoisted floating notifications on Apple platforms.
public struct EweFloatingNotificationConfig: Sendable, Equatable {
  public var topPadding: CGFloat
  public var horizontalMargin: CGFloat
  public var maxWidth: CGFloat
  public var autoDismissMs: UInt64

  public init(
    topPadding: CGFloat = 12,
    horizontalMargin: CGFloat = 16,
    maxWidth: CGFloat = 360,
    autoDismissMs: UInt64 = 4000
  ) {
    self.topPadding = topPadding
    self.horizontalMargin = horizontalMargin
    self.maxWidth = maxWidth
    self.autoDismissMs = autoDismissMs
  }
}

/// Renders a hoisted floating notification banner with optional manual close and auto-dismiss.
@MainActor struct EweFloatingNotificationBanner<Content: View>: View {
  let contentSignature: String
  let wrapAsToastCard: Bool
  let autoDismissMs: UInt64?
  let config: EweFloatingNotificationConfig
  @ViewBuilder let content: () -> Content
  @State private var dismissed = false

  var body: some View {
    if !dismissed {
      VStack(spacing: 8) {
        if wrapAsToastCard {
          HStack(alignment: .center, spacing: 8) {
            content()
              .frame(maxWidth: .infinity, alignment: .leading)
            Button {
              dismissed = true
            } label: {
              Image(systemName: "xmark")
                .font(.system(size: 13, weight: .semibold))
                .foregroundStyle(.secondary)
                .frame(width: 28, height: 28)
                .contentShape(Circle())
            }
            .buttonStyle(.plain)
            .accessibilityIdentifier("ewe-notification-dismiss")
            .accessibilityLabel("Dismiss notification")
          }
          .padding(.leading, 14)
          .padding(.trailing, 8)
          .padding(.vertical, 10)
          .frame(maxWidth: config.maxWidth)
          #if os(iOS)
            .background(
              Color(uiColor: .secondarySystemGroupedBackground),
              in: RoundedRectangle(cornerRadius: 12)
            )
          #else
            .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 12))
          #endif
          .overlay(
            RoundedRectangle(cornerRadius: 12)
              .stroke(Color.primary.opacity(0.12), lineWidth: 1)
          )
          .shadow(color: .black.opacity(0.14), radius: 8, y: 3)
          .padding(.top, config.topPadding)
          .padding(.horizontal, config.horizontalMargin)
          .accessibilityIdentifier("ewe-notification-card")
        } else {
          content()
            .frame(maxWidth: config.maxWidth)
            .padding(.top, config.topPadding)
            .padding(.horizontal, config.horizontalMargin)
        }
        Spacer(minLength: 0)
      }
      .frame(maxWidth: .infinity, maxHeight: .infinity)
      .onChange(of: contentSignature) { _, _ in
        dismissed = false
      }
      .task(id: contentSignature) {
        guard let delayMs = autoDismissMs, delayMs > 0 else { return }
        try? await Task.sleep(nanoseconds: delayMs * 1_000_000)
        if !Task.isCancelled {
          dismissed = true
        }
      }
    }
  }
}

private struct InsideHorizontalScrollKey: EnvironmentKey {
  static let defaultValue = false
}

private struct ServerBaseURLKey: EnvironmentKey {
  static let defaultValue: URL? = nil
}

private struct InsideCarouselSlideKey: EnvironmentKey {
  static let defaultValue = false
}

extension EnvironmentValues {
  var eweInsideHorizontalScroll: Bool {
    get { self[InsideHorizontalScrollKey.self] }
    set { self[InsideHorizontalScrollKey.self] = newValue }
  }

  var eweServerBaseURL: URL? {
    get { self[ServerBaseURLKey.self] }
    set { self[ServerBaseURLKey.self] = newValue }
  }

  var eweInsideCarouselSlide: Bool {
    get { self[InsideCarouselSlideKey.self] }
    set { self[InsideCarouselSlideKey.self] = newValue }
  }
}

/// Cap a child's width to a percentage of its proposed parent width without stretching short content.
struct EwePercentMaxWidthLayout: Layout {
  let fraction: CGFloat
  let alignment: HorizontalAlignment

  func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
    guard let subview = subviews.first else { return .zero }
    if let width = proposal.width, width.isFinite {
      let cap = max(0, width * fraction)
      let measured = subview.sizeThatFits(ProposedViewSize(width: cap, height: proposal.height))
      return CGSize(width: min(measured.width, cap), height: measured.height)
    }
    return subview.sizeThatFits(proposal)
  }

  func placeSubviews(
    in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()
  ) {
    guard let subview = subviews.first else { return }
    let size = subview.sizeThatFits(ProposedViewSize(width: bounds.width, height: bounds.height))
    let x: CGFloat
    switch alignment {
    case .trailing: x = bounds.maxX - size.width
    case .center: x = bounds.midX - size.width / 2
    default: x = bounds.minX
    }
    subview.place(
      at: CGPoint(x: x, y: bounds.minY),
      proposal: ProposedViewSize(width: bounds.width, height: bounds.height))
  }
}

/// Interactive smooth circular HSV color wheel with a crisp ring indicator.
@MainActor struct EweColorWheelCanvas: View {
  let valueText: String?
  let onSelect: (String) -> Void
  @State private var dragHue: Double? = nil
  @State private var dragSat: Double? = nil

  private var parsed: (Double, Double) {
    if let valueText {
      let parts = valueText.split(separator: ",")
      if parts.count == 2,
         let h = Double(parts[0].trimmingCharacters(in: .whitespaces)),
         let s = Double(parts[1].trimmingCharacters(in: .whitespaces)) {
        return (((h.truncatingRemainder(dividingBy: 360)) + 360).truncatingRemainder(dividingBy: 360), min(100, max(0, s)))
      }
    }
    return (0, 0)
  }

  private func update(location: CGPoint, size: CGSize) {
    guard size.width > 0, size.height > 0 else { return }
    let maxR = 0.48
    let rawDx = Double(location.x / size.width) - 0.5
    let rawDy = Double(location.y / size.height) - 0.5
    let dist = hypot(rawDx, rawDy)
    let clamped = min(dist, maxR)
    let scale = dist > 1e-6 ? clamped / dist : 0.0
    let dx = rawDx * scale
    let dy = rawDy * scale
    let deg = ((atan2(dy, dx) * 180.0 / .pi + 90.0).truncatingRemainder(dividingBy: 360.0) + 360.0)
      .truncatingRemainder(dividingBy: 360.0)
    let sat = min(100.0, max(0.0, (clamped / maxR) * 100.0))
    dragHue = deg
    dragSat = sat
    onSelect("\(Int(deg.rounded())),\(Int(sat.rounded()))")
  }

  var body: some View {
    let activeHue = dragHue ?? parsed.0
    let activeSat = dragSat ?? parsed.1
    GeometryReader { proxy in
      let side = min(proxy.size.width, proxy.size.height)
      let radius = side * 0.48
      let angleRad = (activeHue - 90.0) * .pi / 180.0
      let distPx = CGFloat(activeSat / 100.0) * radius
      let thumbX = proxy.size.width / 2 + cos(angleRad) * distPx
      let thumbY = proxy.size.height / 2 + sin(angleRad) * distPx
      let thumbDiameter = max(12, side * 0.112)
      let stops = (0...12).map { i in
        Color(hue: Double(i) / 12.0, saturation: 1.0, brightness: 1.0)
      }
      ZStack {
        Circle()
          .fill(AngularGradient(gradient: Gradient(colors: stops), center: .center, startAngle: .degrees(-90), endAngle: .degrees(270)))
          .overlay(
            Circle().fill(
              RadialGradient(
                gradient: Gradient(colors: [.white, .white.opacity(0)]),
                center: .center,
                startRadius: 0,
                endRadius: radius)))
          .frame(width: radius * 2, height: radius * 2)
        Circle()
          .fill(Color(hue: activeHue / 360.0, saturation: activeSat / 100.0, brightness: 1.0))
          .frame(width: thumbDiameter, height: thumbDiameter)
          .overlay(Circle().stroke(Color.white, lineWidth: 2.5))
          .overlay(Circle().stroke(Color.black.opacity(0.28), lineWidth: 1).padding(-1.25))
          .shadow(color: .black.opacity(0.32), radius: 3, y: 1)
          .position(x: thumbX, y: thumbY)
      }
      .frame(width: proxy.size.width, height: proxy.size.height)
      .contentShape(Rectangle())
      .gesture(
        DragGesture(minimumDistance: 0)
          .onChanged { value in update(location: value.location, size: proxy.size) }
          .onEnded { value in
            update(location: value.location, size: proxy.size)
            dragHue = nil
            dragSat = nil
          }
      )
    }
  }
}

/// Vector path canvas that renders a decoded DrawingSpec in normalized coordinates.
@MainActor struct EweDrawingCanvas: View {
  let drawing: DrawingSpec
  var tintColor: Color? = nil

  var body: some View {
    Canvas { context, size in
      guard size.width > 0, size.height > 0 else { return }
      let originX: CGFloat
      let originY: CGFloat
      let scaleX: CGFloat
      let scaleY: CGFloat
      switch drawing.fit {
      case .stretch:
        originX = 0
        originY = 0
        scaleX = size.width
        scaleY = size.height
      case .contain:
        let side = min(size.width, size.height)
        originX = (size.width - side) / 2
        originY = (size.height - side) / 2
        scaleX = side
        scaleY = side
      }
      let shortSide = min(scaleX, scaleY)
      func point(_ x: Float, _ y: Float) -> CGPoint {
        CGPoint(x: originX + CGFloat(x) * scaleX, y: originY + CGFloat(y) * scaleY)
      }
      for mark in drawing.marks {
        var path = Path()
        for command in mark.commands {
          switch command {
          case .move(let x, let y):
            path.move(to: point(x, y))
          case .line(let x, let y):
            path.addLine(to: point(x, y))
          case .cubic(let c1x, let c1y, let c2x, let c2y, let x, let y):
            path.addCurve(
              to: point(x, y),
              control1: point(c1x, c1y),
              control2: point(c2x, c2y))
          case .close:
            path.closeSubpath()
          }
        }
        let rgba = mark.color
        let alpha = Double(rgba & 0xff) / 255.0
        let color: Color
        if let tintColor {
          color = alpha < 1.0 ? tintColor.opacity(alpha) : tintColor
        } else {
          color = Color(
            .sRGB,
            red: Double((rgba >> 24) & 0xff) / 255.0,
            green: Double((rgba >> 16) & 0xff) / 255.0,
            blue: Double((rgba >> 8) & 0xff) / 255.0,
            opacity: alpha)
        }
        if mark.strokeWidth > 0 {
          let lineWidth = max(0.5, CGFloat(mark.strokeWidth) * shortSide)
          context.stroke(
            path,
            with: .color(color),
            style: StrokeStyle(lineWidth: lineWidth, lineCap: .round, lineJoin: .round))
        } else {
          context.fill(path, with: .color(color))
        }
      }
    }
  }
}

/// Requests keyboard focus when focus-on-update is active on an input control.
@MainActor struct EweFocusOnUpdate: ViewModifier {
  let active: Bool
  @FocusState private var isFocused: Bool

  func body(content: Content) -> some View {
    content
      .focused($isFocused)
      .onAppear {
        if active { isFocused = true }
      }
      .onChange(of: active) { _, shouldFocus in
        if shouldFocus { isFocused = true }
      }
  }
}

/// Circular progress ring rendered with SwiftUI Circle().trim.
@MainActor struct EweProgressRing: View {
  let percent: Double
  let strokeColor: Color
  let diameter: CGFloat?

  private var clampedFraction: CGFloat {
    CGFloat(min(max(percent, 0), 100) / 100.0)
  }

  var body: some View {
    let size = diameter ?? 20
    let lineWidth: CGFloat = size <= 28 ? 2.5 : 4
    ZStack {
      Circle()
        .stroke(Color.secondary.opacity(0.22), lineWidth: lineWidth)
      Circle()
        .trim(from: 0, to: clampedFraction)
        .stroke(strokeColor, style: StrokeStyle(lineWidth: lineWidth, lineCap: .round))
        .rotationEffect(.degrees(-90))
    }
    .padding(lineWidth / 2)
    .frame(width: diameter, height: diameter)
  }
}

/// Continuous rotation modifier for spinner-ring elements.
@MainActor struct EweSpinnerRotation: ViewModifier {
  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  @State private var rotating = false

  func body(content: Content) -> some View {
    content
      .rotationEffect(.degrees(rotating ? 360 : 0))
      .onAppear {
        guard !reduceMotion else { return }
        withAnimation(.linear(duration: 1.0).repeatForever(autoreverses: false)) {
          rotating = true
        }
      }
  }
}

/// Clipped horizontal or vertical slide track for carousel-viewport stacks.
@MainActor struct EweCarouselViewport<Slide: View>: View {
  let nodes: [NodeRecord]
  let isVertical: Bool
  let position: Int
  let visible: Int
  let gap: CGFloat
  let preferredWidth: CGFloat?
  let preferredHeight: CGFloat?
  @ViewBuilder let slide: (NodeRecord) -> Slide

  var body: some View {
    let safeVisible = max(1, visible)
    let clampedPos = max(0, min(position, max(0, nodes.count - safeVisible)))
    GeometryReader { proxy in
      let viewportWidth = max(1, proxy.size.width)
      let viewportHeight = max(1, proxy.size.height)
      if isVertical {
        let slideHeight = max(
          1, (viewportHeight - gap * CGFloat(safeVisible - 1)) / CGFloat(safeVisible))
        let step = slideHeight + gap
        VStack(alignment: .center, spacing: gap) {
          ForEach(nodes, id: \.renderIdentity) { node in
            slide(node)
              .environment(\.eweInsideCarouselSlide, true)
              .frame(width: viewportWidth, height: slideHeight)
              .clipped()
          }
        }
        .frame(width: viewportWidth, alignment: .top)
        .offset(y: -CGFloat(clampedPos) * step)
        .animation(.easeInOut(duration: 0.25), value: clampedPos)
      } else {
        let slideWidth = max(
          1, (viewportWidth - gap * CGFloat(safeVisible - 1)) / CGFloat(safeVisible))
        let step = slideWidth + gap
        HStack(alignment: .center, spacing: gap) {
          ForEach(nodes, id: \.renderIdentity) { node in
            slide(node)
              .environment(\.eweInsideCarouselSlide, true)
              .frame(width: slideWidth, height: viewportHeight)
              .clipped()
          }
        }
        .frame(height: viewportHeight, alignment: .leading)
        .offset(x: -CGFloat(clampedPos) * step)
        .animation(.easeInOut(duration: 0.25), value: clampedPos)
      }
    }
    .frame(minWidth: 0, maxWidth: preferredWidth ?? .infinity)
    .frame(height: preferredHeight ?? 180)
    .clipped()
  }
}

/// Horizontal wrapping layout for utility classes with flex-wrap: wrap.
struct EweWrapLayout: Layout {
  var spacing: CGFloat = 8
  var verticalSpacing: CGFloat = 8
  var alignment: HorizontalAlignment = .leading

  func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
    let maxWidth = proposal.width ?? .greatestFiniteMagnitude
    var rowWidth: CGFloat = 0
    var rowHeight: CGFloat = 0
    var totalHeight: CGFloat = 0
    var maxRowWidth: CGFloat = 0

    for subview in subviews {
      let unconstrained = subview.sizeThatFits(.unspecified)
      let size =
        unconstrained.width > maxWidth && maxWidth.isFinite
        ? subview.sizeThatFits(ProposedViewSize(width: maxWidth, height: nil))
        : unconstrained
      if rowWidth > 0 && rowWidth + spacing + size.width > maxWidth {
        totalHeight += rowHeight + verticalSpacing
        maxRowWidth = max(maxRowWidth, rowWidth)
        rowWidth = size.width
        rowHeight = size.height
      } else {
        rowWidth = rowWidth > 0 ? rowWidth + spacing + size.width : size.width
        rowHeight = max(rowHeight, size.height)
      }
    }
    totalHeight += rowHeight
    maxRowWidth = max(maxRowWidth, rowWidth)
    return CGSize(width: proposal.width ?? maxRowWidth, height: totalHeight)
  }

  func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
    var rows: [(items: [(LayoutSubview, CGSize)], width: CGFloat, height: CGFloat)] = []
    var currentRow: [(LayoutSubview, CGSize)] = []
    var rowWidth: CGFloat = 0
    var rowHeight: CGFloat = 0
    let maxWidth = bounds.width

    for subview in subviews {
      let unconstrained = subview.sizeThatFits(.unspecified)
      let size =
        unconstrained.width > maxWidth && maxWidth.isFinite
        ? subview.sizeThatFits(ProposedViewSize(width: maxWidth, height: nil))
        : unconstrained
      if !currentRow.isEmpty && rowWidth + spacing + size.width > maxWidth {
        rows.append((currentRow, rowWidth, rowHeight))
        currentRow = [(subview, size)]
        rowWidth = size.width
        rowHeight = size.height
      } else {
        rowWidth = currentRow.isEmpty ? size.width : rowWidth + spacing + size.width
        rowHeight = max(rowHeight, size.height)
        currentRow.append((subview, size))
      }
    }
    if !currentRow.isEmpty {
      rows.append((currentRow, rowWidth, rowHeight))
    }

    var y = bounds.minY
    for row in rows {
      var x: CGFloat
      switch alignment {
      case .center: x = bounds.minX + max(0, (bounds.width - row.width) / 2)
      case .trailing: x = bounds.maxX - row.width
      default: x = bounds.minX
      }
      for (subview, size) in row.items {
        let itemY = y + (row.height - size.height) / 2
        subview.place(at: CGPoint(x: x, y: itemY), proposal: ProposedViewSize(size))
        x += size.width + spacing
      }
      y += row.height + verticalSpacing
    }
  }
}

/// A trailing panel uses its measured height. The other children share the available space.
@MainActor struct EweColumn<Child: View>: View {
  let nodes: [NodeRecord]
  let alignment: HorizontalAlignment
  let spacing: CGFloat?
  @ViewBuilder let child: (NodeRecord) -> Child

  var body: some View {
    VStack(alignment: alignment, spacing: spacing) {
      if let panel = nodes.last, panel.kind == .bottomSheet {
        VStack(alignment: alignment, spacing: spacing) {
          ForEach(nodes.dropLast(), id: \.renderIdentity, content: child)
        }
        .frame(maxHeight: .infinity, alignment: .top)
        child(panel).layoutPriority(1)
      } else {
        ForEach(nodes, id: \.renderIdentity, content: child)
      }
    }
  }
}

/// A layer carries its children to the nearest screen or modal surface.
@MainActor struct EweOverlay<Content: View>: View {
  let identity: ObjectIdentifier
  var zIndex: Int = 0
  @ViewBuilder let content: () -> Content

  var body: some View {
    Color.clear.frame(width: 0, height: 0)
      .accessibilityHidden(true)
      .preference(
        key: ScreenLayers.self,
        value: [Layer(id: identity, zIndex: zIndex, content: AnyView(content()))])
  }
}

private struct Layer: Identifiable {
  let id: ObjectIdentifier
  let zIndex: Int
  let content: AnyView
}

private enum ScreenLayers: PreferenceKey {
  static var defaultValue: [Layer] { [] }
  static func reduce(value: inout [Layer], nextValue: () -> [Layer]) {
    value.append(contentsOf: nextValue())
  }
}

extension View {
  /// Position layers above this surface without changing the measured size of their parent.
  func eweLayerHost() -> some View {
    overlayPreferenceValue(ScreenLayers.self, alignment: .bottom) { layers in
      ZStack(alignment: .bottom) {
        ForEach(layers.sorted(by: { $0.zIndex < $1.zIndex })) { layer in
          layer.content
            .zIndex(Double(layer.zIndex))
        }
      }
      .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
    .transformPreference(ScreenLayers.self) { $0.removeAll() }
  }
}

/// A floating popover lifted above the screen with a dimmed scrim and tap-outside dismissal.
@MainActor struct EwePopoverOverlay<Content: View>: View {
  let screen: EweScreen
  let node: NodeRecord
  @ViewBuilder let content: () -> Content
  @Environment(\.eweDesignStyle) private var designStyle

  private var anchorId: String? {
    let classes = node.props[.utilityClasses]?.description ?? ""
    for token in classes.split(whereSeparator: { $0.isWhitespace }) {
      if token.hasPrefix("popup-anchor-") {
        let id = String(token.dropFirst("popup-anchor-".count))
        if !id.isEmpty { return id }
      }
    }
    return nil
  }

  private func dismissControl(in container: NodeRecord) -> NodeRecord? {
    for child in screen.records(container) {
      if child.kind == .cancelButton, child.actions[.tap] != nil,
        child.props[.enabled] != .bool(false)
      {
        return child
      }
      if child.kind == .button, child.actions[.tap] != nil,
        child.props[.enabled] != .bool(false)
      {
        let classes = child.props[.utilityClasses]?.description ?? ""
        let id = child.props[.id]?.description ?? ""
        if classes.contains("kit-dismiss") || classes.contains("kit-dialog-close")
          || classes.contains("kit-confirm-cross")
          || id.hasSuffix("-close") || id.hasSuffix("-cancel")
        {
          return child
        }
      }
      if let found = dismissControl(in: child) { return found }
    }
    return nil
  }

  private func dismiss() {
    if let anchorId, let anchor = screen.store.record(named: anchorId),
      anchor.props[.enabled] != .bool(false)
    {
      if anchor.actions[.tap] != nil {
        screen.bridge.send(.tap, node: anchor.id, value: anchor.props[.value]?.description ?? "")
        return
      }
      if let trigger = screen.records(anchor).first(where: {
        $0.kind == .button && $0.actions[.tap] != nil && $0.props[.enabled] != .bool(false)
      }) {
        screen.bridge.send(.tap, node: trigger.id, value: trigger.props[.value]?.description ?? "")
        return
      }
    }
    if let control = dismissControl(in: node) {
      screen.bridge.send(.tap, node: control.id, value: control.props[.value]?.description ?? "")
    }
  }

  var body: some View {
    EweOverlay(identity: node.identity, zIndex: 15) {
      GeometryReader { proxy in
        let maxCardWidth = min(max(proxy.size.width - 32, 240), 360)
        ZStack(alignment: .center) {
          Color.black.opacity(0.32)
            .ignoresSafeArea()
            .contentShape(Rectangle())
            .onTapGesture(perform: dismiss)
            .accessibilityIdentifier("ewe-popover-backdrop")
            .accessibilityHidden(false)
            .accessibilityAddTraits(.isButton)
            .accessibilityLabel("Dismiss popover")

          card
            .frame(maxWidth: maxCardWidth)
            .padding(.horizontal, 16)
            .padding(.vertical, 24)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
      }
      .accessibilityAction(.escape, dismiss)
    }
  }

  private var isMenuOrSelectPopover: Bool {
    let classes = node.props[.utilityClasses]?.description ?? ""
    let tokens = classes.split(whereSeparator: { $0.isWhitespace })
    if tokens.contains("kit-menu-popup") || tokens.contains("menu-entries")
      || tokens.contains("popup-dropdown") || tokens.contains("select-popup")
      || tokens.contains("kit-select-popup")
    {
      return true
    }
    return screen.records(node).contains { child in
      let childClasses = child.props[.utilityClasses]?.description ?? ""
      return childClasses.contains("kit-menu-") || childClasses.contains("menu-item")
        || childClasses.contains("select-option")
    }
  }

  private var isDatePickerPopover: Bool {
    let classes = node.props[.utilityClasses]?.description ?? ""
    return classes.split(whereSeparator: { $0.isWhitespace }).contains("kit-dp-popup")
  }

  @ViewBuilder private var card: some View {
    if designStyle == .appleIOS {
      let radius: CGFloat =
        isMenuOrSelectPopover ? 14 : (isDatePickerPopover ? 16 : 20)
      let inset: CGFloat = isMenuOrSelectPopover ? 6 : 16
      let shape = RoundedRectangle(cornerRadius: radius, style: .continuous)
      ViewThatFits(in: .vertical) {
        panel.padding(inset).fixedSize(horizontal: false, vertical: true)
        ScrollView { panel.padding(inset) }
      }
      #if os(iOS)
        .background(Color(uiColor: .secondarySystemGroupedBackground).opacity(0.97), in: shape)
        .overlay(shape.stroke(Color(uiColor: .separator).opacity(0.45), lineWidth: 0.5))
      #else
        .background(.regularMaterial, in: shape)
      #endif
      .shadow(
        color: Color.black.opacity(isMenuOrSelectPopover ? 0.16 : 0.20),
        radius: isMenuOrSelectPopover ? 14 : 20, x: 0, y: isMenuOrSelectPopover ? 6 : 10)
    } else {
      let radius: CGFloat = isMenuOrSelectPopover ? 6 : 8
      let inset: CGFloat = isMenuOrSelectPopover ? 4 : 12
      let shape = RoundedRectangle(cornerRadius: radius)
      ViewThatFits(in: .vertical) {
        panel.padding(inset).fixedSize(horizontal: false, vertical: true)
        ScrollView { panel.padding(inset) }
      }
      #if os(iOS)
        .background(Color(uiColor: .systemBackground), in: shape)
      #else
        .background(.background, in: shape)
      #endif
      .overlay(shape.stroke(Color.secondary.opacity(0.28), lineWidth: 1))
    }
  }

  private var isPickerPopover: Bool {
    let classes = node.props[.utilityClasses]?.description ?? ""
    return classes.split(whereSeparator: { $0.isWhitespace }).contains("picker-popover")
  }

  @ViewBuilder private var closeButton: some View {
    Button(action: dismiss) {
      if designStyle == .appleIOS {
        Image(systemName: "xmark.circle.fill")
          .symbolRenderingMode(.hierarchical)
          .font(.system(size: 22))
          .foregroundStyle(.secondary)
          .frame(width: 28, height: 28)
          .contentShape(Circle())
          .clipShape(Circle())
      } else {
        Image(systemName: "xmark")
          .font(.system(size: 12, weight: .semibold))
          .foregroundStyle(.secondary)
          .frame(width: 26, height: 26)
          .background(Color.secondary.opacity(0.12), in: Circle())
          .contentShape(Circle())
          .clipShape(Circle())
      }
    }
    .buttonStyle(.plain)
    .clipShape(Circle())
    .accessibilityIdentifier("ewe-popover-close")
    .accessibilityLabel("Close")
  }

  @ViewBuilder private var panel: some View {
    let bodyStack = VStack(alignment: .center, spacing: 8) {
      if isPickerPopover || isDatePickerPopover {
        HStack {
          Spacer(minLength: 0)
          closeButton
        }
      }
      content()
    }
    if case .text(let label) = node.props[.a11yLabel] {
      bodyStack
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label)
        .accessibilityIdentifier(node.props[.id]?.description ?? "ewe-node-\(node.id)")
    } else {
      bodyStack
        .accessibilityIdentifier(node.props[.id]?.description ?? "ewe-node-\(node.id)")
    }
  }
}

/// A modal blocks the parent screen and presents its children on one surface.
@MainActor struct EweModal<Content: View>: View {
  let screen: EweScreen
  let node: NodeRecord
  @ViewBuilder let content: () -> Content
  @Environment(\.eweDesignStyle) private var designStyle
  @Environment(\.colorScheme) private var colorScheme
  @Environment(\.horizontalSizeClass) private var horizontalSizeClass

  var body: some View {
    #if os(iOS)
      EweOverlay(identity: node.identity, zIndex: 10) {
        surface
      }
    #else
      EweOverlay(identity: node.identity, zIndex: 10) {
        surface
      }
    #endif
  }

  private var bottomAligned: Bool { screen.records(node).contains { $0.kind == .bottomSheet } }

  private var isLocked: Bool {
    Self.hasClassToken("panel-locked", in: node, children: screen.records(node))
      || Self.hasClassToken("sheet-overlay-locked", in: node, children: screen.records(node))
  }

  private var hasNoOverlay: Bool {
    Self.hasClassToken("sheet-no-overlay", in: node, children: screen.records(node))
  }

  static func hasClassToken(_ token: String, in node: NodeRecord, children: [NodeRecord]) -> Bool {
    let nodeTokens = (node.props[.utilityClasses]?.description ?? "")
      .split(whereSeparator: { $0.isWhitespace })
    if nodeTokens.contains(where: { $0 == token }) { return true }
    return children.contains { child in
      let childTokens = (child.props[.utilityClasses]?.description ?? "")
        .split(whereSeparator: { $0.isWhitespace })
      return childTokens.contains(where: { $0 == token })
    }
  }

  func cancelControl(in container: NodeRecord) -> NodeRecord? {
    var fallbackClose: NodeRecord?
    for child in screen.records(container) {
      if child.kind == .cancelButton, child.actions[.tap] != nil,
        child.props[.enabled] != .bool(false) { return child }
      if fallbackClose == nil, child.kind == .button, child.actions[.tap] != nil,
        child.props[.enabled] != .bool(false)
      {
        let classes = child.props[.utilityClasses]?.description ?? ""
        let id = child.props[.id]?.description ?? ""
        if classes.contains("kit-dismiss") || classes.contains("kit-dialog-close")
          || classes.contains("kit-confirm-cross") || classes.contains("kit-sheet-close-button")
          || id.hasSuffix("-close") || id.hasSuffix("-cancel") || id.hasSuffix("-cross")
        {
          fallbackClose = child
        }
      }
      if child.kind != .modal, let cancel = cancelControl(in: child) { return cancel }
    }
    return fallbackClose
  }

  private func singleActionFallback(in container: NodeRecord) -> NodeRecord? {
    var buttons: [NodeRecord] = []
    func collect(_ current: NodeRecord) {
      for child in screen.records(current) {
        if child.kind == .button, child.actions[.tap] != nil,
          child.props[.enabled] != .bool(false)
        {
          buttons.append(child)
        } else if child.kind != .modal {
          collect(child)
        }
      }
    }
    collect(container)
    return buttons.count == 1 ? buttons.first : nil
  }

  private func dismiss() {
    guard !isLocked else { return }
    guard let control = cancelControl(in: node) ?? singleActionFallback(in: node) else { return }
    screen.bridge.send(.tap, node: control.id, value: control.props[.value]?.description ?? "")
  }

  private var surface: some View {
    let modalClasses = node.props[.utilityClasses]?.description ?? ""
    let modalStyle = screen.theme.resolve(
      modalClasses, dark: colorScheme == .dark, compact: horizontalSizeClass == .compact)
    let hasCustomSurface =
      modalClasses.split(whereSeparator: { $0.isWhitespace }).contains("kit-dialog-custom-style")
    let customPadding: EdgeInsets = {
      if case .length(let pts, "pt") = node.props[.padding] {
        let inset = CGFloat(pts)
        return EdgeInsets(top: inset, leading: inset, bottom: inset, trailing: inset)
      }
      if modalStyle.hasPadding { return modalStyle.padding.swiftUI }
      return EdgeInsets(top: 24, leading: 24, bottom: 24, trailing: 24)
    }()
    let customWidth: CGFloat? = {
      if case .length(let pts, "pt") = node.props[.width] { return CGFloat(pts) }
      if case .points(let pts) = modalStyle.width { return pts }
      return nil
    }()

    return ZStack(alignment: bottomAligned ? .bottom : .center) {
      if !hasNoOverlay {
        Color.black.opacity(0.32)
          .ignoresSafeArea(edges: .bottom)
          .contentShape(Rectangle())
          .onTapGesture(perform: dismiss)
          .accessibilityIdentifier("ewe-modal-backdrop")
          .accessibilityHidden(false)
          .accessibilityAddTraits(.isButton)
          .accessibilityLabel("Dismiss dialog")
      }
      if bottomAligned {
        panel
      } else if hasCustomSurface {
        let shape = UnevenRoundedRectangle(
          cornerRadii: modalStyle.borderRadius.isZero
            ? RectangleCornerRadii(topLeading: 12, bottomLeading: 12, bottomTrailing: 12, topTrailing: 12)
            : modalStyle.borderRadius.rectangleRadii,
          style: .continuous)
        let card = ViewThatFits(in: .vertical) {
          panel.padding(customPadding).fixedSize(horizontal: false, vertical: true)
          ScrollView { panel.padding(customPadding) }
        }
        .foregroundColor(modalStyle.color)
        .background(modalStyle.background ?? Color.clear, in: shape)
        .overlay(
          shape.stroke(
            modalStyle.borderColor ?? Color.clear,
            lineWidth: modalStyle.borderWidth ?? (modalStyle.borderColor != nil ? 1 : 0)))
        .frame(maxWidth: customWidth ?? .infinity)
        .padding(.horizontal, 16)
        .padding(.vertical, 24)
        card
      } else if designStyle == .appleIOS {
        let shape = RoundedRectangle(cornerRadius: 28, style: .continuous)
        ViewThatFits(in: .vertical) {
          panel.padding(22).fixedSize(horizontal: false, vertical: true)
          ScrollView { panel.padding(22) }
        }
        #if os(iOS)
        .background(Color(uiColor: .secondarySystemGroupedBackground).opacity(0.96), in: shape)
        .overlay(shape.stroke(Color(uiColor: .separator).opacity(0.35), lineWidth: 0.5))
        #else
        .background(.regularMaterial, in: shape)
        #endif
        .shadow(color: Color.black.opacity(0.22), radius: 24, x: 0, y: 12)
        .frame(maxWidth: customWidth ?? 340)
        .padding(.horizontal, 16)
        .padding(.vertical, 24)
      } else {
        let shape = RoundedRectangle(cornerRadius: 8)
        ViewThatFits(in: .vertical) {
          panel.padding(16).fixedSize(horizontal: false, vertical: true)
          ScrollView { panel.padding(16) }
        }
        #if os(iOS)
        .background(Color(uiColor: .systemBackground), in: shape)
        #else
        .background(.background, in: shape)
        #endif
        .overlay(shape.stroke(Color.secondary.opacity(0.28), lineWidth: 1))
        .frame(maxWidth: customWidth ?? .infinity)
        .padding(.horizontal, 16)
        .padding(.vertical, 24)
      }
    }
    .frame(maxWidth: .infinity, maxHeight: .infinity)
    .accessibilityAction(.escape, dismiss)
  }

  @ViewBuilder private var panel: some View {
    if case .text(let label) = node.props[.a11yLabel] {
      VStack { content() }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label)
    } else {
      VStack { content() }
    }
  }
}

@Observable @MainActor final class SheetDraft {
  private enum Key: Hashable {
    case named(String)
    case instance(ObjectIdentifier)
  }

  private var values: [Key: String] = [:]

  /// Keep a named field draft across a named swap, and isolate unnamed node instances.
  private func key(_ field: NodeRecord) -> Key {
    if case .text(let name) = field.props[.id] { return .named(name) }
    return .instance(field.identity)
  }

  func set(_ value: String?, for field: NodeRecord) {
    values[key(field)] = value
  }

  func value(for field: NodeRecord) -> String {
    values[key(field)] ?? field.props[.value]?.description ?? ""
  }
}

/// Give the children of a named form one shared draft for their field and actions.
@MainActor struct EweForm<Content: View>: View {
  @State private var draft = SheetDraft()
  @ViewBuilder let content: () -> Content

  var body: some View {
    content().environment(\.eweSheetDraft, draft)
  }
}

private enum SheetDraftKey: EnvironmentKey {
  static let defaultValue: SheetDraft? = nil
}
extension EnvironmentValues {
  var eweSheetDraft: SheetDraft? {
    get { self[SheetDraftKey.self] }
    set { self[SheetDraftKey.self] = newValue }
  }
}

/// A bottom sheet measures its children and keeps their declared order.
@MainActor struct EweBottomSheet<Content: View>: View {
  @ViewBuilder let content: () -> Content
  @State private var draft = SheetDraft()
  @Environment(\.eweDesignStyle) private var designStyle

  var body: some View {
    let topRadius: CGFloat = designStyle == .appleIOS ? 32 : 8
    VStack(spacing: 0) {
      if designStyle == .appleIOS {
        Capsule()
          .fill(Color.secondary.opacity(0.35))
          .frame(width: 36, height: 5)
          .padding(.top, 8)
          .padding(.bottom, 4)
          .accessibilityHidden(true)
      }
      ViewThatFits(in: .vertical) {
        panel.fixedSize(horizontal: false, vertical: true)
        ScrollView { panel }
      }
    }
    .frame(maxWidth: .infinity)
    .background {
      let shape = UnevenRoundedRectangle(
        topLeadingRadius: topRadius, topTrailingRadius: topRadius, style: .continuous)
      #if os(iOS)
        shape
          .fill(
            designStyle == .appleIOS
              ? Color(uiColor: .secondarySystemGroupedBackground)
              : Color(uiColor: .systemBackground))
          .overlay(
            designStyle == .gpuiKit
              ? shape.stroke(Color.secondary.opacity(0.28), lineWidth: 1) : nil)
          .shadow(
            color: designStyle == .appleIOS ? Color.black.opacity(0.18) : .clear,
            radius: 20, x: 0, y: -4)
          .ignoresSafeArea(.container, edges: .bottom)
      #else
        shape
          .fill(.background)
          .ignoresSafeArea(.container, edges: .bottom)
      #endif
    }
    .environment(\.eweSheetDraft, draft)
  }

  private var panel: some View {
    VStack(alignment: .leading, spacing: 12) { content() }
      .frame(maxWidth: .infinity, alignment: .leading)
      .padding()
  }
}

/// Keep the input and its actions in the same draft scope.
@MainActor struct EweSheetChildren<Child: View>: View {
  let nodes: [NodeRecord]
  @ViewBuilder let child: (NodeRecord) -> Child

  var body: some View {
    let pair = zip(nodes, nodes.dropFirst()).first { first, second in
      Set([first.kind, second.kind]) == [.cancelButton, .submitButton]
    }
    ForEach(nodes, id: \.renderIdentity) { node in
      if let (first, second) = pair, node === first {
        let cancelFirst = first.kind == .cancelButton
        let cancel = cancelFirst ? first : second
        let submit = cancelFirst ? second : first
        ViewThatFits(in: .horizontal) {
          HStack(spacing: 12) {
            child(cancel)
            child(submit)
          }.fixedSize()
          VStack(alignment: .trailing) {
            child(cancel)
            child(submit)
          }
        }
        .frame(maxWidth: .infinity, alignment: .trailing)
      } else if node !== pair?.1 {
        child(node)
      }
    }
  }
}

@MainActor extension EweScreen {
  func sendButton(_ button: NodeRecord, draft: SheetDraft?) {
    let classes = button.props[.utilityClasses]?.description ?? ""
    if classes.split(whereSeparator: { $0.isWhitespace }).contains("external-link") {
      let candidate = button.props[.value]?.description ?? button.props[.source]?.description ?? ""
      if let url = URL(string: candidate),
        let scheme = url.scheme?.lowercased(), ["http", "https"].contains(scheme)
      {
        _ = store.commands?.run(.openUrl, args: ["url": .text(candidate)])
      }
    }
    guard let draft, button.kind == .submitButton else {
      bridge.send(.tap, node: button.id, value: button.props[.value]?.description ?? "")
      return
    }
    let field = submitField(for: button)
    if button.actions[.tap] != nil {
      bridge.send(.tap, node: button.id, value: field.map(draft.value(for:)) ?? "")
    } else if let field {
      bridge.send(.submit, node: field.id, value: draft.value(for: field))
    }
  }

  func submitField(for button: NodeRecord) -> NodeRecord? {
    guard let parent = button.parent.flatMap(store.record) else { return nil }
    let inputs = records(parent).filter {
      $0.kind == .textInput && $0.actions[.submit] != nil && $0.props[.enabled] != .bool(false)
    }
    return inputs.count == 1 ? inputs.first : nil
  }

}
