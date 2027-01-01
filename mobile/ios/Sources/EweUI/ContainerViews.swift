import SwiftUI
#if os(iOS)
  import UIKit
#elseif os(macOS)
  import AppKit
#endif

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
  @Environment(\.eweDesignStyle) private var designStyle
  @Environment(\.colorScheme) private var colorScheme

  var body: some View {
    if !dismissed {
      VStack(spacing: 8) {
        if wrapAsToastCard {
          let isApple = designStyle == .appleIOS
          let isDark = colorScheme == .dark
          let cardCornerRadius: CGFloat = isApple ? 18 : 12
          let cardShape = RoundedRectangle(cornerRadius: cardCornerRadius, style: .continuous)
          HStack(alignment: .center, spacing: 10) {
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
          .padding(.leading, 16)
          .padding(.trailing, 10)
          .padding(.vertical, 12)
          .frame(maxWidth: config.maxWidth)
          #if os(iOS)
            .background(
              isApple
                ? (EweTheme.color(isDark ? "#252528" : "#FAF9FB")
                  ?? EweTheme.iosSurfaceBackground(.card, designStyle: .appleIOS, dark: isDark))
                : EweTheme.iosSurfaceBackground(
                  .card, designStyle: designStyle, dark: isDark),
              in: cardShape
            )
            .overlay(
              cardShape
                .stroke(
                  isApple
                    ? (isDark ? Color.white.opacity(0.14) : Color.black.opacity(0.08))
                    : Color.primary.opacity(0.12),
                  lineWidth: isApple ? 0.5 : 1)
            )
          #else
            .background(.regularMaterial, in: cardShape)
            .overlay(
              cardShape
                .stroke(Color.primary.opacity(0.12), lineWidth: 1)
            )
          #endif
          .shadow(
            color: .black.opacity(isApple ? (isDark ? 0.40 : 0.16) : 0.14),
            radius: isApple ? 14 : 8,
            y: isApple ? 6 : 3
          )
          .padding(.top, config.topPadding)
          .padding(.horizontal, config.horizontalMargin)
          .accessibilityElement(children: .contain)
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
      .environment(\.eweInsideNotificationOverlay, true)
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

private struct InsideNotificationOverlayKey: EnvironmentKey {
  static let defaultValue = false
}

private struct InsidePopoverOverlayKey: EnvironmentKey {
  static let defaultValue = false
}

private struct InsideMenuSurfaceKey: EnvironmentKey {
  static let defaultValue = false
}

private struct MenuHasCheckableKey: EnvironmentKey {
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

  var eweInsideNotificationOverlay: Bool {
    get { self[InsideNotificationOverlayKey.self] }
    set { self[InsideNotificationOverlayKey.self] = newValue }
  }

  var eweInsidePopoverOverlay: Bool {
    get { self[InsidePopoverOverlayKey.self] }
    set { self[InsidePopoverOverlayKey.self] = newValue }
  }

  var eweInsideMenuSurface: Bool {
    get { self[InsideMenuSurfaceKey.self] }
    set { self[InsideMenuSurfaceKey.self] = newValue }
  }

  var eweMenuHasCheckable: Bool {
    get { self[MenuHasCheckableKey.self] }
    set { self[MenuHasCheckableKey.self] = newValue }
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
  @State private var isDragging = false
  @State private var lastSent: String? = nil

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
    let payload = "\(Int(deg.rounded())),\(Int(sat.rounded()))"
    if payload != lastSent {
      lastSent = payload
      onSelect(payload)
    }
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
          .allowsHitTesting(false)
      }
      .frame(width: proxy.size.width, height: proxy.size.height)
      .contentShape(Rectangle())
      .gesture(
        DragGesture(minimumDistance: 0, coordinateSpace: .local)
          .onChanged { value in
            isDragging = true
            update(location: value.location, size: proxy.size)
          }
          .onEnded { value in
            update(location: value.location, size: proxy.size)
            isDragging = false
          }
      )
      .onChange(of: valueText) { _, _ in
        if !isDragging {
          dragHue = nil
          dragSat = nil
          lastSent = nil
        }
      }
    }
  }
}

/// Vector path canvas that renders a decoded DrawingSpec in normalized coordinates
/// with full chart theme styling and touch/drag mark hit-testing.
@MainActor struct EweDrawingCanvas: View {
  let drawing: DrawingSpec
  var tintColor: Color? = nil
  var style: ResolvedStyle = ResolvedStyle()
  var classes: Set<String> = []
  var readings: [String: String] = [:]
  @State private var selectedMark: (name: String, label: String, normalized: CGPoint)? = nil
  @Environment(\.colorScheme) private var colorScheme

  private func ensureGridContrast(_ color: Color, dark: Bool, isRadar: Bool) -> Color {
    var r: CGFloat = 0
    var g: CGFloat = 0
    var b: CGFloat = 0
    var a: CGFloat = 1
    #if os(iOS)
      guard UIColor(color).getRed(&r, green: &g, blue: &b, alpha: &a) else {
        return color
      }
    #elseif os(macOS)
      guard let srgb = NSColor(color).usingColorSpace(.sRGB) else {
        return color
      }
      srgb.getRed(&r, green: &g, blue: &b, alpha: &a)
    #endif
    let bgR: CGFloat = dark ? 36 : 234
    let bgG: CGFloat = dark ? 36 : 235
    let bgB: CGFloat = dark ? 41 : 240
    let compR = (r * 255) * a + bgR * (1 - a)
    let compG = (g * 255) * a + bgG * (1 - a)
    let compB = (b * 255) * a + bgB * (1 - a)
    let bgLuma = 0.2126 * bgR + 0.7152 * bgG + 0.0722 * bgB
    let blendedLuma = 0.2126 * compR + 0.7152 * compG + 0.0722 * compB
    let signedDelta = dark ? (blendedLuma - bgLuma) : (bgLuma - blendedLuma)
    if isRadar {
      if signedDelta >= 38 { return color }
      return dark
        ? Color(.sRGB, red: 244 / 255, green: 244 / 255, blue: 247 / 255, opacity: 92 / 255)
        : Color(.sRGB, red: 71 / 255, green: 85 / 255, blue: 105 / 255, opacity: 92 / 255)
    }
    if signedDelta >= 22 { return color }
    return dark
      ? Color(.sRGB, red: 244 / 255, green: 244 / 255, blue: 247 / 255, opacity: 46 / 255)
      : Color(.sRGB, red: 71 / 255, green: 85 / 255, blue: 105 / 255, opacity: 46 / 255)
  }

  private var isInteractiveChart: Bool {
    drawing.marks.count > 1 && !classes.contains("icon") && !classes.contains("decorative-icon")
  }

  private func plotBounds(for size: CGSize) -> (originX: CGFloat, originY: CGFloat, scaleX: CGFloat, scaleY: CGFloat) {
    let il = min(style.plotInsetLeft, size.width)
    let it = min(style.plotInsetTop, size.height)
    let aw = max(0, size.width - il)
    let ah = max(0, size.height - it - style.plotInsetBottom)
    switch drawing.fit {
    case .stretch:
      return (il, it, aw, ah)
    case .contain:
      let side = min(aw, ah)
      return (il + (aw - side) / 2, it + (ah - side) / 2, side, side)
    }
  }

  private func markCenter(_ mark: DrawingMark) -> CGPoint? {
    var minX: CGFloat = 1, minY: CGFloat = 1, maxX: CGFloat = 0, maxY: CGFloat = 0
    var hasPoint = false
    for cmd in mark.commands {
      let pt: (Float, Float)?
      switch cmd {
      case .move(let x, let y), .line(let x, let y): pt = (x, y)
      case .cubic(_, _, _, _, let x, let y): pt = (x, y)
      case .close: pt = nil
      }
      if let (px, py) = pt {
        hasPoint = true
        minX = min(minX, CGFloat(px))
        minY = min(minY, CGFloat(py))
        maxX = max(maxX, CGFloat(px))
        maxY = max(maxY, CGFloat(py))
      }
    }
    return hasPoint ? CGPoint(x: (minX + maxX) / 2, y: (minY + maxY) / 2) : nil
  }

  private func nearestMark(at location: CGPoint, in size: CGSize) -> (String, String, CGPoint)? {
    guard size.width > 0, size.height > 0 else { return nil }
    let b = plotBounds(for: size)
    let nx = (location.x - b.originX) / max(1, b.scaleX)
    let ny = (location.y - b.originY) / max(1, b.scaleY)
    let spokeGuide = classes.contains("spoke-guide")
    let sharedX = classes.contains("shared-x-guide")
    let colGuide = classes.contains("column-guide")
    let rowGuide = classes.contains("row-guide")
    var best: (String, String, CGPoint)? = nil
    var bestDist = CGFloat.infinity
    let hasMatchingReading = drawing.marks.contains { mark in
      readings[mark.name] != nil || readings["\(mark.name)-tooltip"] != nil
    }
    for mark in drawing.marks {
      if mark.name.contains("-ring-") || mark.name.contains("-axis-") || mark.name.hasSuffix("-stroke") {
        continue
      }
      if hasMatchingReading && readings[mark.name] == nil && readings["\(mark.name)-tooltip"] == nil {
        continue
      }
      guard let c = markCenter(mark) else { continue }
      let dist: CGFloat
      if spokeGuide {
        let a1 = atan2(ny - 0.5, nx - 0.5)
        let a2 = atan2(c.y - 0.5, c.x - 0.5)
        dist = 1 - cos(a1 - a2)
      } else if sharedX || colGuide {
        dist = abs(nx - c.x)
      } else if rowGuide {
        dist = abs(ny - c.y)
      } else {
        dist = hypot(nx - c.x, ny - c.y)
      }
      if dist < bestDist {
        bestDist = dist
        let label = readings["\(mark.name)-tooltip"] ?? readings[mark.name] ?? mark.name
        best = (mark.name, label, c)
      }
    }
    return best
  }

  var body: some View {
    GeometryReader { proxy in
      ZStack(alignment: .topTrailing) {
        Canvas { context, size in
          guard size.width > 0, size.height > 0 else { return }
          let b = plotBounds(for: size)
          let shortSide = min(b.scaleX, b.scaleY)
          func point(_ x: Float, _ y: Float) -> CGPoint {
            CGPoint(x: b.originX + CGFloat(x) * b.scaleX, y: b.originY + CGFloat(y) * b.scaleY)
          }

          let isDark = colorScheme == .dark
          // 1. Background plot grid.
          if style.plotGridIntervals > 0, let rawGridColor = style.plotGridColor {
            let gridColor = ensureGridContrast(rawGridColor, dark: isDark, isRadar: false)
            let extent = style.plotGridVertical ? b.scaleX : b.scaleY
            let spanLen = max(0, extent - style.plotGridTop - style.plotGridBottom)
            let axisIdx = min(style.plotGridIntervals, max(0, style.plotGridAxis ?? style.plotGridIntervals))
            let axisColor = ensureGridContrast(style.plotGridAxisColor ?? gridColor, dark: isDark, isRadar: false)
            for i in 0...style.plotGridIntervals {
              if i == style.plotGridIntervals && axisIdx > 0 && axisIdx < style.plotGridIntervals { continue }
              let pos = min(max(0, extent - 1), style.plotGridTop + spanLen * CGFloat(i) / CGFloat(style.plotGridIntervals))
              let isAxis = i == axisIdx
              var line = Path()
              if style.plotGridVertical {
                line.move(to: CGPoint(x: b.originX + pos, y: b.originY))
                line.addLine(to: CGPoint(x: b.originX + pos, y: b.originY + b.scaleY))
              } else {
                line.move(to: CGPoint(x: b.originX, y: b.originY + pos))
                line.addLine(to: CGPoint(x: b.originX + b.scaleX, y: b.originY + pos))
              }
              let dash: [CGFloat] = (!isAxis && style.plotGridDashed) ? [4, 2] : []
              context.stroke(line, with: .color(isAxis ? axisColor : gridColor), style: StrokeStyle(lineWidth: 1, dash: dash))
            }
          }

          // 2. Marks with rounded bar corners, gradients, area-fade, and dots.
          let areaFade = classes.contains("area-fade")
          let dimOthers = selectedMark != nil && (classes.contains("column-guide") || classes.contains("row-guide"))
          for mark in drawing.marks {
            let isGrid = mark.name.contains("-ring-") || mark.name.contains("-axis-")
            let rgba = mark.color
            let alpha = Double(rgba & 0xff) / 255.0
            let dimFactor = (dimOthers && mark.strokeWidth <= 0 && mark.name != selectedMark?.name) ? 0.55 : 1.0
            let color: Color
            if isGrid {
              let rawGrid = style.drawingGridColor ?? Color(
                .sRGB,
                red: Double((rgba >> 24) & 0xff) / 255.0,
                green: Double((rgba >> 16) & 0xff) / 255.0,
                blue: Double((rgba >> 8) & 0xff) / 255.0,
                opacity: alpha)
              color = ensureGridContrast(rawGrid, dark: isDark, isRadar: true)
            } else if let tintColor {
              color = tintColor.opacity(alpha * dimFactor)
            } else {
              color = Color(
                .sRGB,
                red: Double((rgba >> 24) & 0xff) / 255.0,
                green: Double((rgba >> 16) & 0xff) / 255.0,
                blue: Double((rgba >> 8) & 0xff) / 255.0,
                opacity: alpha * dimFactor)
            }

            if let dotR = style.plotDotRadius, dotR > 0, mark.strokeWidth <= 0, mark.commands.count == 13,
               let c = markCenter(mark) {
              let pt = point(Float(c.x), Float(c.y))
              context.fill(Path(ellipseIn: CGRect(x: pt.x - dotR, y: pt.y - dotR, width: dotR * 2, height: dotR * 2)), with: .color(color))
              continue
            }

            if mark.strokeWidth <= 0 && (style.barCorners != nil || style.barGradient != nil) {
              var minX = CGFloat.infinity, minY = CGFloat.infinity, maxX = -CGFloat.infinity, maxY = -CGFloat.infinity
              for cmd in mark.commands {
                let pt: CGPoint?
                switch cmd {
                case .move(let x, let y), .line(let x, let y): pt = point(x, y)
                case .cubic(_, _, _, _, let x, let y): pt = point(x, y)
                case .close: pt = nil
                }
                if let p = pt {
                  minX = min(minX, p.x); minY = min(minY, p.y)
                  maxX = max(maxX, p.x); maxY = max(maxY, p.y)
                }
              }
              if minX.isFinite && maxX > minX && maxY > minY {
                var rect = CGRect(x: minX, y: minY, width: maxX - minX, height: maxY - minY)
                if let grad = style.barGradient {
                  if grad == "down" {
                    let c = min(rect.height, 30)
                    rect = CGRect(x: rect.minX, y: rect.minY + (rect.height - c) / 2, width: rect.width, height: c)
                  } else {
                    let c = min(rect.width, 30)
                    rect = CGRect(x: rect.minX + (rect.width - c) / 2, y: rect.minY, width: c, height: rect.height)
                  }
                  let r = min(style.barRadius, min(rect.width, rect.height) / 2)
                  let p = Path(roundedRect: rect, cornerRadius: r)
                  let endColor = grad == "diagonal" ? (style.barEndColor ?? color) : color.opacity(0.7)
                  let startPt = grad == "diagonal" ? CGPoint(x: rect.minX, y: rect.maxY) : CGPoint(x: rect.minX, y: rect.minY)
                  let endPt = grad == "down" ? CGPoint(x: rect.minX, y: rect.maxY) : CGPoint(x: rect.maxX, y: rect.minY)
                  context.fill(p, with: .linearGradient(Gradient(colors: [color, endColor]), startPoint: startPt, endPoint: endPt))
                  continue
                } else {
                  let r = min(style.barRadius, min(rect.width, rect.height) / 2)
                  let p = Path(roundedRect: rect, cornerRadius: r)
                  context.fill(p, with: .color(color))
                  if style.barCorners == "top" && r > 0 && rect.height > r {
                    context.fill(Path(CGRect(x: rect.minX, y: rect.maxY - r, width: rect.width, height: r)), with: .color(color))
                  }
                  continue
                }
              }
            }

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
            if mark.strokeWidth > 0 {
              let lineWidth = style.plotStrokeWidth ?? max(0.5, CGFloat(mark.strokeWidth) * shortSide)
              context.stroke(
                path,
                with: .color(color),
                style: StrokeStyle(lineWidth: lineWidth, lineCap: .round, lineJoin: .round))
            } else if areaFade && alpha > 0 {
              context.fill(
                path,
                with: .linearGradient(
                  Gradient(colors: [color, color.opacity(0)]),
                  startPoint: CGPoint(x: b.originX, y: b.originY),
                  endPoint: CGPoint(x: b.originX, y: b.originY + b.scaleY)))
            } else if alpha > 0 {
              context.fill(path, with: .color(color))
            }
          }

          if let selected = selectedMark {
            let pt = point(Float(selected.normalized.x), Float(selected.normalized.y))
            let halo = CGRect(x: pt.x - 8, y: pt.y - 8, width: 16, height: 16)
            context.fill(Path(ellipseIn: halo), with: .color(Color.accentColor.opacity(0.22)))
            let dot = CGRect(x: pt.x - 4, y: pt.y - 4, width: 8, height: 8)
            context.fill(Path(ellipseIn: dot), with: .color(Color.accentColor))
          }
        }
        if let selected = selectedMark {
          VStack(alignment: .leading, spacing: 2) {
            let lines = selected.label.split(separator: "\n").map(String.init)
            ForEach(Array(lines.enumerated()), id: \.offset) { idx, line in
              Text(line)
                .font(idx == 0 ? .caption2.weight(.semibold) : .caption2)
            }
          }
          .padding(.horizontal, 8)
          .padding(.vertical, 5)
          .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 6))
          .padding(6)
          .allowsHitTesting(false)
        }
      }
      .contentShape(Rectangle())
      .gesture(
        DragGesture(minimumDistance: 0)
          .onChanged { value in
            guard isInteractiveChart else { return }
            selectedMark = nearestMark(at: value.location, in: proxy.size)
          }
      )
      .accessibilityValue(selectedMark?.label.replacingOccurrences(of: "\n", with: " · ") ?? "")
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

/// Horizontal or vertical separator line with optional dashed style and centered label.
@MainActor struct EweSeparatorView<Label: View>: View {
  let vertical: Bool
  let dashed: Bool
  let color: Color
  let hasLabel: Bool
  @ViewBuilder let label: () -> Label

  @ViewBuilder
  private func rule() -> some View {
    if dashed {
      EweSeparatorLineShape(vertical: vertical)
        .stroke(color, style: StrokeStyle(lineWidth: 1, dash: [4, 2]))
        .frame(
          minWidth: vertical ? 1 : 0,
          maxWidth: vertical ? 1 : .infinity,
          minHeight: vertical ? 0 : 1,
          maxHeight: vertical ? .infinity : 1
        )
    } else {
      Rectangle()
        .fill(color)
        .frame(
          minWidth: vertical ? 1 : 0,
          maxWidth: vertical ? 1 : .infinity,
          minHeight: vertical ? 0 : 1,
          maxHeight: vertical ? .infinity : 1
        )
    }
  }

  var body: some View {
    if vertical {
      VStack(spacing: 0) {
        rule()
        if hasLabel {
          label()
            .padding(.horizontal, 8)
            .padding(.vertical, 4)
            .fixedSize()
          rule()
        }
      }
      .frame(minHeight: 12)
    } else {
      HStack(spacing: 0) {
        rule()
        if hasLabel {
          label()
            .padding(.horizontal, 8)
            .padding(.vertical, 4)
            .fixedSize()
          rule()
        }
      }
      .frame(maxWidth: .infinity)
    }
  }
}

private struct EweSeparatorLineShape: Shape {
  let vertical: Bool

  func path(in rect: CGRect) -> Path {
    var path = Path()
    if vertical {
      path.move(to: CGPoint(x: rect.midX, y: rect.minY))
      path.addLine(to: CGPoint(x: rect.midX, y: rect.maxY))
    } else {
      path.move(to: CGPoint(x: rect.minX, y: rect.midY))
      path.addLine(to: CGPoint(x: rect.maxX, y: rect.midY))
    }
    return path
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
  var canPrevious: () -> Bool = { false }
  var canNext: () -> Bool = { false }
  var onPrevious: (() -> Void)? = nil
  var onNext: (() -> Void)? = nil
  @ViewBuilder let slide: (NodeRecord) -> Slide
  @Environment(\.layoutDirection) private var layoutDirection

  private var isRtl: Bool { layoutDirection == .rightToLeft }

  var body: some View {
    let safeVisible = max(1, visible)
    let clampedPos = max(0, min(position, max(0, nodes.count - safeVisible)))
    let visibleEnd = min(nodes.count, clampedPos + safeVisible)
    let visibleNodes = Array(nodes[clampedPos..<visibleEnd])
    let base = GeometryReader { proxy in
      let viewportWidth = max(1, proxy.size.width)
      let viewportHeight = max(1, proxy.size.height)
      if isVertical {
        let slideHeight = max(
          1, (viewportHeight - gap * CGFloat(safeVisible - 1)) / CGFloat(safeVisible))
        VStack(alignment: .center, spacing: gap) {
          ForEach(visibleNodes, id: \.renderIdentity) { node in
            slide(node)
              .environment(\.eweInsideCarouselSlide, true)
              .frame(width: viewportWidth, height: slideHeight)
              .clipped()
          }
        }
        .frame(width: viewportWidth, height: viewportHeight, alignment: .top)
        .animation(.easeInOut(duration: 0.25), value: clampedPos)
      } else {
        let slideWidth = max(
          1, (viewportWidth - gap * CGFloat(safeVisible - 1)) / CGFloat(safeVisible))
        HStack(alignment: .center, spacing: gap) {
          ForEach(visibleNodes, id: \.renderIdentity) { node in
            slide(node)
              .environment(\.eweInsideCarouselSlide, true)
              .frame(width: slideWidth, height: viewportHeight)
              .clipped()
          }
        }
        .frame(width: viewportWidth, height: viewportHeight, alignment: .leading)
        .animation(.easeInOut(duration: 0.25), value: clampedPos)
      }
    }
    .frame(minWidth: 0, maxWidth: preferredWidth ?? .infinity)
    .frame(height: preferredHeight ?? 180)
    .clipped()

    #if os(iOS)
      base.background(
        CarouselPanHook(
          isVertical: isVertical,
          isRtl: isRtl,
          canPrevious: canPrevious,
          canNext: canNext,
          onPrevious: onPrevious,
          onNext: onNext
        )
      )
    #else
      base.gesture(
        DragGesture(minimumDistance: 20)
          .onEnded { value in
            let primary = isVertical
              ? value.translation.height
              : (isRtl ? -value.translation.width : value.translation.width)
            let cross = isVertical ? value.translation.width : value.translation.height
            guard abs(primary) >= 24,
              abs(primary) > abs(cross) || (isVertical && abs(primary) == abs(cross))
            else { return }
            if primary < 0 {
              if canNext() { onNext?() }
            } else if canPrevious() {
              onPrevious?()
            }
          }
      )
    #endif
  }
}

#if os(iOS)
  private struct CarouselPanHook: UIViewRepresentable {
    var isVertical: Bool
    var isRtl: Bool
    var canPrevious: () -> Bool
    var canNext: () -> Bool
    var onPrevious: (() -> Void)?
    var onNext: (() -> Void)?

    func makeUIView(context: Context) -> HookView { HookView() }

    func updateUIView(_ view: HookView, context: Context) {
      view.isVertical = isVertical
      view.isRtl = isRtl
      view.canPrevious = canPrevious
      view.canNext = canNext
      view.onPrevious = onPrevious
      view.onNext = onNext
      view.bindScrollDependencies()
    }

    static func dismantleUIView(_ view: HookView, coordinator: ()) { view.detach() }

    final class HookView: UIView, UIGestureRecognizerDelegate {
      var isVertical = false
      var isRtl = false
      var canPrevious: () -> Bool = { false }
      var canNext: () -> Bool = { false }
      var onPrevious: (() -> Void)?
      var onNext: (() -> Void)?
      private var recognizer: UIPanGestureRecognizer?

      override func didMoveToWindow() {
        super.didMoveToWindow()
        detach()
        guard let window else { return }
        let pan = UIPanGestureRecognizer(target: self, action: #selector(handlePan(_:)))
        pan.cancelsTouchesInView = true
        pan.delegate = self
        window.addGestureRecognizer(pan)
        recognizer = pan
        bindScrollDependencies()
      }

      func bindScrollDependencies() {
        guard let pan = recognizer else { return }
        var current: UIView? = superview
        while let view = current {
          if let scrollView = view as? UIScrollView {
            scrollView.panGestureRecognizer.require(toFail: pan)
          }
          current = view.superview
        }
      }

      func detach() {
        if let recognizer {
          recognizer.view?.removeGestureRecognizer(recognizer)
        }
        recognizer = nil
      }

      override func gestureRecognizerShouldBegin(_ gestureRecognizer: UIGestureRecognizer) -> Bool {
        guard gestureRecognizer === recognizer, let pan = recognizer, window != nil else {
          return super.gestureRecognizerShouldBegin(gestureRecognizer)
        }
        let location = pan.location(in: self)
        guard bounds.contains(location) else { return false }
        let velocity = pan.velocity(in: self)
        let primary = isVertical ? velocity.y : (isRtl ? -velocity.x : velocity.x)
        let cross = isVertical ? velocity.x : velocity.y
        if primary == 0 { return false }
        if abs(primary) < abs(cross) || (!isVertical && abs(primary) == abs(cross)) {
          return false
        }
        return primary < 0 ? canNext() : canPrevious()
      }

      @objc private func handlePan(_ pan: UIPanGestureRecognizer) {
        guard pan.state == .ended else { return }
        let translation = pan.translation(in: self)
        let primary = isVertical ? translation.y : (isRtl ? -translation.x : translation.x)
        let cross = isVertical ? translation.x : translation.y
        guard abs(primary) > abs(cross) || (isVertical && abs(primary) == abs(cross)) else {
          return
        }
        let span = isVertical ? bounds.height : bounds.width
        let threshold = max(24, min(64, span * 0.2))
        guard abs(primary) >= threshold else { return }
        if primary < 0 {
          if canNext() { onNext?() }
        } else if canPrevious() {
          onPrevious?()
        }
      }
    }
  }
#endif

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

/// Layout value key carrying a child's `flex-grow` weight for `EweFlexRowLayout`.
struct EweFlexGrowKey: LayoutValueKey {
  static let defaultValue: CGFloat = 0
}

/// Horizontal row layout that honors weighted `flex-grow` proportions across children.
struct EweFlexRowLayout: Layout {
  var spacing: CGFloat = 0
  var alignment: VerticalAlignment = .center

  private func widths(for subviews: Subviews, availableWidth: CGFloat) -> [CGFloat] {
    let count = subviews.count
    guard count > 0 else { return [] }
    let totalGap = spacing * CGFloat(max(0, count - 1))
    var fixedSum: CGFloat = 0
    var growSum: CGFloat = 0
    var result = Array(repeating: CGFloat(0), count: count)
    for (index, subview) in subviews.enumerated() {
      let weight = subview[EweFlexGrowKey.self]
      if weight > 0 {
        growSum += weight
      } else {
        let natural = subview.sizeThatFits(.unspecified).width
        result[index] = natural
        fixedSum += natural
      }
    }
    let remaining = max(0, availableWidth - totalGap - fixedSum)
    if growSum > 0 {
      for (index, subview) in subviews.enumerated() {
        let weight = subview[EweFlexGrowKey.self]
        if weight > 0 {
          result[index] = remaining * (weight / growSum)
        }
      }
    }
    return result
  }

  func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
    let available = proposal.width ?? 360
    let colWidths = widths(for: subviews, availableWidth: available)
    var maxHeight: CGFloat = 0
    for (index, subview) in subviews.enumerated() {
      let h = subview.sizeThatFits(ProposedViewSize(width: colWidths[index], height: nil)).height
      maxHeight = max(maxHeight, h)
    }
    let totalGap = spacing * CGFloat(max(0, subviews.count - 1))
    let totalWidth = proposal.width ?? (colWidths.reduce(0, +) + totalGap)
    return CGSize(width: totalWidth, height: maxHeight)
  }

  func placeSubviews(
    in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()
  ) {
    let colWidths = widths(for: subviews, availableWidth: bounds.width)
    var x = bounds.minX
    for (index, subview) in subviews.enumerated() {
      let w = colWidths[index]
      let h = subview.sizeThatFits(ProposedViewSize(width: w, height: bounds.height)).height
      let y: CGFloat
      switch alignment {
      case .top: y = bounds.minY
      case .bottom: y = bounds.maxY - h
      default: y = bounds.minY + (bounds.height - h) / 2
      }
      subview.place(at: CGPoint(x: x, y: y), proposal: ProposedViewSize(width: w, height: h))
      x += w + spacing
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
      } else if nodes.count == 1 {
        child(nodes[0])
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
      .allowsHitTesting(!layers.isEmpty)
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
  @Environment(\.colorScheme) private var colorScheme

  private var popupDelayMs: UInt64? {
    let classes = node.props[.utilityClasses]?.description ?? ""
    for token in classes.split(whereSeparator: { $0.isWhitespace }) {
      if token.hasPrefix("popup-delay-ms-"),
        let ms = UInt64(token.dropFirst("popup-delay-ms-".count)), ms > 0
      {
        return ms
      }
    }
    return nil
  }

  private func loadTriggerControl(in container: NodeRecord) -> NodeRecord? {
    for child in container.children.compactMap(screen.store.record) {
      let classes = child.props[.utilityClasses]?.description ?? ""
      if classes.split(whereSeparator: { $0.isWhitespace }).contains("popup-load-trigger") {
        return child
      }
      if let found = loadTriggerControl(in: child) { return found }
    }
    return nil
  }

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
    for child in container.children.compactMap(screen.store.record) {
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
    if let control = dismissControl(in: node) {
      screen.bridge.send(.tap, node: control.id, value: control.props[.value]?.description ?? "")
      return
    }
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
  }

  private var isSubmenuPopover: Bool {
    let classes = node.props[.utilityClasses]?.description ?? ""
    return classes.split(whereSeparator: { $0.isWhitespace }).contains("kit-menu-subpanel")
  }

  private func containsCheckableItem(in container: NodeRecord) -> Bool {
    for child in container.children.compactMap(screen.store.record) {
      if child.props[.hidden] == .bool(true) { continue }
      let id = child.props[.id]?.description ?? ""
      let cls = child.props[.utilityClasses]?.description ?? ""
      if id.hasSuffix("-check") || cls.contains("kit-menu-checkable")
        || (child.kind == .button && child.props[.checked] == .bool(true))
      {
        return true
      }
      if containsCheckableItem(in: child) { return true }
    }
    return false
  }

  var body: some View {
    let appleMenu = designStyle == .appleIOS && isMenuOrSelectPopover
    let hasCheckable = appleMenu && containsCheckableItem(in: node)
    EweOverlay(identity: node.identity, zIndex: isSubmenuPopover ? 16 : 15) {
      GeometryReader { proxy in
        let maxCardWidth: CGFloat =
          appleMenu
          ? min(max(proxy.size.width - 32, 220), 258)
          : min(max(proxy.size.width - 32, 240), 360)
        let backdropOpacity: Double = {
          if appleMenu {
            if isSubmenuPopover { return 0.0 }
            return colorScheme == .dark ? 0.12 : 0.04
          }
          return 0.32
        }()
        ZStack(alignment: .center) {
          Color.black.opacity(backdropOpacity)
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
        .environment(\.eweInsidePopoverOverlay, true)
        .environment(\.eweInsideMenuSurface, appleMenu)
        .environment(\.eweMenuHasCheckable, hasCheckable)
        .task(id: "\(node.id):\(popupDelayMs ?? 0)") {
          guard let delayMs = popupDelayMs else { return }
          try? await Task.sleep(nanoseconds: delayMs * 1_000_000)
          guard !Task.isCancelled, let trigger = loadTriggerControl(in: node) else { return }
          let rawValue =
            trigger.props[.value]?.description ?? trigger.props[.id]?.description ?? ""
          screen.bridge.send(.tap, node: trigger.id, value: "loaded:\(rawValue)")
        }
        #if os(iOS)
          .background(EweEscapeKeyBridge(onEscape: dismiss))
        #endif
      }
      .accessibilityAction(.escape, dismiss)
    }
  }

  private var isMenuOrSelectPopover: Bool {
    let classes = node.props[.utilityClasses]?.description ?? ""
    let tokens = classes.split(whereSeparator: { $0.isWhitespace })
    if tokens.contains("kit-dp-popup") || tokens.contains("picker-popover")
      || tokens.contains("color-sheet") || tokens.contains("color-sheet-card")
    {
      return false
    }
    let children = screen.records(node)
    if children.contains(where: { child in
      let childTokens = (child.props[.utilityClasses]?.description ?? "")
        .split(whereSeparator: { $0.isWhitespace })
      return childTokens.contains("color-sheet-card") || childTokens.contains("color-sheet")
        || childTokens.contains("picker-popover") || childTokens.contains("kit-dp-popup")
    }) {
      return false
    }
    if tokens.contains("kit-menu-popup") || tokens.contains("menu-entries")
      || tokens.contains("popup-dropdown") || tokens.contains("select-popup")
      || tokens.contains("kit-select-popup")
    {
      return true
    }
    return children.contains { child in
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
    if designStyle == .appleIOS && isMenuOrSelectPopover {
      let shape = RoundedRectangle(cornerRadius: 14, style: .continuous)
      let tintBg =
        colorScheme == .dark
        ? (EweTheme.color("#252528") ?? Color(uiColor: .secondarySystemGroupedBackground)).opacity(0.94)
        : (EweTheme.color("#FAF9FB") ?? Color(uiColor: .secondarySystemGroupedBackground)).opacity(0.94)
      let edgeColor = colorScheme == .dark ? Color.white.opacity(0.08) : Color.black.opacity(0.05)
      ViewThatFits(in: .vertical) {
        panel.fixedSize(horizontal: false, vertical: true)
        ScrollView { panel }
      }
      .frame(minWidth: 230, maxWidth: 258, alignment: .leading)
      .background(.regularMaterial, in: shape)
      .background(tintBg, in: shape)
      .clipShape(shape)
      .overlay(shape.stroke(edgeColor, lineWidth: 0.5))
      .shadow(
        color: Color.black.opacity(colorScheme == .dark ? 0.42 : 0.16),
        radius: 18, x: 0, y: 8)
    } else if designStyle == .appleIOS {
      let radius: CGFloat = isDatePickerPopover ? 16 : 20
      let inset: CGFloat = 16
      let shape = RoundedRectangle(cornerRadius: radius, style: .continuous)
      ViewThatFits(in: .vertical) {
        panel.padding(inset).fixedSize(horizontal: false, vertical: true)
        ScrollView { panel.padding(inset) }
      }
      #if os(iOS)
        .background(
          EweTheme.iosSurfaceBackground(
            .card, designStyle: .appleIOS, dark: colorScheme == .dark).opacity(0.97),
          in: shape)
        .overlay(shape.stroke(Color(uiColor: .separator).opacity(0.45), lineWidth: 0.5))
      #else
        .background(.regularMaterial, in: shape)
      #endif
      .shadow(
        color: Color.black.opacity(0.20),
        radius: 20, x: 0, y: 10)
    } else {
      let radius: CGFloat = isMenuOrSelectPopover ? 6 : 8
      let inset: CGFloat = isMenuOrSelectPopover ? 4 : 12
      let shape = RoundedRectangle(cornerRadius: radius)
      ViewThatFits(in: .vertical) {
        panel.padding(inset).fixedSize(horizontal: false, vertical: true)
        ScrollView { panel.padding(inset) }
      }
      #if os(iOS)
        .background(
          EweTheme.iosSurfaceBackground(
            .card, designStyle: .gpuiKit, dark: colorScheme == .dark),
          in: shape)
        .overlay(
          shape.stroke(
            EweTheme.iosSurfaceBorder(designStyle: .gpuiKit, dark: colorScheme == .dark),
            lineWidth: 1))
      #else
        .background(.background, in: shape)
        .overlay(shape.stroke(Color.secondary.opacity(0.28), lineWidth: 1))
      #endif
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
    let appleMenu = designStyle == .appleIOS && isMenuOrSelectPopover
    let directChildren = screen.records(node).filter { $0.props[.hidden] != .bool(true) }
    let isSep: (NodeRecord) -> Bool = { child in
      let c = child.props[.utilityClasses]?.description ?? ""
      return c.contains("separator") || c.contains("kit-menu-rule") || c.contains("menu-separator")
    }
    let hairline =
      EweTheme.color(colorScheme == .dark ? "#38383A" : "#E5E5EA")
      ?? Color(uiColor: .separator)
    let bodyStack = ZStack(alignment: .topLeading) {
      Color.clear
        .frame(width: 1, height: 1)
        .allowsHitTesting(false)
        .accessibilityElement(children: .ignore)
      VStack(alignment: appleMenu ? .leading : .center, spacing: appleMenu ? 0 : 8) {
        if isPickerPopover || isDatePickerPopover {
          HStack {
            Spacer(minLength: 0)
            closeButton
          }
        }
        if appleMenu && directChildren.count >= 2 {
          ForEach(Array(directChildren.enumerated()), id: \.element.renderIdentity) { index, child in
            if index > 0 && !isSep(child) && !isSep(directChildren[index - 1]) {
              Rectangle()
                .fill(hairline)
                .frame(height: 0.5)
                .frame(maxWidth: .infinity)
            }
            EweScreen.RecordView(screen: screen, n: child)
          }
        } else {
          content()
        }
      }
    }
    if case .text(let label) = node.props[.a11yLabel] {
      bodyStack
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label)
        .accessibilityIdentifier(node.props[.id]?.description ?? "ewe-node-\(node.id)")
    } else {
      bodyStack
        .accessibilityElement(children: .contain)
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

  private var isAlertDialog: Bool {
    Self.hasClassToken("alert-dialog", in: node, children: screen.records(node))
  }

  private enum SheetEdge {
    case left, right, top, bottom
  }

  private var sheetEdge: SheetEdge? {
    let children = screen.records(node)
    if Self.hasClassToken("sheet-left", in: node, children: children)
      || Self.hasClassToken("sheet-start", in: node, children: children)
      || Self.hasClassToken("kit-sheet-edge-left", in: node, children: children)
    {
      return .left
    }
    if Self.hasClassToken("sheet-right", in: node, children: children)
      || Self.hasClassToken("sheet-end", in: node, children: children)
      || Self.hasClassToken("kit-sheet-edge-right", in: node, children: children)
    {
      return .right
    }
    if Self.hasClassToken("sheet-top", in: node, children: children)
      || Self.hasClassToken("kit-sheet-edge-top", in: node, children: children)
    {
      return .top
    }
    if Self.hasClassToken("sheet-bottom", in: node, children: children)
      || Self.hasClassToken("kit-sheet-edge-bottom", in: node, children: children)
    {
      return .bottom
    }
    return nil
  }

  private var isTableModal: Bool {
    Self.hasClassToken("kit-dialog-table-modal", in: node, children: screen.records(node))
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

  func strictCancelControl(in container: NodeRecord) -> NodeRecord? {
    for child in screen.records(container) {
      if child.kind == .cancelButton, child.actions[.tap] != nil,
        child.props[.enabled] != .bool(false) { return child }
      if child.kind != .modal, let cancel = strictCancelControl(in: child) { return cancel }
    }
    return nil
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
          || id.hasSuffix("-cancel") || id.hasSuffix("-cross")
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
    guard !isLocked && !isAlertDialog else { return }
    guard let control = cancelControl(in: node) ?? singleActionFallback(in: node) else { return }
    screen.bridge.send(.tap, node: control.id, value: control.props[.value]?.description ?? "")
  }

  private func escapeDismiss() {
    guard !isLocked else { return }
    let control = strictCancelControl(in: node)
    guard let control else { return }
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

    let customHeight: CGFloat? = {
      if case .length(let pts, "pt") = node.props[.height] { return CGFloat(pts) }
      if case .points(let pts) = modalStyle.height { return pts }
      return nil
    }()
    let modalId = node.props[.id]?.description ?? "ewe-modal-\(node.id)"
    let edge = sheetEdge
    let stackAlignment: Alignment = {
      if let edge {
        switch edge {
        case .left: return .leading
        case .right: return .trailing
        case .top: return .top
        case .bottom: return .bottom
        }
      }
      return bottomAligned ? .bottom : .center
    }()

    let isCompact = horizontalSizeClass == .compact

    return GeometryReader { geometry in
      let compactMaxWidth = max(280, geometry.size.width - 32)
      let clampedCustomWidth: CGFloat? = {
        guard let customWidth else { return nil }
        if isCompact && customWidth > 300 {
          return min(customWidth, compactMaxWidth)
        }
        return customWidth
      }()
      let customSurfaceMaxWidth: CGFloat =
        isCompact
        ? min(clampedCustomWidth ?? compactMaxWidth, compactMaxWidth)
        : (customWidth ?? .infinity)
      let appleIOSMaxWidth: CGFloat =
        isCompact
        ? min(clampedCustomWidth ?? 340, compactMaxWidth)
        : (customWidth ?? 340)
      let gpuiKitMaxWidth: CGFloat =
        isCompact
        ? min(clampedCustomWidth ?? compactMaxWidth, compactMaxWidth)
        : (customWidth ?? .infinity)

      ZStack(alignment: stackAlignment) {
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
      if let edge {
        let isHorizontalEdge = (edge == .left || edge == .right)
        let sheetMaxWidth: CGFloat = isHorizontalEdge ? min(max(customWidth ?? 292, 280), 300) : .infinity
        let sheetMaxHeight: CGFloat = isHorizontalEdge ? .infinity : min(customHeight ?? 520, 520)
        let outerRadius: CGFloat = designStyle == .appleIOS ? 20 : 8
        let cornerRadii: RectangleCornerRadii = {
          switch edge {
          case .left:
            return RectangleCornerRadii(
              topLeading: 0, bottomLeading: 0, bottomTrailing: outerRadius, topTrailing: outerRadius)
          case .right:
            return RectangleCornerRadii(
              topLeading: outerRadius, bottomLeading: outerRadius, bottomTrailing: 0, topTrailing: 0)
          case .top:
            return RectangleCornerRadii(
              topLeading: 0, bottomLeading: outerRadius, bottomTrailing: outerRadius, topTrailing: 0)
          case .bottom:
            return RectangleCornerRadii(
              topLeading: outerRadius, bottomLeading: 0, bottomTrailing: 0, topTrailing: outerRadius)
          }
        }()
        let shape = UnevenRoundedRectangle(cornerRadii: cornerRadii, style: .continuous)
        VStack(alignment: .leading, spacing: 0) {
          if isHorizontalEdge {
            ScrollView {
              panel.padding(16)
            }
          } else {
            panel.padding(16)
          }
        }
        .frame(
          maxWidth: sheetMaxWidth,
          maxHeight: sheetMaxHeight,
          alignment: .topLeading
        )
        #if os(iOS)
          .background(
            designStyle == .appleIOS
              ? EweTheme.iosSurfaceBackground(
                .card, designStyle: .appleIOS, dark: colorScheme == .dark).opacity(0.95)
              : EweTheme.iosSurfaceBackground(
                .card, designStyle: designStyle, dark: colorScheme == .dark),
            in: shape)
          .overlay(
            shape.stroke(
              designStyle == .appleIOS
                ? Color(uiColor: .separator).opacity(0.35)
                : EweTheme.iosSurfaceBorder(designStyle: designStyle, dark: colorScheme == .dark),
              lineWidth: designStyle == .appleIOS ? 0.5 : 1)
              .allowsHitTesting(false))
        #else
          .background(.regularMaterial, in: shape)
          .overlay(shape.stroke(Color.secondary.opacity(0.28), lineWidth: 1))
        #endif
        .shadow(color: Color.black.opacity(0.22), radius: 18, x: 0, y: 8)
        .zIndex(1)
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier(modalId)
      } else if bottomAligned {
        panel
          .accessibilityElement(children: .contain)
          .accessibilityIdentifier(modalId)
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
        .frame(minWidth: 0, maxWidth: customSurfaceMaxWidth)
        .padding(.horizontal, 16)
        .padding(.vertical, 24)
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier(modalId)
        card
      } else if designStyle == .appleIOS && isAlertDialog {
        EweAppleAlertDialogView(
          screen: screen,
          node: node,
          modalId: modalId,
          maxWidth: min(max(280, geometry.size.width - 48), 336)
        )
        .padding(.horizontal, 24)
        .padding(.vertical, 24)
      } else if designStyle == .appleIOS {
        let shape = RoundedRectangle(cornerRadius: 28, style: .continuous)
        Group {
          if isTableModal {
            panel.padding(22).frame(maxHeight: 560, alignment: .top)
          } else if modalId == "dialog-share-modal" {
            panel.padding(22).fixedSize(horizontal: false, vertical: true)
          } else {
            ViewThatFits(in: .vertical) {
              panel.padding(22).fixedSize(horizontal: false, vertical: true)
              ScrollView { panel.padding(22) }
            }
          }
        }
        #if os(iOS)
        .background(
          EweTheme.iosSurfaceBackground(
            .card, designStyle: .appleIOS, dark: colorScheme == .dark).opacity(0.96),
          in: shape)
        .overlay(shape.stroke(Color(uiColor: .separator).opacity(0.35), lineWidth: 0.5))
        #else
        .background(.regularMaterial, in: shape)
        #endif
        .shadow(color: Color.black.opacity(0.22), radius: 24, x: 0, y: 12)
        .frame(minWidth: 0, maxWidth: appleIOSMaxWidth)
        .padding(.horizontal, 16)
        .padding(.vertical, 24)
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier(modalId)
      } else {
        let shape = RoundedRectangle(cornerRadius: 8)
        Group {
          if isTableModal {
            panel.padding(16).frame(maxHeight: 560, alignment: .top)
          } else if modalId == "dialog-share-modal" {
            panel.padding(16).fixedSize(horizontal: false, vertical: true)
          } else {
            ViewThatFits(in: .vertical) {
              panel.padding(16).fixedSize(horizontal: false, vertical: true)
              ScrollView { panel.padding(16) }
            }
          }
        }
        #if os(iOS)
        .background(
          EweTheme.iosSurfaceBackground(
            .card, designStyle: .gpuiKit, dark: colorScheme == .dark),
          in: shape)
        .overlay(
          shape.stroke(
            EweTheme.iosSurfaceBorder(designStyle: .gpuiKit, dark: colorScheme == .dark),
            lineWidth: 1))
        #else
        .background(.background, in: shape)
        .overlay(shape.stroke(Color.secondary.opacity(0.28), lineWidth: 1))
        #endif
        .frame(minWidth: 0, maxWidth: gpuiKitMaxWidth)
        .padding(.horizontal, 16)
        .padding(.vertical, 24)
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier(modalId)
      }
      }
      .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
    .frame(maxWidth: .infinity, maxHeight: .infinity)
    .eweLayerHost()
    #if os(iOS)
      .background(EweEscapeKeyBridge(onEscape: escapeDismiss))
    #endif
    .accessibilityAction(.escape, escapeDismiss)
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

/// Dedicated Apple Human Interface Guidelines (HIG) presentation for `AlertDialog` on `.appleIOS`.
@MainActor private struct EweAppleAlertDialogView: View {
  let screen: EweScreen
  let node: NodeRecord
  let modalId: String
  let maxWidth: CGFloat
  @Environment(\.colorScheme) private var colorScheme

  private struct ParsedAlert {
    var bodyId: String?
    var footerId: String?
    var icon: NodeRecord?
    var iconPlacement: IconPlacement = .none
    var title: NodeRecord?
    var message: NodeRecord?
    var closeTrigger: NodeRecord?
    var footerVertical: Bool = false
    var footerButtons: [NodeRecord] = []
  }

  private enum IconPlacement {
    case none
    case leading
    case topCentered
  }

  private enum ActionRole {
    case secondary
    case primary
    case destructive
  }

  private var isDark: Bool { colorScheme == .dark }

  private var cardFill: Color {
    #if os(iOS)
      EweTheme.color(isDark ? "#252528" : "#FAF9FB")
        ?? Color(uiColor: .secondarySystemGroupedBackground)
    #else
      EweTheme.color(isDark ? "#252528" : "#FAF9FB") ?? Color.gray.opacity(0.15)
    #endif
  }

  private var cardBorder: Color {
    isDark ? Color.white.opacity(0.14) : Color.black.opacity(0.08)
  }

  private var titleColor: Color {
    EweTheme.color(isDark ? "#F5F5F7" : "#1C1C1E") ?? Color.primary
  }

  private var bodyColor: Color {
    (EweTheme.color(isDark ? "#EBEBF5" : "#3C3C43") ?? Color.secondary).opacity(0.80)
  }

  private var primaryPillFill: Color {
    EweTheme.color(isDark ? "#0A84FF" : "#007AFF") ?? Color.accentColor
  }

  private var destructivePillFill: Color {
    EweTheme.color(isDark ? "#FF453A" : "#FF3B30") ?? Color.red
  }

  private var secondaryPillFill: Color {
    EweTheme.color(isDark ? "#3A3A3C" : "#E5E5EA") ?? Color.secondary.opacity(0.2)
  }

  private func classTokens(_ record: NodeRecord) -> [Substring] {
    (record.props[.utilityClasses]?.description ?? "").split(whereSeparator: { $0.isWhitespace })
  }

  private func buttonRole(for button: NodeRecord) -> ActionRole {
    let tokens = classTokens(button)
    let id = button.props[.id]?.description ?? ""
    if button.kind == .destructiveButton
      || tokens.contains("kit-confirm-danger")
      || tokens.contains("kit-confirm-danger-outline")
      || tokens.contains("kit-confirm-discard")
      || tokens.contains(where: { $0.contains("danger") || $0.contains("destructive") })
    {
      return .destructive
    }
    if button.kind == .cancelButton
      || tokens.contains("kit-confirm-outline")
      || tokens.contains("kit-confirm-deny")
      || id.hasSuffix("-cancel")
    {
      return .secondary
    }
    return .primary
  }

  private func parseAlert() -> ParsedAlert {
    var parsed = ParsedAlert()

    func collectFooterButtons(_ container: NodeRecord) {
      for child in screen.records(container) {
        let tokens = classTokens(child)
        if child.kind == .button || child.kind == .cancelButton || child.kind == .submitButton
          || child.kind == .destructiveButton
        {
          parsed.footerButtons.append(child)
        } else if child.kind == .stack, tokens.contains("button-with-content"),
          let trigger = screen.records(child).first(where: {
            $0.kind == .button || $0.kind == .cancelButton || $0.kind == .submitButton
              || $0.kind == .destructiveButton
          })
        {
          parsed.footerButtons.append(trigger)
        } else {
          collectFooterButtons(child)
        }
      }
    }

    func walkBody(_ current: NodeRecord) {
      let tokens = classTokens(current)
      let id = current.props[.id]?.description ?? ""

      if tokens.contains("alert-dialog-header") {
        let isHorizontal = current.props[.axis]?.description.lowercased() == "horizontal"
        let isCentered = current.props[.align]?.description.lowercased() == "center"
        for child in screen.records(current) {
          let childTokens = classTokens(child)
          let childId = child.props[.id]?.description ?? ""
          if child.kind == .image, childId != "alert-dialog-cross-icon",
            !childTokens.contains("kit-confirm-cross-icon")
          {
            parsed.icon = child
            parsed.iconPlacement = isCentered && !isHorizontal ? .topCentered : .leading
          } else if childTokens.contains("button-with-content"),
            let trigger = screen.records(child).first(where: {
              classTokens($0).contains("kit-confirm-cross")
                || ($0.props[.id]?.description ?? "").hasSuffix("-cross")
            })
          {
            parsed.closeTrigger = trigger
          } else if childTokens.contains("kit-confirm-cross") || childId.hasSuffix("-cross") {
            parsed.closeTrigger = child
          } else {
            walkBody(child)
          }
        }
        return
      }

      if current.kind == .text {
        if tokens.contains("kit-confirm-title") || id.hasSuffix("-title") {
          parsed.title = current
        } else if tokens.contains("kit-confirm-description")
          || tokens.contains("kit-confirm-question") || id.hasSuffix("-message")
        {
          parsed.message = current
        } else if parsed.message == nil {
          parsed.message = current
        }
        return
      }

      for child in screen.records(current) {
        walkBody(child)
      }
    }

    func walkRoot(_ current: NodeRecord) {
      let tokens = classTokens(current)
      let id = current.props[.id]?.description ?? ""
      if tokens.contains("alert-dialog-body") || id.hasSuffix("-body") {
        parsed.bodyId = id.isEmpty ? nil : id
        walkBody(current)
        return
      }
      if tokens.contains("alert-dialog-footer") || id.hasSuffix("-footer") {
        parsed.footerId = id.isEmpty ? nil : id
        let isHorizontal = current.props[.axis]?.description.lowercased() == "horizontal"
        collectFooterButtons(current)
        parsed.footerVertical = !isHorizontal && parsed.footerButtons.count > 1
        return
      }
      for child in screen.records(current) {
        walkRoot(child)
      }
    }

    walkRoot(node)
    return parsed
  }

  private func sendTap(_ button: NodeRecord) {
    screen.bridge.send(.tap, node: button.id, value: button.props[.value]?.description ?? "")
  }

  @ViewBuilder
  private func pillButton(_ button: NodeRecord) -> some View {
    let role = buttonRole(for: button)
    let title = button.text ?? button.props[.a11yLabel]?.description ?? ""
    let buttonId = button.props[.id]?.description ?? "ewe-node-\(button.id)"
    let a11yLabel = button.props[.a11yLabel]?.description ?? title
    let fill: Color = {
      switch role {
      case .primary: return primaryPillFill
      case .destructive: return destructivePillFill
      case .secondary: return secondaryPillFill
      }
    }()
    let labelColor: Color = role == .secondary ? titleColor : Color.white
    let fontWeight: Font.Weight = role == .secondary ? .medium : .semibold
    let swiftRole: ButtonRole? = {
      switch role {
      case .destructive: return .destructive
      case .secondary: return .cancel
      case .primary: return nil
      }
    }()

    Button(role: swiftRole) {
      sendTap(button)
    } label: {
      Text(title)
        .font(.system(size: 17, weight: fontWeight))
        .lineLimit(1)
        .minimumScaleFactor(0.85)
        .foregroundStyle(labelColor)
        .frame(maxWidth: .infinity, minHeight: 44, maxHeight: 44)
        .background(Capsule().fill(fill))
        .contentShape(Capsule())
    }
    .buttonStyle(.plain)
    .disabled(button.props[.enabled] == .bool(false))
    .accessibilityIdentifier(buttonId)
    .accessibilityLabel(a11yLabel)
  }

  var body: some View {
    let parsed = parseAlert()
    let shape = RoundedRectangle(cornerRadius: 28, style: .continuous)
    let isCenteredHeader =
      parsed.iconPlacement == .topCentered
      || parsed.title.map { classTokens($0).contains("kit-confirm-center") } == true
    let textAlignment: TextAlignment = isCenteredHeader ? .center : .leading
    let frameAlignment: Alignment = isCenteredHeader ? .center : .leading
    let stackAlignment: HorizontalAlignment = isCenteredHeader ? .center : .leading

    let cardContent = VStack(alignment: stackAlignment, spacing: 20) {
      VStack(alignment: stackAlignment, spacing: 8) {
        if let icon = parsed.icon, parsed.iconPlacement == .topCentered {
          EweScreen.RecordView(screen: screen, n: icon)
            .frame(maxWidth: .infinity, alignment: .center)
            .padding(.bottom, 4)
        }

        if let title = parsed.title {
          let titleText = Text(title.text ?? "")
            .font(.system(size: 17, weight: .semibold))
            .foregroundStyle(titleColor)
            .multilineTextAlignment(textAlignment)
            .fixedSize(horizontal: false, vertical: true)
            .accessibilityIdentifier(title.props[.id]?.description ?? "alert-dialog-title")
            .accessibilityAddTraits(.isHeader)

          if let icon = parsed.icon, parsed.iconPlacement == .leading {
            HStack(alignment: .top, spacing: 8) {
              EweScreen.RecordView(screen: screen, n: icon)
              titleText
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
          } else {
            titleText
              .frame(maxWidth: .infinity, alignment: frameAlignment)
          }
        }

        if let message = parsed.message {
          Text(message.text ?? "")
            .font(.system(size: parsed.title == nil ? 16 : 15, weight: parsed.title == nil ? .medium : .regular))
            .foregroundStyle(parsed.title == nil ? titleColor : bodyColor)
            .lineSpacing(3)
            .multilineTextAlignment(textAlignment)
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, alignment: frameAlignment)
            .accessibilityIdentifier(message.props[.id]?.description ?? "alert-dialog-message")
        }
      }
      .frame(maxWidth: .infinity, alignment: frameAlignment)
      .overlay(alignment: .topTrailing) {
        if let closeTrigger = parsed.closeTrigger {
          let closeId = closeTrigger.props[.id]?.description ?? "alert-dialog-cross"
          Button {
            sendTap(closeTrigger)
          } label: {
            Color.clear
              .frame(width: 24, height: 24)
              .contentShape(Rectangle())
          }
          .buttonStyle(.plain)
          .accessibilityIdentifier(closeId)
          .accessibilityLabel(closeTrigger.props[.a11yLabel]?.description ?? "Close")
        }
      }
      .accessibilityElement(children: .contain)
      .accessibilityIdentifier(parsed.bodyId ?? "alert-dialog-body")

      if !parsed.footerButtons.isEmpty {
        Group {
          if parsed.footerVertical {
            VStack(spacing: 10) {
              ForEach(parsed.footerButtons, id: \.identity) { btn in
                pillButton(btn)
              }
            }
          } else {
            HStack(spacing: 12) {
              ForEach(parsed.footerButtons, id: \.identity) { btn in
                pillButton(btn)
              }
            }
          }
        }
        .frame(maxWidth: .infinity)
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier(parsed.footerId ?? "alert-dialog-footer")
      }
    }
    .padding(20)
    .frame(maxWidth: .infinity, alignment: .leading)
    .background(cardFill, in: shape)
    .overlay(
      shape
        .stroke(cardBorder, lineWidth: 0.5)
        .allowsHitTesting(false)
    )
    .shadow(
      color: Color.black.opacity(isDark ? 0.45 : 0.18),
      radius: 26,
      x: 0,
      y: 12
    )
    .frame(minWidth: 0, maxWidth: maxWidth)

    if case .text(let label) = node.props[.a11yLabel] {
      cardContent
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label)
        .accessibilityIdentifier(modalId)
    } else {
      cardContent
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier(modalId)
    }
  }
}

#if os(iOS)
  /// Captures hardware Escape key presses on iOS for active overlays (popovers and modals).
  private struct EweEscapeKeyBridge: UIViewControllerRepresentable {
    let onEscape: () -> Void

    func makeUIViewController(context: Context) -> EscapeKeyViewController {
      let controller = EscapeKeyViewController()
      controller.onEscape = onEscape
      return controller
    }

    func updateUIViewController(_ uiViewController: EscapeKeyViewController, context: Context) {
      uiViewController.onEscape = onEscape
    }

    final class EscapeKeyViewController: UIViewController {
      private static let darwinEscapeName = CFNotificationName("io.ewe.ui.escape" as CFString)
      @MainActor private static var activeStack: [ObjectIdentifier] = []
      var onEscape: (() -> Void)?
      private var registeredDarwin = false

      override var canBecomeFirstResponder: Bool { true }

      override var keyCommands: [UIKeyCommand]? {
        let command = UIKeyCommand(
          input: UIKeyCommand.inputEscape,
          modifierFlags: [],
          action: #selector(handleEscape)
        )
        command.wantsPriorityOverSystemBehavior = true
        return [command]
      }

      override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        registerDarwinObserver()
        claimFirstResponderIfIdle()
      }

      override func viewWillDisappear(_ animated: Bool) {
        super.viewWillDisappear(animated)
        unregisterDarwinObserver()
      }

      deinit {
        if registeredDarwin {
          let observer = Unmanaged.passUnretained(self).toOpaque()
          CFNotificationCenterRemoveObserver(
            CFNotificationCenterGetDarwinNotifyCenter(),
            observer,
            Self.darwinEscapeName,
            nil
          )
        }
      }

      override func didMove(toParent parent: UIViewController?) {
        super.didMove(toParent: parent)
        if parent != nil {
          registerDarwinObserver()
          claimFirstResponderIfIdle()
        } else {
          unregisterDarwinObserver()
        }
      }

      private func registerDarwinObserver() {
        guard !registeredDarwin else { return }
        registeredDarwin = true
        let token = ObjectIdentifier(self)
        Self.activeStack.removeAll(where: { $0 == token })
        Self.activeStack.append(token)
        let observer = Unmanaged.passUnretained(self).toOpaque()
        CFNotificationCenterAddObserver(
          CFNotificationCenterGetDarwinNotifyCenter(),
          observer,
          { _, observer, _, _, _ in
            guard let observer else { return }
            let controller = Unmanaged<EscapeKeyViewController>.fromOpaque(observer)
              .takeUnretainedValue()
            Task { @MainActor in
              guard EscapeKeyViewController.activeStack.last == ObjectIdentifier(controller) else {
                return
              }
              controller.onEscape?()
            }
          },
          Self.darwinEscapeName.rawValue,
          nil,
          .deliverImmediately
        )
      }

      private func unregisterDarwinObserver() {
        guard registeredDarwin else { return }
        registeredDarwin = false
        let token = ObjectIdentifier(self)
        Self.activeStack.removeAll(where: { $0 == token })
        let observer = Unmanaged.passUnretained(self).toOpaque()
        CFNotificationCenterRemoveObserver(
          CFNotificationCenterGetDarwinNotifyCenter(),
          observer,
          Self.darwinEscapeName,
          nil
        )
      }

      private func claimFirstResponderIfIdle() {
        DispatchQueue.main.async { [weak self] in
          guard let self, self.view.window != nil, !self.hasActiveTextResponder() else { return }
          self.becomeFirstResponder()
        }
      }

      override func pressesBegan(_ presses: Set<UIPress>, with event: UIPressesEvent?) {
        if presses.contains(where: { $0.key?.keyCode == .keyboardEscape }) {
          onEscape?()
          return
        }
        super.pressesBegan(presses, with: event)
      }

      @objc private func handleEscape() {
        onEscape?()
      }

      private func hasActiveTextResponder() -> Bool {
        guard let window = view.window else { return false }
        func findFirstResponder(in current: UIView) -> UIResponder? {
          if current.isFirstResponder { return current }
          for subview in current.subviews {
            if let found = findFirstResponder(in: subview) { return found }
          }
          return nil
        }
        guard let responder = findFirstResponder(in: window) else { return false }
        return responder is UITextInput
      }
    }
  }
#endif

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
  @Environment(\.colorScheme) private var colorScheme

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
            EweTheme.iosSurfaceBackground(
              .card, designStyle: designStyle, dark: colorScheme == .dark))
          .overlay(
            designStyle == .gpuiKit
              ? shape.stroke(
                EweTheme.iosSurfaceBorder(designStyle: .gpuiKit, dark: colorScheme == .dark),
                lineWidth: 1)
              : nil)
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
    let classTokens = classes.split(whereSeparator: { $0.isWhitespace })
    if classTokens.contains("external-link") {
      let candidate = button.props[.value]?.description ?? button.props[.source]?.description ?? ""
      if let url = URL(string: candidate),
        let scheme = url.scheme?.lowercased(), ["http", "https"].contains(scheme)
      {
        _ = store.commands?.run(.openUrl, args: ["url": .text(candidate)])
      }
    }
    var copyAction: (@MainActor () -> Void)? = nil
    if classTokens.contains("clipboard-copy-value") {
      let value = button.props[.value]?.description ?? ""
      copyAction = { EweScreen.writePasteboard(value) }
    }
    guard let draft, button.kind == .submitButton else {
      let rawValue = button.props[.value]?.description ?? ""
      let tapValue =
        (classTokens.contains("time-segment") && !rawValue.isEmpty && !rawValue.contains(":"))
        ? "\(rawValue):up"
        : rawValue
      bridge.send(
        .tap,
        node: button.id,
        value: tapValue,
        onAccepted: copyAction
      )
      return
    }
    let field = submitField(for: button)
    if button.actions[.tap] != nil {
      bridge.send(
        .tap,
        node: button.id,
        value: field.map(draft.value(for:)) ?? "",
        onAccepted: copyAction
      )
    } else if let field {
      bridge.send(.submit, node: field.id, value: draft.value(for: field))
    }
  }

  static func writePasteboard(_ text: String) {
    #if os(iOS)
      UIPasteboard.general.string = text
    #elseif os(macOS)
      NSPasteboard.general.clearContents()
      NSPasteboard.general.setString(text, forType: .string)
    #endif
  }

  func submitField(for button: NodeRecord) -> NodeRecord? {
    guard let parent = button.parent.flatMap(store.record) else { return nil }
    let inputs = records(parent).filter {
      $0.kind == .textInput && $0.actions[.submit] != nil && $0.props[.enabled] != .bool(false)
    }
    return inputs.count == 1 ? inputs.first : nil
  }

}
