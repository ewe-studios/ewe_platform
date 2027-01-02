import EweWire
import SwiftUI

@MainActor public struct EweScreen: View {
  public let store: NodeStore
  public let bridge: EventBridge
  let theme: EweTheme
  public init(
    store: NodeStore, bridge: EventBridge, colors: [UInt32: Color] = [:],
    fonts: [UInt32: Font] = [:]
  ) {
    self.store = store
    self.bridge = bridge
    self.theme = EweTheme(colors: colors, fonts: fonts)
  }
  public init(store: NodeStore, bridge: EventBridge, theme: EweTheme) {
    self.store = store
    self.bridge = bridge
    self.theme = theme
  }
  public var body: some View {
    root.frame(maxWidth: .infinity, maxHeight: .infinity).eweLayerHost()
  }
  private var root: AnyView {
    #if os(iOS)
      if let root = store.record(1), let navigation = rootNavigation(root) { return navigation }
    #endif
    return node(1)
  }
  static func isHiddenDesktopElement(_ node: NodeRecord) -> Bool {
    guard let classes = node.props[.utilityClasses]?.description else { return false }
    let tokens = classes.split(whereSeparator: { $0.isWhitespace })
    #if os(iOS)
      if tokens.contains("hover-only")
        && !tokens.contains("notification-close")
        && !tokens.contains("att-remove-anchor")
      {
        return true
      }
    #endif
    return tokens.contains("desktop-overlay-trigger")
      || tokens.contains("hover-tooltip")
      || tokens.contains("toast-expire")
  }
  static func isNotificationOverlay(_ node: NodeRecord, classTokens: [Substring]) -> Bool {
    if classTokens.contains("notification-stack")
      || classTokens.contains("notification-layer")
      || classTokens.contains("toast-layer")
      || classTokens.contains("kit-notification-layer")
      || classTokens.contains("notification-region")
    {
      return true
    }
    if classTokens.contains("notification"), classTokens.contains("live-region-polite") {
      return true
    }
    if node.props[.id]?.description == "alert-dialog-notification" {
      return true
    }
    return false
  }
  func records(_ node: NodeRecord) -> [NodeRecord] {
    node.children.compactMap(store.record).filter {
      $0.props[.hidden] != .bool(true) && !Self.isHiddenDesktopElement($0)
    }
  }
  func effectiveStyle(for node: NodeRecord, dark: Bool, compact: Bool) -> ResolvedStyle {
    let classes = node.props[.utilityClasses]?.description ?? ""
    var style = theme.resolve(classes, dark: dark, compact: compact)
    if node.kind == .stack,
      classes.split(whereSeparator: { $0.isWhitespace }).contains("button-with-content"),
      let trigger = records(node).first(where: {
        $0.kind == .button || $0.kind == .cancelButton || $0.kind == .submitButton
          || $0.kind == .destructiveButton
      })
    {
      let triggerClasses = trigger.props[.utilityClasses]?.description ?? ""
      let triggerStyle = theme.resolve(triggerClasses, dark: dark, compact: compact)
      if style.position == nil { style.position = triggerStyle.position }
      if style.top == nil { style.top = triggerStyle.top }
      if style.right == nil { style.right = triggerStyle.right }
      if style.bottom == nil { style.bottom = triggerStyle.bottom }
      if style.left == nil { style.left = triggerStyle.left }
      if style.flexGrow == nil { style.flexGrow = triggerStyle.flexGrow }
      if !style.fillWidth { style.fillWidth = triggerStyle.fillWidth }
    }
    return style
  }
  private func children(_ n: NodeRecord) -> some View {
    ForEach(
      n.children.compactMap(store.record).filter { !Self.isHiddenDesktopElement($0) },
      id: \.renderIdentity
    ) { child in
      RecordView(screen: self, n: child)
    }
  }
  private func node(_ id: UInt32) -> AnyView {
    guard let n = store.record(id) else { return AnyView(EmptyView()) }
    return AnyView(RecordView(screen: self, n: n))
  }
  @MainActor struct RecordView: View {
    private static func containsDescendant(
      id targetId: String, in node: NodeRecord, store: NodeStore
    ) -> Bool {
      if node.props[.id]?.description == targetId {
        return true
      }
      for childId in node.children {
        if let child = store.record(childId),
          containsDescendant(id: targetId, in: child, store: store)
        {
          return true
        }
      }
      return false
    }

    private static func containsNamedDescendant(
      in node: NodeRecord, store: NodeStore
    ) -> Bool {
      if node.kind != .image, let id = node.props[.id]?.description, !id.isEmpty {
        return true
      }
      for childId in node.children {
        if let child = store.record(childId),
          containsNamedDescendant(in: child, store: store)
        {
          return true
        }
      }
      return false
    }

    let screen: EweScreen
    let n: NodeRecord
    @State var input = ""
    @Environment(\.eweSheetDraft) private var sheetDraft
    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.horizontalSizeClass) private var horizontalSizeClass
    @Environment(\.eweDesignStyle) private var designStyle
    @Environment(\.eweInsideHorizontalScroll) private var insideHorizontalScroll
    @Environment(\.eweInsideNotificationOverlay) private var insideNotificationOverlay
    @Environment(\.eweInsidePopoverOverlay) private var insidePopoverOverlay
    @Environment(\.eweInsideMenuSurface) private var insideMenuSurface
    @Environment(\.eweMenuHasCheckable) private var menuHasCheckable
    @Environment(\.eweServerBaseURL) private var serverBaseURL
    @Environment(\.eweNavigationScope) private var navigationScope
    var body: some View {
      rendered.modifier(NodeLanguage(node: n))
    }
    private var rendered: AnyView {
      let compact = horizontalSizeClass == .compact
      if n.props[.hidden] != .bool(true) {
        let classes = n.props[.utilityClasses]?.description ?? ""
        let classTokens = classes.split(whereSeparator: { $0.isWhitespace })
        if classTokens.contains("desktop-overlay-trigger")
          || classTokens.contains("hover-tooltip")
          || classTokens.contains("toast-expire")
        {
          return AnyView(EmptyView())
        }
        #if os(iOS)
          if classTokens.contains("hover-only")
            && !classTokens.contains("notification-close")
            && !classTokens.contains("att-remove-anchor")
          {
            return AnyView(EmptyView())
          }
        #endif
        let resolved = screen.theme.resolve(
          classes, dark: colorScheme == .dark, compact: compact)
        if (compact && resolved.hideBelowWide) || (!compact && resolved.hideWide) {
          return AnyView(EmptyView())
        }
        let isHoistedNotification =
          !insideNotificationOverlay
          && (resolved.isToast || EweScreen.isNotificationOverlay(n, classTokens: classTokens))
        if isHoistedNotification {
          let childRecords = screen.records(n)
          let hasVisibleContent =
            !childRecords.isEmpty || !(n.text?.isEmpty ?? true)
          guard hasVisibleContent else { return AnyView(EmptyView()) }
          let forwardNative =
            classTokens.contains("native-notification")
            || classTokens.contains("system-notification")
          let hasCardChildren = childRecords.contains { child in
            let tokens = (child.props[.utilityClasses]?.description ?? "")
              .split(whereSeparator: { $0.isWhitespace })
            return tokens.contains("notification-card") || tokens.contains("toast-card")
              || tokens.contains("notification-stack")
          }
          let config = EweFloatingNotificationConfig()
          let autoDismissMs = classTokens.compactMap { token -> UInt64? in
            guard token.hasPrefix("toast-auto-ms-") else { return nil }
            return UInt64(token.dropFirst("toast-auto-ms-".count))
          }.first ?? config.autoDismissMs
          let contentSignature =
            "\(n.id)|\(n.text ?? "")|\(childRecords.map { "\($0.id):\($0.text ?? "")" }.joined(separator: "|"))"
          let toastId = n.props[.id]?.description ?? "ewe-node-\(n.id)"
          return AnyView(
            EweOverlay(identity: n.identity, zIndex: 25) {
              EweFloatingNotificationBanner(
                contentSignature: contentSignature,
                wrapAsToastCard: !hasCardChildren,
                autoDismissMs: hasCardChildren ? nil : autoDismissMs,
                config: config
              ) {
                if !hasCardChildren {
                  VStack(alignment: .leading, spacing: 2) {
                    if childRecords.isEmpty {
                      Text(n.text ?? "")
                        .font(.subheadline)
                        .foregroundStyle(.primary)
                    } else {
                      screen.children(n)
                    }
                  }
                  .accessibilityElement(children: .contain)
                  .accessibilityIdentifier(toastId)
                } else {
                  ordinary
                }
              }
              .onAppear {
                if forwardNative,
                  let payload = EweNotificationCenter.extractPayload(from: n, in: screen.store)
                {
                  EweNotificationCenter.shared.post(payload)
                }
              }
            })
        }
        let isComboboxPopup = n.kind == .stack && classTokens.contains("kit-combo-popup")
        let isFloatingPopover =
          !insidePopoverOverlay
          && n.kind == .stack
          && !isComboboxPopup
          && (classTokens.contains("popover")
            || classTokens.contains("picker-popover")
            || classTokens.contains("kit-dp-popup")
            || classTokens.contains(where: { $0.hasPrefix("popup-anchor-") }))
        if isFloatingPopover {
          return AnyView(
            EwePopoverOverlay(screen: screen, node: n) {
              screen.children(n)
            })
        }
      }
      #if os(iOS)
        if designStyle == .appleIOS, n.props[.hidden] != .bool(true),
          let calendarView = screen.iosCalendarView(n)
        {
          return calendarView
        }
        if n.props[.hidden] != .bool(true), let presentation = screen.presentation(n) {
          return AnyView(presentation.modifier(EweNodeStyle(theme: screen.theme, node: n)))
        }
      #endif
      if n.kind == .stack, screen.records(n).isEmpty, n.props[.hidden] != .bool(true) {
        let classes = n.props[.utilityClasses]?.description ?? ""
        let resolved = screen.theme.resolve(
          classes, dark: colorScheme == .dark, compact: compact)
        if (resolved.flexGrow ?? 0) > 0, resolved.background == nil, resolved.borderColor == nil,
          resolved.width == nil, resolved.height == nil
        {
          return AnyView(Spacer(minLength: 0))
        }
      }
      if n.kind == .overlay, !n.behaviours.contains("DIALOG") {
        return AnyView(EweOverlay(identity: n.identity) { ordinary })
      }
      return AnyView(ordinary)
    }
    private var ordinary: some View {
      let classes = n.props[.utilityClasses]?.description ?? ""
      let compact = horizontalSizeClass == .compact
      let resolved = screen.theme.resolve(classes, dark: colorScheme == .dark, compact: compact)
      let spacing = n.points(.spacing) ?? resolved.gap
      let horizontalAlign = n.horizontalAlignment(fallback: resolved.alignItems)
      let verticalAlign = n.verticalAlignment(fallback: resolved.alignItems)
      let isGrowSpacer =
        n.kind == .stack && screen.records(n).isEmpty && (resolved.flexGrow ?? 0) > 0
        && resolved.background == nil && resolved.borderColor == nil
        && resolved.width == nil && resolved.height == nil
      let isCarouselViewport =
        n.kind == .stack
        && classes.split(whereSeparator: { $0.isWhitespace }).contains("carousel-viewport")
      let content: AnyView
      switch n.kind {
      case .stack, .segmentedControl:
        let childRecords = screen.records(n)
        let classTokens = classes.split(whereSeparator: { $0.isWhitespace })
        if isGrowSpacer {
          content = AnyView(Spacer(minLength: 0))
          break
        }
        if n.kind == .stack, classTokens.contains("label-highlighted"), !childRecords.isEmpty,
          childRecords.allSatisfy({ $0.kind == .text })
        {
          let combined = childRecords.reduce(Text("")) { partial, span in
            let spanClasses = span.props[.utilityClasses]?.description ?? ""
            let spanTokens = spanClasses.split(whereSeparator: { $0.isWhitespace })
            let spanStyle = screen.theme.resolve(
              spanClasses, dark: colorScheme == .dark, compact: compact)
            var piece = Text(span.text ?? "")
            if let weight = spanStyle.fontWeight {
              piece = piece.fontWeight(weight)
            } else if spanTokens.contains("label-strong") {
              piece = piece.fontWeight(.semibold)
            }
            if let color = spanStyle.color {
              piece = piece.foregroundColor(color)
            }
            if spanStyle.underline {
              piece = piece.underline(true)
            }
            return partial + piece
          }
          content = AnyView(combined.fixedSize(horizontal: false, vertical: true))
          break
        }
        if n.kind == .stack, classTokens.contains("progress-ring") {
          let percent = Double(n.props[.value]?.description ?? "0") ?? 0
          let diameter: CGFloat? = {
            if case .points(let w) = resolved.width { return w }
            if case .points(let h) = resolved.height { return h }
            return nil
          }()
          let strokeColor = resolved.accentColor ?? resolved.color ?? Color.accentColor
          content = AnyView(
            EweProgressRing(percent: percent, strokeColor: strokeColor, diameter: diameter)
              .accessibilityValue("\(Int(percent.rounded()))%"))
          break
        }
        if n.kind == .stack, classTokens.contains("separator") {
          let dark = colorScheme == .dark
          if designStyle == .appleIOS
            && (classTokens.contains("kit-menu-rule") || classTokens.contains("menu-separator"))
          {
            content = AnyView(
              Rectangle()
                .fill(
                  EweTheme.color(dark ? "#1C1C1E" : "#EBEBF0")
                    ?? Color.gray.opacity(0.2))
                .frame(height: 8)
                .frame(maxWidth: .infinity))
            break
          }
          let vertical =
            classTokens.contains("separator-vertical")
            || n.props[.axis]?.description.lowercased() == "vertical"
          let dashed = classTokens.contains("separator-dashed")
          let lineColor: Color = {
            if designStyle == .appleIOS {
              #if os(iOS)
                return Color(uiColor: .label).opacity(dark ? 0.30 : 0.28)
              #else
                return Color.primary.opacity(dark ? 0.30 : 0.28)
              #endif
            }
            return resolved.borderColor
              ?? EweTheme.color(dark ? "#5A5A66" : "#9EA2B0")
              ?? Color.secondary.opacity(0.5)
          }()
          content = AnyView(
            EweSeparatorView(
              vertical: vertical,
              dashed: dashed,
              color: lineColor,
              hasLabel: !childRecords.isEmpty
            ) {
              screen.children(n)
            }
          )
          break
        }
        if n.kind == .stack, classTokens.contains("spinner-ring"), childRecords.isEmpty {
          let strokeColor = resolved.color ?? Color.accentColor
          content = AnyView(
            Circle()
              .trim(from: 0, to: 0.72)
              .stroke(strokeColor, style: StrokeStyle(lineWidth: 2, lineCap: .round))
              .padding(1)
              .modifier(EweSpinnerRotation()))
          break
        }
        if n.kind == .stack, classTokens.contains("badge"), childRecords.count == 2 {
          let anchor = childRecords[0]
          let indicator = childRecords[1]
          let indClasses = indicator.props[.utilityClasses]?.description ?? ""
          let indTokens = indClasses.split(whereSeparator: { $0.isWhitespace })
          if indTokens.contains("badge-icon") && !indTokens.contains("badge-overlay") {
            content = AnyView(
              HStack(alignment: .center, spacing: 4) {
                RecordView(screen: screen, n: anchor)
                RecordView(screen: screen, n: indicator)
              })
          } else if indTokens.contains("badge-overlay") {
            content = AnyView(
              RecordView(screen: screen, n: anchor)
                .overlay(alignment: .bottomTrailing) {
                  RecordView(screen: screen, n: indicator)
                    .offset(x: 4, y: 4)
                })
          } else {
            let isDot = indTokens.contains("badge-dot")
            content = AnyView(
              RecordView(screen: screen, n: anchor)
                .overlay(alignment: .topTrailing) {
                  RecordView(screen: screen, n: indicator)
                    .offset(x: isDot ? 2 : 6, y: isDot ? -2 : -6)
                })
          }
          break
        }
        if n.kind == .stack, classTokens.contains("carousel-viewport") {
          let isVerticalTrack = classTokens.contains("carousel-track-vertical")
          let position =
            classTokens.first(where: { $0.hasPrefix("carousel-position-") })
            .flatMap { Int($0.dropFirst("carousel-position-".count)) } ?? 0
          let visible =
            classTokens.first(where: { $0.hasPrefix("carousel-visible-") })
            .flatMap { Int($0.dropFirst("carousel-visible-".count)) } ?? 1
          let gap =
            classTokens.first(where: { $0.hasPrefix("carousel-gap-") })
            .flatMap { Double($0.dropFirst("carousel-gap-".count)) }
            .map { CGFloat($0) } ?? 0
          let preferredWidth: CGFloat? =
            if case .points(let pts) = resolved.width { pts } else { nil }
          let preferredHeight: CGFloat? =
            if case .points(let pts) = resolved.height { pts } else { nil }
          content = AnyView(
            EweCarouselViewport(
              nodes: childRecords,
              isVertical: isVerticalTrack,
              position: position,
              visible: visible,
              gap: gap,
              preferredWidth: preferredWidth,
              preferredHeight: preferredHeight,
              canPrevious: {
                findCarouselAction(
                  viewport: n, store: screen.store, roleClass: "carousel-previous") != nil
              },
              canNext: {
                findCarouselAction(
                  viewport: n, store: screen.store, roleClass: "carousel-next") != nil
              },
              onPrevious: {
                if let button = findCarouselAction(
                  viewport: n, store: screen.store, roleClass: "carousel-previous")
                {
                  screen.bridge.send(
                    .tap, node: button.id, value: button.props[.value]?.description ?? "")
                }
              },
              onNext: {
                if let button = findCarouselAction(
                  viewport: n, store: screen.store, roleClass: "carousel-next")
                {
                  screen.bridge.send(
                    .tap, node: button.id, value: button.props[.value]?.description ?? "")
                }
              }
            ) { slideNode in
              RecordView(screen: screen, n: slideNode)
            })
          break
        }
        if n.kind == .stack,
          classTokens.contains("carousel-controls-x") || classTokens.contains("carousel-controls-y")
        {
          let isVerticalControls = classTokens.contains("carousel-controls-y")
          let viewportNode = childRecords.first { child in
            let tokens = (child.props[.utilityClasses]?.description ?? "")
              .split(whereSeparator: { $0.isWhitespace })
            return tokens.contains("carousel-viewport")
          }
          let prevNode = childRecords.first { child in
            let tokens = (child.props[.utilityClasses]?.description ?? "")
              .split(whereSeparator: { $0.isWhitespace })
            return tokens.contains("carousel-arrow-left") || tokens.contains("carousel-arrow-top")
          }
          let nextNode = childRecords.first { child in
            let tokens = (child.props[.utilityClasses]?.description ?? "")
              .split(whereSeparator: { $0.isWhitespace })
            return tokens.contains("carousel-arrow-right")
              || tokens.contains("carousel-arrow-bottom")
          }
          if let viewportNode {
            if let arrowOffset = resolved.carouselArrowOffset {
              content = AnyView(
                RecordView(screen: screen, n: viewportNode)
                  .overlay(alignment: isVerticalControls ? .top : .leading) {
                    if let prevNode {
                      RecordView(screen: screen, n: prevNode)
                        .padding(isVerticalControls ? .top : .leading, arrowOffset)
                    }
                  }
                  .overlay(alignment: isVerticalControls ? .bottom : .trailing) {
                    if let nextNode {
                      RecordView(screen: screen, n: nextNode)
                        .padding(isVerticalControls ? .bottom : .trailing, arrowOffset)
                    }
                  })
            } else if isVerticalControls {
              content = AnyView(
                VStack(alignment: .center, spacing: 8) {
                  if let prevNode { RecordView(screen: screen, n: prevNode).layoutPriority(1) }
                  RecordView(screen: screen, n: viewportNode)
                  if let nextNode { RecordView(screen: screen, n: nextNode).layoutPriority(1) }
                })
            } else {
              content = AnyView(
                HStack(alignment: .center, spacing: 8) {
                  if let prevNode { RecordView(screen: screen, n: prevNode).layoutPriority(1) }
                  RecordView(screen: screen, n: viewportNode)
                  if let nextNode { RecordView(screen: screen, n: nextNode).layoutPriority(1) }
                })
            }
            break
          }
        }
        if n.kind == .stack, classTokens.contains("button-with-content"),
          let trigger = childRecords.first(where: {
            $0.kind == .button || $0.kind == .cancelButton || $0.kind == .submitButton
              || $0.kind == .destructiveButton
          })
        {
          let faces = childRecords.filter { $0 !== trigger }
          let triggerLabel = trigger.props[.a11yLabel]?.description ?? trigger.text ?? ""
          let triggerClasses = trigger.props[.utilityClasses]?.description ?? ""
          let triggerTokens = triggerClasses.split(whereSeparator: { $0.isWhitespace })
          let isDialogClose =
            triggerClasses.contains("kit-confirm-cross")
            || triggerClasses.contains("kit-dialog-close")
            || triggerClasses.contains("kit-sheet-close-button")
          let (triggerStyle, triggerPadding) = EweNodeStyle.resolvedCompactStyle(
            theme: screen.theme, node: trigger, dark: colorScheme == .dark, compact: compact,
            designStyle: designStyle)
          let isRoundClose =
            isDialogClose || triggerTokens.contains("kit-dismiss")
            || triggerStyle.buttonSymbol == "×"
          let expandTrigger =
            !isDialogClose
            && (triggerStyle.fillWidth || (triggerStyle.flexGrow ?? 0) > 0
              || triggerStyle.width == .percent(100))
          let centerTrigger =
            isDialogClose
            || triggerTokens.contains("center-face")
            || triggerTokens.contains("att-remove")
            || triggerTokens.contains("att-retry-image")
            || triggerTokens.contains("kit-calendar-trigger")
            || triggerTokens.contains("kit-calendar-arrow")
            || triggerTokens.contains("kit-carousel-button")
            || triggerTokens.contains("calendar-month-day")
            || triggerStyle.textAlign == .center
            || triggerStyle.justifyContent == .center
            || (triggerStyle.width != nil && triggerStyle.height != nil)
          let triggerWidth: CGFloat? =
            if case .points(let pts) = triggerStyle.width { pts } else { trigger.points(.width) }
          let triggerHeight: CGFloat? =
            if case .points(let pts) = triggerStyle.height { pts } else { trigger.points(.height) }
          let triggerId = trigger.props[.id]?.description ?? "ewe-node-\(trigger.id)"
          let checkId = "\(triggerId)-check"
          let hasCheckMark = faces.contains { face in
            Self.containsDescendant(id: checkId, in: face, store: screen.store)
          }
          let hasNamedDescendant =
            !isDialogClose
            && faces.contains { face in
              Self.containsNamedDescendant(in: face, store: screen.store)
            }
          let isTriggerSelected = trigger.props[.checked] == .bool(true) || hasCheckMark
          let triggerSelected: AccessibilityTraits = isTriggerSelected ? .isSelected : []
          let containerTraits: AccessibilityTraits =
            isTriggerSelected ? [.isButton, .isSelected] : .isButton
          let isTriggerDisabled = trigger.props[.enabled] == .bool(false)
          let compositeFace = Group {
            if isDialogClose, designStyle == .appleIOS {
              Image(systemName: "xmark.circle.fill")
                .symbolRenderingMode(.hierarchical)
                .font(.system(size: 24))
                .foregroundStyle(.secondary)
                .frame(width: 30, height: 30)
            } else if isDialogClose {
              Image(systemName: "xmark")
                .font(.system(size: 13, weight: .semibold))
                .foregroundStyle(.secondary)
                .frame(width: 28, height: 28)
            } else if faces.count == 1, let face = faces.first {
              RecordView(screen: screen, n: face)
            } else {
              EweColumn(nodes: faces, alignment: .leading, spacing: spacing ?? 0) { child in
                RecordView(screen: screen, n: child)
              }
            }
          }
          .padding(isDialogClose ? EdgeInsets() : triggerPadding.swiftUI)
          .frame(
            width: isDialogClose
              ? max(triggerWidth ?? 30, 30)
              : (triggerStyle.maxWidth == .percent(100) ? nil : triggerWidth),
            height: isDialogClose
              ? max(triggerHeight ?? 30, 30)
              : (triggerStyle.maxHeight == .percent(100) ? nil : triggerHeight),
            alignment: centerTrigger ? .center : .leading)
          .frame(
            maxWidth: expandTrigger ? .infinity : nil,
            alignment: centerTrigger ? .center : .leading)
          .contentShape(Rectangle())
          let triggerIdentity = "\(triggerId):\(isTriggerSelected):\(isTriggerDisabled)"
          let accessibleComposite: AnyView =
            (hasNamedDescendant && !isTriggerDisabled)
            ? AnyView(
              compositeFace
                .onTapGesture {
                  if !isTriggerDisabled {
                    screen.sendButton(trigger, draft: sheetDraft)
                  }
                }
                .modifier(
                  EweNodeStyle(
                    theme: screen.theme, node: trigger, sizeNode: !isDialogClose,
                    applyPadding: false))
                .disabled(isTriggerDisabled)
                .accessibilityElement(children: .contain)
                .accessibilityAction {
                  if !isTriggerDisabled {
                    screen.sendButton(trigger, draft: sheetDraft)
                  }
                }
                .accessibilityIdentifier(triggerId)
                .accessibilityLabel(triggerLabel)
                .accessibilityAddTraits(containerTraits)
                .accessibilityRemoveTraits(isTriggerSelected ? [] : .isSelected)
                .id(triggerIdentity))
            : AnyView(
              Button {
                screen.sendButton(trigger, draft: sheetDraft)
              } label: {
                compositeFace
              }
              .buttonStyle(.plain)
              .modifier(
                EweNodeStyle(
                  theme: screen.theme, node: trigger, sizeNode: !isDialogClose,
                  applyPadding: false))
              .disabled(isTriggerDisabled)
              .accessibilityIdentifier(triggerId)
              .accessibilityLabel(triggerLabel)
              .accessibilityAddTraits(triggerSelected)
              .accessibilityRemoveTraits(isTriggerSelected ? [] : .isSelected)
              .id(triggerIdentity))
          content =
            isRoundClose
            ? AnyView(accessibleComposite.fixedSize().layoutPriority(1))
            : accessibleComposite
          break
        }
        var flowChildren: [NodeRecord] = []
        var overlayChildren: [(NodeRecord, ResolvedStyle)] = []
        for child in childRecords {
          let childStyle = screen.effectiveStyle(
            for: child, dark: colorScheme == .dark, compact: compact)
          if childStyle.position?.isAbsoluteOverlay == true {
            overlayChildren.append((child, childStyle))
          } else {
            flowChildren.append(child)
          }
        }
        let forceVertical =
          compact
          && (resolved.layoutNarrow == .vertical || resolved.layoutBelowWide == .vertical)
        let isHorizontal =
          !forceVertical
          && (n.props[.axis] == .axis("Horizontal")
            || (n.props[.axis] == nil && resolved.layout == .horizontal))
        let hasFlexibleChild = flowChildren.contains { child in
          if child.kind == .spacer { return true }
          let childStyle = screen.effectiveStyle(
            for: child, dark: colorScheme == .dark, compact: compact)
          return childStyle.fillWidth || (childStyle.flexGrow ?? 0) > 0
        }
        let containsSegmentedControl = flowChildren.contains { $0.kind == .segmentedControl }
        if containsSegmentedControl && classTokens.contains("kit-tabs-underline-wrap") {
          flowChildren.removeAll { child in
            (child.props[.utilityClasses]?.description ?? "")
              .split(whereSeparator: { $0.isWhitespace })
              .contains("kit-tabs-underline-tail")
          }
        }
        let isTabStrip =
          isHorizontal && !containsSegmentedControl
          && (classTokens.contains(where: {
            $0.hasPrefix("kit-tabs-") || $0 == "tab-strip" || $0 == "tab-list"
          })
            || (!flowChildren.isEmpty
              && flowChildren.allSatisfy {
                let c = $0.props[.utilityClasses]?.description ?? ""
                return c.contains("kit-tabs-gallery-") || c.contains("tab-item")
              }))
        let isStaticTableRow =
          isHorizontal && classTokens.contains("static-table-row") && hasFlexibleChild
        let isWideTableRow =
          compact && isHorizontal && !isStaticTableRow
          && ((flowChildren.count >= 4 && classTokens.contains(where: { $0.contains("table") }))
            || (isTabStrip && flowChildren.count >= 4)
            || classTokens.contains("kit-dt-header")
            || classTokens.contains("kit-dt-header-row")
            || classTokens.contains("kit-dt-row")
            || classTokens.contains("kit-dp-grids-2"))
        let isWideHorizontalScrollCard =
          compact && !insideHorizontalScroll && classTokens.contains("kit-dp-cal-2")
        let isSwatchRow =
          !flowChildren.isEmpty
          && flowChildren.allSatisfy {
            ($0.props[.utilityClasses]?.description ?? "").contains("picker-tile")
          }
        let skipWrap =
          insideHorizontalScroll
          || isSwatchRow
          || isTabStrip
          || resolved.flexShrink == 0
          || resolved.width != nil
          || resolved.justifyContent == .spaceBetween
          || classTokens.contains(where: {
            $0.hasPrefix("calendar-")
              || $0.hasPrefix("kit-calendar")
              || $0.hasPrefix("kit-dt-")
              || $0.hasPrefix("kit-dp-")
              || $0.hasPrefix("picker-")
              || $0.hasPrefix("kit-tabs-")
              || $0 == "avatar-portraits"
              || $0 == "alert-frame"
              || $0 == "button-demo-joined"
              || $0 == "form-row"
              || $0 == "form-field"
              || $0 == "kit-form-field"
              || $0 == "kit-combo-search-bar"
              || $0 == "select-search-bar"
              || $0 == "sidebar-drawer-header"
              || $0 == "kit-sidebar-drawer-header"
              || $0 == "kit-sidebar-row-face"
              || $0 == "kit-slider-header-row"
              || $0.hasPrefix("carousel-controls-")
          })
        if designStyle == .appleIOS && insideMenuSurface && n.kind == .stack
          && classTokens.contains("kit-combo-face")
        {
          let checkChild = flowChildren.first { ($0.props[.id]?.description ?? "").hasSuffix("-check") }
          let iconChild = flowChildren.first { ($0.props[.id]?.description ?? "").hasSuffix("-icon") }
          let arrowChild = flowChildren.first {
            let cid = $0.props[.id]?.description ?? ""
            return cid.hasSuffix("-arrow") || cid.hasSuffix("-external")
          }
          let labelChildren = flowChildren.filter { child in
            let cid = child.props[.id]?.description ?? ""
            let ccls = child.props[.utilityClasses]?.description ?? ""
            if child === checkChild || child === iconChild || child === arrowChild { return false }
            if ccls.contains("kit-combo-fill") || cid.hasSuffix("-shortcut") { return false }
            return true
          }
          let secondaryInk =
            EweTheme.color(colorScheme == .dark ? "#98989D" : "#636366")
            ?? Color.secondary
          content = AnyView(
            HStack(alignment: .center, spacing: 8) {
              if menuHasCheckable || checkChild != nil {
                Group {
                  if let checkChild {
                    Image(systemName: "checkmark")
                      .font(.system(size: 14, weight: .semibold))
                      .accessibilityIdentifier(checkChild.props[.id]?.description ?? "ewe-node-\(checkChild.id)")
                  } else {
                    Color.clear
                  }
                }
                .frame(width: 22, height: 18, alignment: .leading)
              }
              HStack(alignment: .center, spacing: 4) {
                ForEach(labelChildren, id: \.renderIdentity) { child in
                  RecordView(screen: screen, n: child)
                }
              }
              .frame(maxWidth: .infinity, alignment: .leading)
              if let arrowChild {
                let isExternal = (arrowChild.props[.id]?.description ?? "").hasSuffix("-external")
                Image(systemName: isExternal ? "arrow.up.right" : "chevron.right")
                  .font(.system(size: 13, weight: .semibold))
                  .foregroundStyle(secondaryInk)
                  .accessibilityIdentifier(arrowChild.props[.id]?.description ?? "ewe-node-\(arrowChild.id)")
              }
              if let iconChild {
                RecordView(screen: screen, n: iconChild)
                  .frame(width: 19, height: 19, alignment: .center)
              }
            }
            .frame(maxWidth: .infinity, alignment: .leading))
          break
        }
        var stack: AnyView
        if isSwatchRow {
          if flowChildren.count >= 8 {
            stack = AnyView(
              HStack(alignment: .center, spacing: 3) {
                ForEach(flowChildren, id: \.renderIdentity) { child in
                  RecordView(screen: screen, n: child)
                    .frame(maxWidth: .infinity)
                    .aspectRatio(1, contentMode: .fit)
                }
              }
              .frame(maxWidth: .infinity))
          } else {
            stack = AnyView(
              HStack(alignment: .center, spacing: 3) {
                ForEach(flowChildren, id: \.renderIdentity) { child in
                  RecordView(screen: screen, n: child)
                    .frame(width: 21, height: 21)
                }
                Spacer(minLength: 0)
              }
              .frame(maxWidth: .infinity))
          }
        } else if !isHorizontal, flowChildren.count >= 2,
          flowChildren[0].props[.id]?.description.hasSuffix("-row-featured") == true,
          flowChildren[1].props[.id]?.description.hasSuffix("-row-last") == true
        {
          let combinedFeatured = screen.records(flowChildren[0]) + screen.records(flowChildren[1])
          let rest = Array(flowChildren.dropFirst(2))
          stack = AnyView(
            VStack(alignment: horizontalAlign, spacing: spacing) {
              HStack(alignment: .center, spacing: 3) {
                ForEach(combinedFeatured, id: \.renderIdentity) { swatch in
                  RecordView(screen: screen, n: swatch)
                    .frame(maxWidth: .infinity)
                    .aspectRatio(1, contentMode: .fit)
                }
              }
              .frame(maxWidth: .infinity)
              ForEach(rest, id: \.renderIdentity) { child in
                verticalStackChild(child, compact: compact)
              }
            })
        } else if flowChildren.isEmpty, overlayChildren.isEmpty, let icon = resolved.buttonIcon {
          let symbol = icon == "arrow.right" && compact ? "chevron.right" : icon
          stack = AnyView(
            Image(systemName: symbol)
              .font(.system(size: 14, weight: .semibold))
          )
        } else if isStaticTableRow {
          let gap = spacing ?? 0
          stack = AnyView(
            EweFlexRowLayout(spacing: gap, alignment: verticalAlign) {
              ForEach(flowChildren, id: \.renderIdentity) { child in
                let childStyle = screen.effectiveStyle(
                  for: child, dark: colorScheme == .dark, compact: compact)
                RecordView(screen: screen, n: child)
                  .layoutValue(key: EweFlexGrowKey.self, value: childStyle.flexGrow ?? 0)
              }
            }
            .frame(maxWidth: .infinity))
        } else if isHorizontal && (resolved.scrollHorizontal || (isWideTableRow && !insideHorizontalScroll)) {
          stack = AnyView(
            ScrollView(.horizontal, showsIndicators: isWideTableRow) {
              HStack(alignment: verticalAlign, spacing: spacing) {
                ForEach(flowChildren, id: \.renderIdentity) { child in
                  RecordView(screen: screen, n: child)
                }
              }
            }
            .environment(\.eweInsideHorizontalScroll, true))
        } else if isHorizontal && !skipWrap
          && (resolved.flexWrap || (compact && !hasFlexibleChild && flowChildren.count >= 2))
        {
          let gap = spacing ?? 8
          let wrapAlign: HorizontalAlignment =
            resolved.justifyContent == .center || horizontalAlign == .center
            ? .center
            : (resolved.justifyContent == .end || horizontalAlign == .trailing ? .trailing : .leading)
          stack = AnyView(
            EweWrapLayout(spacing: gap, verticalSpacing: gap, alignment: wrapAlign) {
              ForEach(flowChildren, id: \.renderIdentity) { child in
                RecordView(screen: screen, n: child)
              }
            })
        } else if isHorizontal && resolved.flexDirection == .rowReverse {
          let reversed = Array(flowChildren.reversed())
          stack = AnyView(
            HStack(alignment: verticalAlign, spacing: spacing) {
              ForEach(Array(reversed.enumerated()), id: \.element.renderIdentity) { index, child in
                RecordView(screen: screen, n: child)
                  .zIndex(Double(reversed.count - index))
              }
            })
        } else if isHorizontal && resolved.justifyContent == .spaceBetween {
          stack = AnyView(
            HStack(alignment: verticalAlign, spacing: 0) {
              ForEach(Array(flowChildren.enumerated()), id: \.element.renderIdentity) { index, child in
                if index > 0 { Spacer(minLength: 0) }
                RecordView(screen: screen, n: child)
              }
            })
        } else if isHorizontal && resolved.justifyContent == .end {
          stack = AnyView(
            HStack(alignment: verticalAlign, spacing: spacing) {
              Spacer(minLength: 0)
              ForEach(flowChildren, id: \.renderIdentity) { child in
                RecordView(screen: screen, n: child)
              }
            })
        } else if isHorizontal && resolved.justifyContent == .center {
          stack = AnyView(
            HStack(alignment: verticalAlign, spacing: spacing) {
              Spacer(minLength: 0)
              ForEach(flowChildren, id: \.renderIdentity) { child in
                RecordView(screen: screen, n: child)
              }
              Spacer(minLength: 0)
            })
        } else if isHorizontal {
          stack = AnyView(
            HStack(alignment: verticalAlign, spacing: spacing) {
              ForEach(flowChildren, id: \.renderIdentity) { child in
                RecordView(screen: screen, n: child)
              }
            })
        } else if resolved.justifyContent == .spaceBetween {
          stack = AnyView(
            VStack(alignment: horizontalAlign, spacing: 0) {
              ForEach(Array(flowChildren.enumerated()), id: \.element.renderIdentity) { index, child in
                if index > 0 { Spacer(minLength: 0) }
                verticalStackChild(child, compact: compact)
              }
            })
        } else if designStyle == .appleIOS && insideMenuSurface && !isHorizontal {
          let isSep: (NodeRecord) -> Bool = { child in
            let c = child.props[.utilityClasses]?.description ?? ""
            return c.contains("separator") || c.contains("kit-menu-rule") || c.contains("menu-separator")
          }
          let hairline =
            EweTheme.color(colorScheme == .dark ? "#38383A" : "#E5E5EA")
            ?? Color.secondary.opacity(0.3)
          stack = AnyView(
            VStack(alignment: .leading, spacing: 0) {
              ForEach(Array(flowChildren.enumerated()), id: \.element.renderIdentity) { index, child in
                if index > 0 && !isSep(child) && !isSep(flowChildren[index - 1]) {
                  Rectangle()
                    .fill(hairline)
                    .frame(height: 0.5)
                    .frame(maxWidth: .infinity)
                }
                verticalStackChild(child, compact: compact)
              }
            })
        } else {
          let column = EweColumn(
            nodes: flowChildren, alignment: horizontalAlign, spacing: spacing
          ) { child in
            verticalStackChild(child, compact: compact)
          }
          if classTokens.contains("alert-body") {
            stack = AnyView(
              column
                .frame(maxWidth: .infinity, alignment: .leading)
                .layoutPriority(1))
          } else {
            stack = AnyView(column)
          }
        }
        if isWideHorizontalScrollCard {
          stack = AnyView(
            ScrollView(.horizontal, showsIndicators: true) {
              stack
            }
            .environment(\.eweInsideHorizontalScroll, true))
        }
        for (overlayNode, overlayStyle) in overlayChildren {
          stack = applyAbsoluteOverlay(overlayNode, style: overlayStyle, to: stack)
        }
        let interactiveStack: AnyView
        if n.kind == .stack, n.actions[.tap] != nil {
          interactiveStack = AnyView(
            stack
              .contentShape(Rectangle())
              .onTapGesture {
                guard n.props[.enabled] != .bool(false) else { return }
                screen.bridge.send(.tap, node: n.id, value: n.props[.value]?.description ?? "")
              })
        } else {
          interactiveStack = stack
        }
        if case .text = n.props[.id], n.kind == .stack {
          content = AnyView(EweForm { interactiveStack })
        } else {
          content = interactiveStack
        }
      case .toolbar:
        let isVertical =
          n.props[.axis] == .axis("Vertical")
          || (n.props[.axis] == nil && resolved.layout == .vertical)
        let toolbarGap = spacing ?? 8
        if isVertical {
          content = AnyView(
            VStack(alignment: horizontalAlign, spacing: toolbarGap) {
              screen.children(n)
            })
        } else if resolved.scrollHorizontal {
          content = AnyView(
            ScrollView(.horizontal, showsIndicators: false) {
              HStack(alignment: verticalAlign, spacing: toolbarGap) {
                screen.children(n)
              }
            }
            .environment(\.eweInsideHorizontalScroll, true))
        } else if resolved.flexWrap || compact {
          content = AnyView(
            EweWrapLayout(spacing: toolbarGap, verticalSpacing: toolbarGap) {
              screen.children(n)
            })
        } else {
          content = AnyView(
            HStack(alignment: verticalAlign, spacing: toolbarGap) {
              screen.children(n)
            })
        }
      case .overlay: content = AnyView(ZStack(alignment: .bottom) { screen.children(n) })
      case .modal:
        content = AnyView(EweModal(screen: screen, node: n) { screen.children(n) })
      case .bottomSheet:
        content = AnyView(EweBottomSheet {
          EweSheetChildren(nodes: screen.records(n)) { RecordView(screen: screen, n: $0) }
        })
      case .scroll:
        let scrollKey = EweScrollPositionStore.storageKey(
          scrollId: n.props[.id]?.description,
          navigationScope: navigationScope
        )
        let scrollTokens = classes.split(whereSeparator: { $0.isWhitespace })
        let bothAxes = scrollTokens.contains("scrollbar-both")
        let horizontalScroll =
          n.props[.axis] == .axis("Horizontal") || resolved.scrollHorizontal
        if bothAxes {
          content = AnyView(
            ScrollView([.horizontal, .vertical]) {
              VStack(alignment: .leading, spacing: 0) { screen.children(n) }
                #if os(iOS)
                  .background(
                    EweScrollOffsetPersistence(key: scrollKey, store: screen.store.scrollPositions)
                  )
                #endif
            }
              .environment(\.eweInsideHorizontalScroll, true))
        } else if horizontalScroll {
          let strip = ScrollView(.horizontal, showsIndicators: false) {
            HStack(alignment: .center, spacing: 0) { screen.children(n) }
              .frame(minWidth: 0, alignment: .leading)
              #if os(iOS)
                .background(
                  EweScrollOffsetPersistence(key: scrollKey, store: screen.store.scrollPositions)
                )
              #endif
          }
          .frame(maxWidth: .infinity, alignment: .leading)
          .clipped()
          .environment(\.eweInsideHorizontalScroll, true)
          if #available(iOS 17.0, macOS 14.0, *) {
            content = AnyView(strip.defaultScrollAnchor(.leading))
          } else {
            content = AnyView(strip)
          }
        } else {
          content = AnyView(
            ScrollView {
              VStack(alignment: .leading, spacing: 0) { screen.children(n) }
                #if os(iOS)
                  .background(
                    EweScrollOffsetPersistence(key: scrollKey, store: screen.store.scrollPositions)
                  )
                #endif
            })
        }
      case .list:
        content = AnyView(
          ScrollView {
            LazyVStack(alignment: horizontalAlign, spacing: spacing) {
              screen.children(n)
            }
          })
      case .text:
        let tokens = classes.split(whereSeparator: { $0.isWhitespace })
        if tokens.contains("badge-dot") {
          content = AnyView(Color.clear)
        } else if tokens.contains("editor-diff-code") || tokens.contains("diff-line") {
          content = AnyView(EweCodeLineView(text: n.text ?? ""))
        } else if (compact && tokens.contains("explorer-card-description"))
          || tokens.contains("co-mask")
          || tokens.contains("att-line")
        {
          content = AnyView(Text(n.text ?? "").lineLimit(1).truncationMode(.tail))
        } else if tokens.contains("accordion-heading")
          || tokens.contains("att-caption")
          || tokens.contains("att-heading")
        {
          content = AnyView(Text(n.text ?? "").fixedSize(horizontal: false, vertical: true).layoutPriority(1))
        } else {
          content = AnyView(Text(n.text ?? ""))
        }
      case .sheetTitle: content = AnyView(EweSheetTitle(node: n))
      case .navigationTitle: content = AnyView(EweNavigationTitle(node: n))
      case .listFooter: content = AnyView(EweListFooter(node: n))
      case .drawingSurface:
        if case .drawing(let spec) = n.props[.drawing] {
          let label = n.props[.a11yLabel]?.description ?? ""
          let surfaceTokens = classes.split(whereSeparator: { $0.isWhitespace })
          if surfaceTokens.contains("color-sheet-wheel") {
            let wheel = EweColorWheelCanvas(
              valueText: n.props[.value]?.description,
              onSelect: { payload in screen.bridge.send(.change, node: n.id, value: payload) })
            content = label.isEmpty ? AnyView(wheel) : AnyView(wheel.accessibilityLabel(label))
          } else {
            let readings = Self.collectChartReadings(store: screen.store, canvasNode: n)
            let canvas = EweDrawingCanvas(
              drawing: spec,
              tintColor: resolved.drawingColor,
              style: resolved,
              classes: Set(surfaceTokens.map(String.init)),
              readings: readings)
            content = label.isEmpty ? AnyView(canvas) : AnyView(canvas.accessibilityLabel(label))
          }
        } else {
          #if os(iOS)
            content = AnyView(EweDrawingSurface(name: n.props[.id]?.description ?? String(n.id),
              graphics: { try screen.store.graphics() },
              report: { screen.store.onError?("Graphics", $0.localizedDescription) }))
          #else
            content = AnyView(EmptyView())
          #endif
        }
      case .image:
        let imageTokens = classes.split(whereSeparator: { $0.isWhitespace })
        let isSpinner = imageTokens.contains("spinner-ring")
        if isSpinner {
          let label = n.props[.a11yLabel]?.description ?? ""
          let spinner = ProgressView()
            .progressViewStyle(.circular)
            .scaleEffect(0.85)
            .tint(resolved.color ?? Color.primary)
          content = label.isEmpty ? AnyView(spinner) : AnyView(spinner.accessibilityLabel(label))
        } else if case .drawing(let spec) = n.props[.drawing] {
          let label = n.props[.a11yLabel]?.description ?? ""
          let base = EweDrawingCanvas(drawing: spec, tintColor: resolved.drawingColor)
          let labeled = label.isEmpty ? AnyView(base) : AnyView(base.accessibilityLabel(label))
          content = isSpinner ? AnyView(labeled.modifier(EweSpinnerRotation())) : labeled
        } else if case .text(let source) = n.props[.source] {
          let label = n.props[.a11yLabel]?.description ?? ""
          let fillContent =
            resolved.objectFitCover || imageTokens.contains("avatar")
            || imageTokens.contains("att-cover")
          let rawImage: AnyView
          if Self.isSdkArtworkSource(source) {
            rawImage = AnyView(EweSdkArtworkView())
          } else if source.lowercased().hasSuffix("/play.svg")
            && (n.props[.id]?.description.contains("overlay") == true)
          {
            rawImage = AnyView(
              ZStack {
                Circle()
                  .fill(Color.black.opacity(0.58))
                  .frame(width: 28, height: 28)
                Image(systemName: "play.fill")
                  .font(.system(size: 12, weight: .semibold))
                  .foregroundStyle(Color.white)
                  .offset(x: 1)
              }
            )
          } else if let symbol = Self.sfSymbolName(for: source) {
            let icon = Image(systemName: symbol).resizable()
            rawImage = AnyView(
              fillContent ? AnyView(icon.scaledToFill()) : AnyView(icon.scaledToFit())
            )
          } else if let localImage = Self.bundledExplorerMediaImage(for: source) {
            let photo = localImage.resizable()
            rawImage = AnyView(
              fillContent ? AnyView(photo.scaledToFill()) : AnyView(photo.scaledToFit())
            )
          } else if let url = Self.resolvedImageURL(for: source, baseURL: serverBaseURL) {
            rawImage = AnyView(
              AsyncImage(url: url) { image in
                if fillContent {
                  image.resizable().scaledToFill()
                } else {
                  image.resizable().scaledToFit()
                }
              } placeholder: {
                Color.clear
              }
            )
          } else {
            rawImage = AnyView(
              Image(systemName: "square.grid.2x2")
                .resizable()
                .scaledToFit()
            )
          }
          let baseImage: AnyView
          if !label.isEmpty {
            baseImage = AnyView(rawImage.accessibilityLabel(label))
          } else if n.props[.id] != nil {
            baseImage = AnyView(rawImage.accessibilityHidden(false).accessibilityAddTraits(.isImage))
          } else {
            baseImage = rawImage
          }
          content =
            isSpinner ? AnyView(baseImage.modifier(EweSpinnerRotation())) : baseImage
        } else {
          content = AnyView(EmptyView())
        }
      case .button:
        let childRecords = screen.records(n)
        let selectedTraits: AccessibilityTraits =
          n.props[.checked] == .bool(true) ? .isSelected : []
        let (btnStyle, btnPadding) = EweNodeStyle.resolvedCompactStyle(
          theme: screen.theme, node: n, dark: colorScheme == .dark, compact: compact,
          designStyle: designStyle)
        let expandButton =
          btnStyle.fillWidth || (btnStyle.flexGrow ?? 0) > 0 || btnStyle.width == .percent(100)
        let compactIconSymbol: String? =
          btnStyle.buttonSymbol == "×"
          ? "xmark"
          : (btnStyle.buttonSymbol == "☾" ? "moon" : nil)
        let buttonText: String
        if let symbol = btnStyle.buttonSymbol {
          buttonText = symbol
        } else if let text = n.text, !text.isEmpty {
          buttonText = text
        } else {
          buttonText = ""
        }
        if !childRecords.isEmpty {
          let isHorizontal =
            n.props[.axis] == .axis("Horizontal")
            || (n.props[.axis] == nil && resolved.layout == .horizontal)
          let hasNamedChild = childRecords.contains {
            Self.containsNamedDescendant(in: $0, store: screen.store)
          }
          let isButtonDisabled = n.props[.enabled] == .bool(false)
          let buttonFace = Group {
            if isHorizontal {
              HStack(alignment: verticalAlign, spacing: spacing ?? 10) {
                screen.children(n)
              }
            } else {
              VStack(alignment: horizontalAlign, spacing: spacing ?? 4) {
                screen.children(n)
              }
            }
          }
          .padding(btnPadding.swiftUI)
          .frame(maxWidth: expandButton ? .infinity : nil, alignment: .leading)
          .contentShape(Rectangle())
          if hasNamedChild && !isButtonDisabled {
            let containerTraits: AccessibilityTraits =
              n.props[.checked] == .bool(true) ? [.isButton, .isSelected] : .isButton
            content = AnyView(
              buttonFace
                .onTapGesture {
                  if !isButtonDisabled {
                    screen.sendButton(n, draft: sheetDraft)
                  }
                }
                .accessibilityElement(children: .contain)
                .accessibilityAction {
                  if !isButtonDisabled {
                    screen.sendButton(n, draft: sheetDraft)
                  }
                }
                .accessibilityAddTraits(containerTraits)
            )
          } else {
            content = AnyView(
              Button {
                screen.sendButton(n, draft: sheetDraft)
              } label: {
                buttonFace
              }
              .buttonStyle(.plain)
              .accessibilityAddTraits(selectedTraits)
            )
          }
        } else if let icon = (resolved.buttonStyle == "icon" ? resolved.buttonIcon : nil)
          ?? compactIconSymbol
        {
          let isDialogClose =
            classes.contains("kit-confirm-cross") || classes.contains("kit-dialog-close")
            || classes.contains("kit-sheet-close-button")
          let isRoundClose =
            icon == "xmark"
            || classes.split(whereSeparator: { $0.isWhitespace }).contains("kit-dismiss")
            || btnStyle.buttonSymbol == "×"
          let iconButton = Button {
            screen.sendButton(n, draft: sheetDraft)
          } label: {
            if icon == "xmark", isDialogClose, designStyle == .appleIOS {
              Image(systemName: "xmark.circle.fill")
                .symbolRenderingMode(.hierarchical)
                .font(.system(size: 24))
                .foregroundStyle(.secondary)
                .frame(width: 30, height: 30)
                .contentShape(Circle())
                .clipShape(Circle())
            } else if icon == "xmark" {
              Image(systemName: "xmark")
                .font(.system(size: 13, weight: .semibold))
                .foregroundStyle(.secondary)
                .frame(width: 28, height: 28)
                .contentShape(Circle())
                .clipShape(Circle())
            } else {
              Image(systemName: icon)
                .font(.system(size: 16, weight: .semibold))
                .padding(btnPadding.swiftUI)
                .frame(minWidth: 28, minHeight: 28)
                .contentShape(Rectangle())
            }
          }
          .buttonStyle(.plain)
          .accessibilityLabel(n.props[.a11yLabel]?.description ?? n.text ?? "Close")
          .accessibilityAddTraits(selectedTraits)
          content = isRoundClose ? AnyView(iconButton.clipShape(Circle())) : AnyView(iconButton)
        } else if resolved.buttonStyle == "field" {
          content = AnyView(
            Button {
              screen.sendButton(n, draft: sheetDraft)
            } label: {
              HStack(spacing: 8) {
                Text(buttonText)
                  .lineLimit(1)
                Spacer(minLength: 8)
                if let icon = resolved.buttonIcon {
                  Image(systemName: icon)
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(.secondary)
                }
              }
              .padding(btnPadding.swiftUI)
              .frame(maxWidth: .infinity, alignment: .leading)
              .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityAddTraits(selectedTraits)
          )
        } else if classes.split(whereSeparator: { $0.isWhitespace }).contains(where: {
          $0 == "select-trigger" || $0 == "kit-select-trigger"
            || $0 == "kit-combo-trigger" || $0 == "explorer-category-trigger"
        }) {
          content = AnyView(
            Button {
              screen.sendButton(n, draft: sheetDraft)
            } label: {
              HStack(spacing: 5) {
                Text(buttonText)
                  .lineLimit(1)
                  .fixedSize(horizontal: true, vertical: false)
                Image(systemName: "chevron.up.chevron.down")
                  .font(.system(size: 11, weight: .semibold))
                  .foregroundStyle(.secondary)
              }
              .padding(btnPadding.swiftUI)
              .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityAddTraits(selectedTraits)
          )
        } else if btnStyle.menuCheckedSymbol != nil {
          let isChecked = n.props[.checked] == .bool(true)
          content = AnyView(
            Button {
              screen.sendButton(n, draft: sheetDraft)
            } label: {
              HStack(spacing: 8) {
                Text(buttonText)
                  .lineLimit(1)
                  .fixedSize(horizontal: !expandButton, vertical: false)
                if expandButton { Spacer(minLength: 8) }
                if isChecked {
                  Image(systemName: "checkmark")
                    .font(.system(size: 12, weight: .semibold))
                    .foregroundStyle(Color.accentColor)
                }
              }
              .padding(btnPadding.swiftUI)
              .frame(maxWidth: expandButton ? .infinity : nil, alignment: .leading)
              .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityAddTraits(selectedTraits)
          )
        } else if btnStyle.background != nil || btnStyle.borderColor != nil {
          let label: AnyView
          if buttonText.isEmpty {
            label = AnyView(
              Color.clear
                .padding(btnPadding.swiftUI)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .contentShape(Rectangle()))
          } else {
            label = AnyView(
              Text(buttonText)
                .lineLimit(1)
                .fixedSize(horizontal: !expandButton, vertical: false)
                .padding(btnPadding.swiftUI)
                .frame(maxWidth: expandButton ? .infinity : nil)
                .contentShape(Rectangle()))
          }
          content = AnyView(
            Button {
              screen.sendButton(n, draft: sheetDraft)
            } label: {
              label
            }
            .buttonStyle(.plain)
            .accessibilityAddTraits(selectedTraits)
          )
        } else {
          let buttonTokens = classes.split(whereSeparator: { $0.isWhitespace })
          let isPlainMenuRow =
            designStyle == .appleIOS
            && (buttonTokens.contains("menu-item") || buttonTokens.contains("kit-menu-row"))
            && !buttonTokens.contains("kit-combo-row")
          let usePlainStyle =
            isPlainMenuRow
            || buttonTokens.contains("breadcrumb-route")
            || buttonTokens.contains("external-link")
            || btnStyle.keepButtonPalette
            || btnStyle.backgroundIsTransparent
          let plainButton = Button {
            screen.sendButton(n, draft: sheetDraft)
          } label: {
            if isPlainMenuRow {
              HStack(alignment: .center, spacing: 8) {
                if menuHasCheckable {
                  Group {
                    if n.props[.checked] == .bool(true) {
                      Image(systemName: "checkmark")
                        .font(.system(size: 14, weight: .semibold))
                    } else {
                      Color.clear
                    }
                  }
                  .frame(width: 22, height: 18, alignment: .leading)
                }
                Text(buttonText)
                  .lineLimit(1)
                  .frame(maxWidth: .infinity, alignment: .leading)
              }
              .padding(btnPadding.swiftUI)
              .frame(maxWidth: .infinity, alignment: .leading)
              .contentShape(Rectangle())
            } else {
              Text(buttonText)
                .lineLimit(1)
                .fixedSize(horizontal: !expandButton, vertical: false)
                .padding(btnPadding.swiftUI)
                .contentShape(Rectangle())
            }
          }
          .accessibilityAddTraits(selectedTraits)
          content = usePlainStyle ? AnyView(plainButton.buttonStyle(.plain)) : AnyView(plainButton)
        }
      case .submitButton:
        let expand = resolved.fillWidth || (resolved.flexGrow ?? 0) > 0
        content = AnyView(
          EweSubmitButton(node: n, expandWidth: expand) { screen.sendButton(n, draft: sheetDraft) })
      case .cancelButton:
        let cancelTokens = classes.split(whereSeparator: { $0.isWhitespace })
        let isCloseIcon =
          cancelTokens.contains("kit-confirm-cross")
          || cancelTokens.contains("kit-dialog-close")
          || cancelTokens.contains("kit-sheet-close-button")
          || cancelTokens.contains("kit-dismiss")
          || resolved.buttonSymbol == "×"
        if isCloseIcon {
          content = AnyView(
            Button {
              screen.sendButton(n, draft: sheetDraft)
            } label: {
              if designStyle == .appleIOS {
                Image(systemName: "xmark.circle.fill")
                  .symbolRenderingMode(.hierarchical)
                  .font(.system(size: 24))
                  .foregroundStyle(.secondary)
                  .frame(width: 30, height: 30)
                  .contentShape(Circle())
                  .clipShape(Circle())
              } else {
                Image(systemName: "xmark")
                  .font(.system(size: 13, weight: .semibold))
                  .foregroundStyle(.secondary)
                  .frame(width: 28, height: 28)
                  .contentShape(Circle())
                  .clipShape(Circle())
              }
            }
            .buttonStyle(.plain)
            .clipShape(Circle())
            .accessibilityLabel(n.props[.a11yLabel]?.description ?? n.text ?? "Close"))
        } else {
          let expand = resolved.fillWidth || (resolved.flexGrow ?? 0) > 0
          content = AnyView(
            EweCancelButton(node: n, expandWidth: expand) {
              screen.sendButton(n, draft: sheetDraft)
            })
        }
      case .destructiveButton:
        let expand = resolved.fillWidth || (resolved.flexGrow ?? 0) > 0
        content = AnyView(
          EweDestructiveButton(node: n, expandWidth: expand) {
            screen.sendButton(n, draft: sheetDraft)
          })
      case .toolbarButton:
        if n.props[.id]?.description == "panel-back" {
          content = AnyView(EmptyView())
        } else {
          content = AnyView(EweToolbarButton(node: n) { screen.sendButton(n, draft: sheetDraft) })
        }
      case .checkmarkButton:
        content = AnyView(EweCheckmarkButton(node: n, checked: n.props[.checked] == .bool(true)) {
          screen.sendButton(n, draft: sheetDraft)
        })
      case .textInput, .searchInput:
        let inputTokens = classes.split(whereSeparator: { $0.isWhitespace })
        let isEmbeddedSearch =
          inputTokens.contains("kit-combo-search") || inputTokens.contains("select-search-input")
          || inputTokens.contains("kit-sheet-search")
        let nodeId = n.props[.id]?.description ?? ""
        let overlayInputIds: Set<String> = [
          "dialog-form-input", "dialog-draft", "dialog-birth", "dialog-share-note",
          "sheet-focus-input",
        ]
        let isEmbeddedModalInput =
          inputTokens.contains("kit-sheet-input")
          || inputTokens.contains("kit-dialog-input")
          || inputTokens.contains("picker-hex")
          || overlayInputIds.contains(nodeId)
        let isReadOnly = inputTokens.contains("input-read-only")
        let isMasked =
          inputTokens.contains("input-masked") || inputTokens.contains("input-password")
        #if os(iOS)
          if n.kind == .searchInput {
            if isEmbeddedSearch {
              content = AnyView(EweEmbeddedTextField(node: n, bridge: screen.bridge))
            } else {
              content = AnyView(EweSearchField(node: n, bridge: screen.bridge)
                .padding(.horizontal, -8))
            }
            break
          }
          if !isReadOnly && !isMasked && (isEmbeddedSearch || isEmbeddedModalInput) {
            content = AnyView(
              EweEmbeddedTextField(node: n, bridge: screen.bridge, store: screen.store))
            break
          }
        #endif
        let text = Binding<String>(
          get: { sheetDraft?.value(for: n) ?? input },
          set: { value in
            guard !isReadOnly else { return }
            if let sheetDraft { sheetDraft.set(value, for: n) } else { input = value }
            screen.bridge.send(.change, node: n.id, value: value)
          })
        let placeholderText = n.props[.placeholder]?.description ?? ""
        let rawField: AnyView =
          isMasked
          ? AnyView(
            SecureField(placeholderText, text: text)
              .onSubmit { screen.bridge.send(.submit, node: n.id, value: text.wrappedValue) })
          : AnyView(
            TextField(placeholderText, text: text)
              .onSubmit { screen.bridge.send(.submit, node: n.id, value: text.wrappedValue) })
        let field = rawField
          .contentShape(Rectangle())
          .disabled(isReadOnly)
          .onAppear { input = n.props[.value]?.description ?? "" }
          .onChange(of: n.props[.value]) { _, updated in
            if let sheetDraft {
              sheetDraft.set(nil, for: n)
            } else {
              let next = updated?.description ?? ""
              if next != input { input = next }
            }
          }
        let isPickerHex = inputTokens.contains("picker-hex")
        let wantsFocus = inputTokens.contains("focus-on-update") && !isEmbeddedSearch
        let focusedField = field.modifier(EweFocusOnUpdate(active: wantsFocus && !isReadOnly))
        let hasStyledBorder = resolved.borderColor != nil || resolved.background != nil
        content =
          (sheetDraft == nil || isPickerHex || hasStyledBorder)
          ? AnyView(focusedField)
          : AnyView(focusedField.textFieldStyle(.roundedBorder))
      case .toggle:
        let hideLabel = classes.split(whereSeparator: { $0.isWhitespace }).contains("switch-bare")
        let labelText = n.text ?? n.props[.a11yLabel]?.description ?? ""
        let isOnBinding = Binding(
          get: { n.props[.checked] == .bool(true) },
          set: { screen.bridge.send(.change, node: n.id, checked: $0) })
        if designStyle == .gpuiKit {
          content = AnyView(
            EweGpuiSwitch(label: hideLabel ? nil : labelText, isOn: isOnBinding))
        } else {
          let toggle = Toggle(labelText, isOn: isOnBinding)
          #if os(iOS)
            let tinted = toggle.tint(Color(uiColor: .systemGreen))
          #else
            let tinted = toggle.tint(Color.green)
          #endif
          content = hideLabel ? AnyView(tinted.labelsHidden()) : AnyView(tinted)
        }
      case .checkbox:
        content = AnyView(
          EweCheckbox(node: n) { checked in
            screen.bridge.send(.change, node: n.id, checked: checked)
          })
      case .radio:
        let hasImage = screen.records(n).contains { $0.kind == .image }
        content = AnyView(
          EweRadio(node: n, hasImageChild: hasImage, children: { screen.children(n) }) {
            let value = n.props[.value]?.description ?? ""
            if n.actions[.tap] != nil {
              screen.bridge.send(.tap, node: n.id, value: value, checked: true)
            } else {
              screen.bridge.send(.change, node: n.id, value: value, checked: true)
            }
          })
      case .toggleButton:
        content = AnyView(
          EweToggleButton(node: n, children: { screen.children(n) }) { next in
            if n.actions[.change] != nil {
              screen.bridge.send(.change, node: n.id, checked: next)
            } else {
              screen.bridge.send(.tap, node: n.id, value: String(next), checked: next)
            }
          })
      case .textarea:
        content = AnyView(EweTextarea(node: n, bridge: screen.bridge))
      case .slider:
        let sliderTokens = classes.split(whereSeparator: { $0.isWhitespace })
        if sliderTokens.contains(where: { $0.hasPrefix("layout-splitter-") }) {
          if sliderTokens.contains("layout-splitter-hidden") {
            content = AnyView(EmptyView())
          } else if sliderTokens.contains("layout-splitter-vertical") {
            content = AnyView(
              Color.secondary.opacity(0.28)
                .frame(maxWidth: .infinity)
                .frame(height: 1))
          } else {
            content = AnyView(
              Color.secondary.opacity(0.28)
                .frame(width: 1)
                .frame(maxHeight: .infinity))
          }
        } else {
          content = AnyView(
            EweSlider(node: n) { value in
              screen.bridge.send(.change, node: n.id, value: value)
            })
        }
      case .select:
        content = AnyView(
          EweSelect(
            node: n,
            optionNodes: screen.records(n),
            spacing: spacing,
            alignment: horizontalAlign,
            onSelect: { value in screen.bridge.send(.change, node: n.id, value: value) }
          ) {
            screen.children(n)
          })
      case .combobox:
        content = AnyView(
          EweCombobox(
            node: n,
            hasChildren: !screen.records(n).isEmpty,
            spacing: spacing,
            alignment: horizontalAlign,
            bridge: screen.bridge
          ) {
            screen.children(n)
          })
      case .command:
        let isHorizontal =
          n.props[.axis] == .axis("Horizontal")
          || (n.props[.axis] == nil && resolved.layout == .horizontal)
        if isHorizontal {
          content = AnyView(
            HStack(alignment: verticalAlign, spacing: spacing) {
              screen.children(n)
            }
            .accessibilityValue(n.props[.value]?.description ?? ""))
        } else {
          content = AnyView(
            VStack(alignment: horizontalAlign, spacing: spacing) {
              screen.children(n)
            }
            .accessibilityValue(n.props[.value]?.description ?? ""))
        }
      case .rangeSlider:
        content = AnyView(
          EweRangeSlider(node: n, endpoints: screen.records(n)) { endpointId, value in
            screen.bridge.send(.change, node: endpointId, value: value)
          })
      case .spacer: content = AnyView(Spacer())
      default:
        content = AnyView(
          Color.clear.frame(width: 0, height: 0).accessibilityElement(children: .ignore)
            .accessibilityLabel("Unsupported content"))
      }
      let baseStyled = content.modifier(
        EweNodeStyle(
          theme: screen.theme, node: n, sizeNode: !isGrowSpacer && !isCarouselViewport,
          applyPadding: n.kind != .button))
        .disabled(n.props[.enabled] == .bool(false))
      let styledBase: AnyView =
        if n.kind == .button
          && classes.split(whereSeparator: { $0.isWhitespace }).contains("context-trigger")
        {
          AnyView(
            baseStyled.simultaneousGesture(
              LongPressGesture(minimumDuration: 0.4).onEnded { _ in
                let rawValue = n.props[.value]?.description ?? ""
                screen.bridge.send(.tap, node: n.id, value: "context:\(rawValue)")
              }))
        } else {
          AnyView(baseStyled)
        }
      let isFormFullRow =
        n.kind == .stack
        && classes.split(whereSeparator: { $0.isWhitespace }).contains("form-row-full")
      let isAnonymousStack =
        isFormFullRow
        || n.kind == .modal
        || (n.kind == .stack && n.props[.id] == nil && n.props[.a11yLabel] == nil
          && n.actions[.tap] == nil)
      let styled: AnyView
      if isAnonymousStack {
        styled = AnyView(styledBase)
      } else {
        let identified: AnyView
        switch n.kind {
        case .list, .stack, .overlay, .scroll, .bottomSheet, .toolbar, .select, .combobox, .command,
          .rangeSlider, .segmentedControl:
          if n.kind == .stack && n.props[.id] != nil && screen.records(n).count == 1 {
            identified = AnyView(
              ZStack(alignment: .topLeading) {
                Color.clear
                  .frame(width: 1, height: 1)
                  .allowsHitTesting(false)
                  .accessibilityElement(children: .ignore)
                styledBase
              }
              .accessibilityElement(children: .contain))
          } else {
            identified = AnyView(styledBase.accessibilityElement(children: .contain))
          }
        default:
          identified = AnyView(styledBase)
        }
        styled = AnyView(
          identified
            .disabled(n.props[.enabled] == .bool(false))
            .accessibilityIdentifier(n.props[.id]?.description ?? "ewe-node-\(n.id)"))
      }
      let accessible: AnyView
      if case .text(let label) = n.props[.a11yLabel] {
        let preservesVisibleText: String? = {
          guard let visibleText = n.text, !visibleText.isEmpty, visibleText != label else {
            return nil
          }
          switch n.kind {
          case .button, .text:
            return visibleText
          default:
            return nil
          }
        }()
        let withVisibleValue: AnyView =
          if let visibleText = preservesVisibleText {
            AnyView(styled.accessibilityValue(visibleText))
          } else {
            AnyView(styled)
          }
        #if os(iOS)
          if n.kind == .button {
            accessible = AnyView(withVisibleValue.modifier(CommandLabel(label: label)))
          } else {
            accessible = AnyView(withVisibleValue.accessibilityLabel(label))
          }
        #else
          accessible = AnyView(withVisibleValue.accessibilityLabel(label))
        #endif
      } else {
        accessible = AnyView(styled)
      }
      return Group {
        if n.props[.hidden] != .bool(true) { screen.store.behaviours.apply(accessible, to: n) }
      }
    }

    @ViewBuilder
    private func verticalStackChild(_ child: NodeRecord, compact: Bool) -> some View {
      let childStyle = screen.effectiveStyle(
        for: child, dark: colorScheme == .dark, compact: compact)
      switch childStyle.alignSelf {
      case .start:
        RecordView(screen: screen, n: child)
          .frame(maxWidth: .infinity, alignment: .leading)
      case .center:
        RecordView(screen: screen, n: child)
          .frame(maxWidth: .infinity, alignment: .center)
      case .end:
        RecordView(screen: screen, n: child)
          .frame(maxWidth: .infinity, alignment: .trailing)
      case .stretch:
        RecordView(screen: screen, n: child)
          .frame(maxWidth: .infinity, alignment: .leading)
      case nil:
        RecordView(screen: screen, n: child)
      }
    }

    private func applyAbsoluteOverlay(
      _ child: NodeRecord, style: ResolvedStyle, to base: AnyView
    ) -> AnyView {
      guard let position = style.position else { return base }
      switch position {
      case .absoluteFill:
        return AnyView(
          base.overlay(alignment: .center) {
            RecordView(screen: screen, n: child)
              .frame(maxWidth: .infinity, maxHeight: .infinity)
          })
      case .absoluteBottom:
        if case .percent(let pct) = style.width {
          return AnyView(
            base.overlay(alignment: .bottomLeading) {
              GeometryReader { proxy in
                RecordView(screen: screen, n: child)
                  .frame(width: max(0, proxy.size.width * pct / 100), alignment: .leading)
                  .frame(maxHeight: .infinity, alignment: .bottom)
              }
              .offset(x: style.left ?? 0, y: -(style.bottom ?? 0))
            })
        }
        let align: Alignment =
          (style.left != nil) ? .bottomLeading : ((style.right != nil) ? .bottomTrailing : .bottom)
        return AnyView(
          base.overlay(alignment: align) {
            RecordView(screen: screen, n: child)
              .offset(
                x: (style.left ?? 0) - (style.right ?? 0),
                y: -(style.bottom ?? 0))
          })
      case .absoluteEnd:
        let childClasses = child.props[.utilityClasses]?.description ?? ""
        let isRemoveAnchor = childClasses.split(whereSeparator: { $0.isWhitespace }).contains("att-remove-anchor")
        return AnyView(
          base.overlay(alignment: .topTrailing) {
            RecordView(screen: screen, n: child)
              .offset(x: isRemoveAnchor ? 6 : -(style.right ?? 0), y: style.top ?? 0)
          })
      case .absoluteStart, .absoluteTopStart:
        return AnyView(
          base.overlay(alignment: .topLeading) {
            RecordView(screen: screen, n: child)
              .offset(x: style.left ?? 0, y: style.top ?? 0)
          })
      case .absoluteBottomEnd:
        return AnyView(
          base.overlay(alignment: .bottomTrailing) {
            RecordView(screen: screen, n: child)
              .offset(x: -(style.right ?? 0), y: -(style.bottom ?? 0))
          })
      case .toast:
        return base
      }
    }

    private static func isSdkArtworkSource(_ source: String) -> Bool {
      let lower = source.lowercased()
      return lower == "sdk.svg" || lower.hasSuffix("/sdk.svg")
    }

    private static func bundledExplorerMediaImage(for source: String) -> Image? {
      let prefix = "/explorer-media/"
      guard source.hasPrefix(prefix) else { return nil }
      let relative = String(source.dropFirst(prefix.count))
      guard !relative.isEmpty, !relative.lowercased().hasSuffix(".svg") else { return nil }
      guard
        let url = Bundle.main.resourceURL?
          .appendingPathComponent("EweResources", isDirectory: true)
          .appendingPathComponent("explorer-media", isDirectory: true)
          .appendingPathComponent(relative)
      else { return nil }
      #if canImport(UIKit)
        guard let image = UIImage(contentsOfFile: url.path) else { return nil }
        return Image(uiImage: image)
      #elseif canImport(AppKit)
        guard let image = NSImage(contentsOfFile: url.path) else { return nil }
        return Image(nsImage: image)
      #else
        return nil
      #endif
    }

    private static func resolvedImageURL(for source: String, baseURL: URL?) -> URL? {
      if let url = URL(string: source),
        let scheme = url.scheme?.lowercased(), ["http", "https"].contains(scheme)
      {
        return url
      }
      if source.hasPrefix("/"), let baseURL,
        let resolved = URL(string: source, relativeTo: baseURL)?.absoluteURL
      {
        return resolved
      }
      return nil
    }

    private static func collectChartReadings(store: NodeStore, canvasNode: NodeRecord) -> [String: String] {
      var scope = canvasNode.parent.flatMap { store.record($0) }
      var depth = 0
      while let current = scope, depth < 8 {
        let cls = current.props[.utilityClasses]?.description ?? ""
        if cls.contains("explorer-chart-case") { break }
        let hasReadings = current.children.contains { cid in
          (store.record(cid)?.props[.utilityClasses]?.description ?? "").contains("chart-readings")
        }
        if hasReadings { break }
        scope = current.parent.flatMap { store.record($0) }
        depth += 1
      }
      guard let root = scope else { return [:] }
      var out: [String: String] = [:]
      func walk(_ node: NodeRecord) {
        if node.id != canvasNode.id && node.children.isEmpty {
          if let id = node.props[.id]?.description, !id.isEmpty,
             let text = node.text?.trimmingCharacters(in: .whitespacesAndNewlines), !text.isEmpty {
            out[id] = text
          }
        }
        for cid in node.children {
          if let child = store.record(cid) { walk(child) }
        }
      }
      walk(root)
      return out
    }

    private static func sfSymbolName(for source: String) -> String? {
      let lower = source.lowercased()
      if lower.hasPrefix("http://") || lower.hasPrefix("https://") {
        return nil
      }
      if lower.hasSuffix(".png") || lower.hasSuffix(".jpg") || lower.hasSuffix(".jpeg")
        || lower.hasSuffix(".webp") || lower.hasSuffix(".gif")
      {
        return nil
      }
      var stem = (source as NSString).lastPathComponent
      if stem.lowercased().hasSuffix(".svg") || stem.lowercased().hasSuffix(".png") {
        stem = String(stem.dropLast(4))
      }
      switch stem.lowercased() {
      case "chevron-up": return "chevron.up"
      case "chevron-down": return "chevron.down"
      case "chevron-right": return "chevron.right"
      case "chevron-left": return "chevron.left"
      case "chevrons-up-down": return "chevron.up.chevron.down"
      case "arrow-right": return "arrow.right"
      case "arrow-left": return "arrow.left"
      case "arrow-up": return "arrow.up"
      case "arrow-down": return "arrow.down"
      case "check", "checkmark": return "checkmark"
      case "circle-check": return "checkmark.circle"
      case "x", "close": return "xmark"
      case "search", "button-search": return "magnifyingglass"
      case "info", "circle-info": return "info.circle"
      case "alert-triangle", "triangle-alert", "warning": return "exclamationmark.triangle"
      case "circle-alert", "alert-circle": return "exclamationmark.circle"
      case "settings", "cog": return "gearshape"
      case "user", "person": return "person"
      case "circle-user": return "person.circle"
      case "bell", "notifications": return "bell"
      case "inbox": return "tray"
      case "shield", "security": return "lock.shield"
      case "sliders", "preferences": return "slider.horizontal.3"
      case "palette", "appearance": return "paintpalette"
      case "sparkles": return "sparkles"
      case "globe", "language": return "globe"
      case "lock": return "lock"
      case "mail", "envelope": return "envelope"
      case "calendar": return "calendar"
      case "clock": return "clock"
      case "file", "file-text", "doc": return "doc"
      case "folder": return "folder"
      case "folder-open": return "folder.fill"
      case "frame": return "viewfinder"
      case "star": return "star"
      case "heart": return "heart"
      case "home": return "house"
      case "plus": return "plus"
      case "minus": return "minus"
      case "asterisk": return "asterisk"
      case "ban": return "nosign"
      case "copy": return "doc.on.doc"
      case "trash", "trash-2", "delete": return "trash"
      case "sun": return "sun.max"
      case "moon": return "moon"
      case "eye": return "eye"
      case "maximize": return "arrow.up.left.and.arrow.down.right"
      case "play": return "play.fill"
      case "sdk": return "photo.artframe"
      case "loader", "loader-circle", "spinner": return "arrow.triangle.2.circlepath"
      case "help-circle", "circle-help": return "questionmark.circle"
      case "layout", "layout-grid", "layout-dashboard": return "square.grid.2x2"
      case "trending-up": return "chart.line.uptrend.xyaxis"
      case "trending-down": return "chart.line.downtrend.xyaxis"
      case "zap", "bolt": return "bolt"
      case "bot": return "cpu"
      case "map": return "map"
      case "book", "book-open": return "book"
      case "code", "github": return "chevron.left.forwardslash.chevron.right"
      case "terminal", "square-terminal": return "terminal"
      case "link": return "link"
      case "external-link": return "arrow.up.right.square"
      case "download": return "arrow.down.circle"
      case "upload": return "arrow.up.circle"
      case "share": return "square.and.arrow.up"
      case "refresh", "refresh-cw", "rotate-cw": return "arrow.clockwise"
      case "menu": return "line.3.horizontal"
      case "more-horizontal", "ellipsis": return "ellipsis"
      default: return nil
      }
    }
  }

}

#if os(iOS)
  /// Announce a new name only while VoiceOver stays on the same button.
  @MainActor private struct CommandLabel: ViewModifier {
    let label: String
    @AccessibilityFocusState(for: .voiceOver) private var focused: Bool

    func body(content: Content) -> some View {
      content
        .accessibilityLabel(label)
        .accessibilityFocused($focused)
        .onChange(of: label) { previous, updated in
          guard let target = UIAccessibility.focusedElement(using: .notificationVoiceOver) as? NSObject,
            target.accessibilityTraits.contains(.button), target.accessibilityLabel == previous
          else { return }
          // SwiftUI updates its accessibility tree after the label changes.
          Task { @MainActor in
            await Task.yield()
            guard focused, target.accessibilityLabel == updated,
              let current = UIAccessibility.focusedElement(using: .notificationVoiceOver) as? NSObject,
              current === target
            else { return }
            UIAccessibility.post(notification: .announcement, argument: updated)
          }
        }
    }
  }
#endif

@MainActor struct NodeSize: ViewModifier {
  let node: NodeRecord
  var style = ResolvedStyle()
  @Environment(\.eweInsideCarouselSlide) private var insideCarouselSlide
  @Environment(\.horizontalSizeClass) private var horizontalSizeClass
  @Environment(\.eweInsideHorizontalScroll) private var insideHorizontalScroll

  func body(content: Content) -> some View {
    if insideCarouselSlide {
      let tokens = (node.props[.utilityClasses]?.description ?? "")
        .split(whereSeparator: { $0.isWhitespace })
      if tokens.contains("kit-carousel-card") || tokens.contains("kit-carousel-square")
        || tokens.contains("kit-carousel-row") || tokens.contains("kit-carousel-tall")
        || tokens.contains("kit-carousel-small-item") || tokens.contains("kit-carousel-tall-item")
      {
        return AnyView(
          content
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: resolvedFrameAlignment())
            .environment(\.eweInsideCarouselSlide, false))
      }
    }
    let compact = horizontalSizeClass == .compact
    let limitWidth = style.maxWidth == .percent(100)
    let limitHeight = style.maxHeight == .percent(100)
    let propWidth = node.points(.width)
    let propHeight = node.points(.height)
    let styleWidth: CGFloat? = if case .points(let pts) = style.width { pts } else { nil }
    let styleHeight: CGFloat? = if case .points(let pts) = style.height { pts } else { nil }
    let width = propWidth ?? styleWidth
    let height = propHeight ?? styleHeight
    let clampCompactWidth = compact && !insideHorizontalScroll && (width ?? 0) > 300
    let frameAlignment = resolvedFrameAlignment()

    var view = AnyView(content.frame(
      width: (limitWidth || clampCompactWidth) ? nil : width,
      height: limitHeight ? nil : height))

    if (limitWidth || clampCompactWidth), let width {
      view = AnyView(
        view.frame(minWidth: 0, idealWidth: width, maxWidth: width, alignment: frameAlignment))
    }
    if limitHeight, let height {
      view = AnyView(view.frame(minHeight: 0, idealHeight: height, maxHeight: height))
    }

    let maxWidthPoints: CGFloat? = if case .points(let pts) = style.maxWidth { pts } else { nil }
    let maxHeightPoints: CGFloat? = if case .points(let pts) = style.maxHeight { pts } else { nil }
    let resolvedMinWidth: CGFloat? =
      (compact && !insideHorizontalScroll && (style.minWidth ?? 0) > 300) ? nil : style.minWidth
    let resolvedFlexBasis: CGFloat? =
      (compact && !insideHorizontalScroll && (style.flexBasis ?? 0) > 300) ? nil : style.flexBasis
    let resolvedMaxWidth: CGFloat? =
      maxWidthPoints ?? ((style.fillWidth || (style.flexGrow ?? 0) > 0) ? .infinity : nil)
    let resolvedMaxHeight: CGFloat? = maxHeightPoints ?? (style.fillHeight ? .infinity : nil)

    if resolvedMinWidth != nil || style.minHeight != nil || resolvedFlexBasis != nil
      || resolvedMaxWidth != nil || resolvedMaxHeight != nil
    {
      view = AnyView(
        view.frame(
          minWidth: resolvedMinWidth,
          idealWidth: resolvedFlexBasis,
          maxWidth: resolvedMaxWidth,
          minHeight: style.minHeight,
          maxHeight: resolvedMaxHeight,
          alignment: frameAlignment
        ))
    }

    // A full-size child fills the space its parent proposes.
    if case .length(let value, "%") = node.props[.width] {
      view = applyPercentWidth(CGFloat(value), alignment: frameAlignment, to: view)
    } else if propWidth == nil, case .percent(let value) = style.width {
      view = applyPercentWidth(value, alignment: frameAlignment, to: view)
    }
    if case .length(let value, "%") = node.props[.height] {
      view = applyPercentHeight(CGFloat(value), to: view)
    } else if propHeight == nil, case .percent(let value) = style.height {
      view = applyPercentHeight(value, to: view)
    }
    if case .percent(let value) = style.maxWidth, value < 100, !style.fillWidth {
      let wrapped = view
      view = AnyView(
        EwePercentMaxWidthLayout(fraction: value / 100, alignment: frameAlignment.horizontal) {
          wrapped
        })
    }
    if case .percent(let value) = style.maxHeight, value < 100 {
      view = AnyView(
        view.containerRelativeFrame(.vertical) { size, _ in max(0, size * value / 100) })
    }
    return view
  }

  private func resolvedFrameAlignment() -> Alignment {
    let horizontal: HorizontalAlignment
    let isHorizontalStack =
      node.kind == .stack
      && (node.props[.axis] == .axis("Horizontal")
        || (node.props[.axis] == nil && style.layout == .horizontal))
    switch style.textAlign {
    case .center: horizontal = .center
    case .trailing: horizontal = .trailing
    case .leading: horizontal = .leading
    case nil:
      if style.justifyContent == .center
        || (!isHorizontalStack
          && (style.alignItems == .center || node.props[.align] == .alignment("Center")))
        || style.buttonStyle == "icon"
        || (node.kind == .button && style.buttonStyle != "field" && node.children.isEmpty)
      {
        horizontal = .center
      } else if style.justifyContent == .end
        || (!isHorizontalStack
          && (style.alignItems == .end || node.props[.align] == .alignment("End")))
      {
        horizontal = .trailing
      } else {
        horizontal = .leading
      }
    }
    return Alignment(horizontal: horizontal, vertical: .center)
  }

  private func applyPercentWidth(
    _ value: CGFloat, alignment: Alignment, to view: AnyView
  ) -> AnyView {
    if value == 100 {
      return AnyView(view.frame(maxWidth: .infinity, alignment: alignment))
    }
    return AnyView(
      view.containerRelativeFrame(.horizontal) { size, _ in max(0, size * value / 100) })
  }

  private func applyPercentHeight(_ value: CGFloat, to view: AnyView) -> AnyView {
    if value == 100 {
      return AnyView(view.frame(maxHeight: .infinity))
    }
    return AnyView(
      view.containerRelativeFrame(.vertical) { size, _ in max(0, size * value / 100) })
  }
}
/// Apply explicit frame settings to this subtree. Unspecified values continue to inherit.
@MainActor struct NodeLanguage: ViewModifier {
  let node: NodeRecord
  func body(content: Content) -> some View {
    let locale = node.renderLocale
    let direction = node.renderDirection
    return content
      .transformEnvironment(\.locale) { if let locale { $0 = locale } }
      .transformEnvironment(\.layoutDirection) { if let direction { $0 = direction } }
  }
}

@MainActor private struct EweCheckbox: View {
  let node: NodeRecord
  let onChange: @MainActor @Sendable (Bool) -> Void

  private struct Source {
    let checked: Binding<Bool>
  }

  private var indicatorSize: CGFloat {
    let tokens = (node.props[.utilityClasses]?.description ?? "")
      .split(whereSeparator: { $0.isWhitespace })
    if tokens.contains("checkbox-xsmall") { return 12 }
    if tokens.contains("checkbox-small") { return 14 }
    if tokens.contains("checkbox-large") { return 18 }
    return 16
  }

  private var displayTitle: String? {
    if let title = node.text, !title.isEmpty { return title }
    let tokens = (node.props[.utilityClasses]?.description ?? "")
      .split(whereSeparator: { $0.isWhitespace })
    if tokens.contains("checkbox-show-label"),
      let label = node.props[.a11yLabel]?.description, !label.isEmpty
    {
      return label
    }
    return nil
  }

  var body: some View {
    let sources = node.checkboxValues.map { checked in
      Source(checked: Binding(get: { checked }, set: onChange))
    }
    let control = Toggle(sources: sources, isOn: \.checked) {
      if let title = displayTitle { Text(title) }
    }
    #if os(macOS)
      control.toggleStyle(.checkbox)
    #else
      control.toggleStyle(EweCheckboxStyle(indicatorSize: indicatorSize))
    #endif
  }
}

private struct EweGpuiSwitch: View {
  let label: String?
  @Binding var isOn: Bool
  @Environment(\.colorScheme) private var colorScheme

  var body: some View {
    let thumbColor: Color = isOn && colorScheme == .dark ? Color.black : Color.white
    Button {
      withAnimation(.easeInOut(duration: 0.15)) { isOn.toggle() }
    } label: {
      HStack(spacing: 8) {
        ZStack(alignment: isOn ? .trailing : .leading) {
          Capsule()
            .fill(isOn ? Color.primary : Color.secondary.opacity(0.3))
            .frame(width: 36, height: 20)
          Circle()
            .fill(thumbColor)
            .frame(width: 16, height: 16)
            .padding(2)
        }
        if let label, !label.isEmpty {
          Text(label)
            .fixedSize(horizontal: false, vertical: true)
        }
      }
      .contentShape(Rectangle())
    }
    .buttonStyle(.plain)
    .accessibilityRepresentation { Toggle(label ?? "", isOn: $isOn).toggleStyle(.switch) }
  }
}

private struct EweCheckboxStyle: ToggleStyle {
  var indicatorSize: CGFloat = 16
  @Environment(\.eweDesignStyle) private var designStyle
  @Environment(\.colorScheme) private var colorScheme

  func makeBody(configuration: Configuration) -> some View {
    let symbol =
      configuration.isMixed
      ? "minus.square.fill" : (configuration.isOn ? "checkmark.square.fill" : "square")
    let isActive = configuration.isOn || configuration.isMixed
    let glyphColor: Color = colorScheme == .dark ? Color.black : Color.white
    Button {
      configuration.isOn = configuration.isMixed || !configuration.isOn
    } label: {
      HStack(alignment: .top, spacing: 8) {
        if designStyle == .gpuiKit {
          ZStack {
            RoundedRectangle(cornerRadius: 4)
              .fill(isActive ? Color.primary : Color.clear)
              .overlay(
                RoundedRectangle(cornerRadius: 4)
                  .stroke(isActive ? Color.primary : Color.secondary.opacity(0.6), lineWidth: 1.5))
              .frame(width: indicatorSize, height: indicatorSize)
            if isActive {
              Image(systemName: configuration.isMixed ? "minus" : "checkmark")
                .font(.system(size: max(9, indicatorSize * 0.62), weight: .bold))
                .foregroundStyle(glyphColor)
            }
          }
          .padding(.top, 2)
        } else {
          Image(systemName: symbol)
            .font(.system(size: indicatorSize))
            .foregroundStyle(isActive ? Color.accentColor : Color.secondary)
            .padding(.top, 2)
        }
        configuration.label
          .fixedSize(horizontal: false, vertical: true)
      }
      .padding(.vertical, 2)
      .contentShape(Rectangle())
    }
    .buttonStyle(.plain)
    .accessibilityRepresentation { Toggle(configuration).toggleStyle(.switch) }
  }
}

extension NodeRecord {
  var checkboxValues: [Bool] {
    if props[.indeterminate] == .bool(true) { return [false, true] }
    return [props[.checked] == .bool(true)]
  }

  var renderLocale: Locale? {
    guard case .text(let language) = props[.lang], !language.isEmpty else { return nil }
    return Locale(identifier: language)
  }

  var renderDirection: LayoutDirection? {
    switch props[.dir] {
    case .text("rtl"): .rightToLeft
    case .text("ltr"): .leftToRight
    default: nil
    }
  }

  enum RenderIdentity: Hashable {
    case namedControl(NodeKind, String)
    case instance(ObjectIdentifier)
  }

  /// Keep a named control mounted when a swap changes its properties.
  var renderIdentity: RenderIdentity {
    if [
      .textInput, .searchInput, .toggle, .checkbox, .button, .stack, .scroll,
      .radio, .toggleButton, .textarea, .toolbar, .slider, .select, .combobox,
      .command, .rangeSlider, .drawingSurface,
    ].contains(kind),
      case .text(let name) = props[.id] {
      return .namedControl(kind, name)
    }
    if kind == .stack, let inferred = inferredIdentity {
      return .namedControl(.stack, "wrap:\(inferred)")
    }
    return .instance(identity)
  }

  fileprivate func horizontalAlignment(fallback: ThemeAlign? = nil) -> HorizontalAlignment {
    switch props[.align] {
    case .alignment("Start"): return .leading
    case .alignment("End"): return .trailing
    case .alignment("Center"): return .center
    default: break
    }
    switch fallback {
    case .start, .stretch, nil: return .leading
    case .end: return .trailing
    case .center: return .center
    }
  }
  fileprivate func verticalAlignment(fallback: ThemeAlign? = nil) -> VerticalAlignment {
    switch props[.align] {
    case .alignment("Start"): return .top
    case .alignment("End"): return .bottom
    case .alignment("Center"): return .center
    default: break
    }
    switch fallback {
    case .start: return .top
    case .end: return .bottom
    case .center, .stretch, nil: return .center
    }
  }
  var identity: ObjectIdentifier { ObjectIdentifier(self) }
  fileprivate func points(_ prop: PropId) -> CGFloat? {
    if case .length(let value, "pt") = props[prop] { return CGFloat(value) }
    return nil
  }
}

@MainActor private func findCarouselAction(
  viewport: NodeRecord,
  store: NodeStore,
  roleClass: String
) -> NodeRecord? {
  guard var root = viewport.parent.flatMap(store.record) else { return nil }
  var cursor: NodeRecord? = root
  while let current = cursor {
    let tokens = (current.props[.utilityClasses]?.description ?? "")
      .split(whereSeparator: { $0.isWhitespace })
    if tokens.contains("carousel-controls-x") || tokens.contains("carousel-controls-y") {
      root = current
      break
    }
    if tokens.contains("carousel-horizontal") || tokens.contains("carousel-vertical") {
      root = current
      break
    }
    cursor = current.parent.flatMap(store.record)
  }
  var queue: [NodeRecord] = [root]
  var index = 0
  while index < queue.count {
    let current = queue[index]
    index += 1
    let tokens = (current.props[.utilityClasses]?.description ?? "")
      .split(whereSeparator: { $0.isWhitespace })
    if current.id != root.id,
      tokens.contains("carousel-horizontal") || tokens.contains("carousel-vertical")
    {
      continue
    }
    if tokens.contains(Substring(roleClass)),
      current.props[.enabled] != .bool(false),
      current.actions[.tap] != nil
    {
      return current
    }
    for childId in current.children {
      if let child = store.record(childId) {
        queue.append(child)
      }
    }
  }
  return nil
}
/// Vector artwork for `/explorer-media/sdk.svg` (Python + Rust SDK diagram).
@MainActor private struct EweSdkArtworkView: View {
  var body: some View {
    Canvas { context, size in
      let w = size.width
      let h = size.height
      guard w > 0, h > 0 else { return }
      context.fill(Path(CGRect(origin: .zero, size: size)), with: .color(.white))
      let vw: CGFloat = 397
      let vh: CGFloat = 242
      let scale = min(w / vw, h / vh) * 0.96
      let ox = (w - vw * scale) / 2
      let oy = (h - vh * scale) / 2
      func px(_ x: CGFloat) -> CGFloat { ox + x * scale }
      func py(_ y: CGFloat) -> CGFloat { oy + y * scale }

      let gridColor = Color(red: 0.70, green: 0.76, blue: 0.84)
      let gridStyle = StrokeStyle(
        lineWidth: max(0.6, 2.2 * scale),
        dash: [max(1.5, 5.3 * scale), max(1.5, 5.3 * scale)]
      )
      for gy in [27.4, 107.7, 130.4, 208.8] as [CGFloat] {
        var line = Path()
        line.move(to: CGPoint(x: px(0), y: py(gy)))
        line.addLine(to: CGPoint(x: px(395), y: py(gy)))
        context.stroke(line, with: .color(gridColor), style: gridStyle)
      }
      for gx in [42.5, 367.7] as [CGFloat] {
        var line = Path()
        line.move(to: CGPoint(x: px(gx), y: py(2)))
        line.addLine(to: CGPoint(x: px(gx), y: py(240)))
        context.stroke(line, with: .color(gridColor), style: gridStyle)
      }

      // Blue Python square (#1E94FF fill, #0076E0 stroke).
      let sqRect = CGRect(x: px(43.7), y: py(28.0), width: 175.4 * scale, height: 180.8 * scale)
      context.fill(Path(sqRect), with: .color(Color(red: 0.118, green: 0.580, blue: 1.0)))
      context.stroke(
        Path(sqRect),
        with: .color(Color(red: 0.0, green: 0.463, blue: 0.878)),
        lineWidth: max(0.8, 3.25 * scale)
      )

      // Yellow Rust circle (#FFD000 fill, #FFB800 stroke).
      let cX = px(274.9)
      let cY = py(118.4)
      let cR = 90.4 * scale
      let circleRect = CGRect(x: cX - cR, y: cY - cR, width: cR * 2, height: cR * 2)
      context.fill(Path(ellipseIn: circleRect), with: .color(Color(red: 1.0, green: 0.816, blue: 0.0)))
      context.stroke(
        Path(ellipseIn: circleRect),
        with: .color(Color(red: 1.0, green: 0.722, blue: 0.0)),
        lineWidth: max(0.8, 3.25 * scale)
      )

      // Overlapping darker blue lens (#007CEC).
      var lens = Path()
      lens.move(to: CGPoint(x: px(220.3), y: py(43.8)))
      lens.addLine(to: CGPoint(x: px(220.3), y: py(193.1)))
      lens.addQuadCurve(
        to: CGPoint(x: px(220.3), y: py(43.8)),
        control: CGPoint(x: px(176), y: py(118.4))
      )
      lens.closeSubpath()
      context.fill(lens, with: .color(Color(red: 0.0, green: 0.486, blue: 0.925)))

      // White Python emblem inside the blue square.
      let pyRadius = 14 * scale
      let topSnake = CGRect(x: px(106), y: py(68), width: 48 * scale, height: 44 * scale)
      let midSnake = CGRect(x: px(82), y: py(92), width: 72 * scale, height: 44 * scale)
      let botSnake = CGRect(x: px(106), y: py(118), width: 70 * scale, height: 46 * scale)
      context.fill(Path(roundedRect: topSnake, cornerRadius: pyRadius), with: .color(.white))
      context.fill(Path(roundedRect: midSnake, cornerRadius: pyRadius), with: .color(.white))
      context.fill(Path(roundedRect: botSnake, cornerRadius: pyRadius), with: .color(.white))
      var divider = Path()
      divider.move(to: CGPoint(x: px(100), y: py(115)))
      divider.addLine(to: CGPoint(x: px(158), y: py(115)))
      context.stroke(
        divider,
        with: .color(Color(red: 0.118, green: 0.580, blue: 1.0)),
        lineWidth: max(1.0, 5 * scale)
      )
      let eyeR = max(1.0, 4.5 * scale)
      context.fill(
        Path(ellipseIn: CGRect(x: px(117) - eyeR, y: py(79) - eyeR, width: eyeR * 2, height: eyeR * 2)),
        with: .color(Color(red: 0.118, green: 0.580, blue: 1.0))
      )
      context.fill(
        Path(ellipseIn: CGRect(x: px(143) - eyeR, y: py(152) - eyeR, width: eyeR * 2, height: eyeR * 2)),
        with: .color(Color(red: 0.118, green: 0.580, blue: 1.0))
      )

      // White Rust gear ring + R emblem inside the yellow circle.
      let gearR = 45 * scale
      let gearRect = CGRect(x: cX - gearR, y: cY - gearR, width: gearR * 2, height: gearR * 2)
      context.stroke(
        Path(ellipseIn: gearRect),
        with: .color(.white),
        lineWidth: max(1.4, 9.5 * scale)
      )
      var rPath = Path()
      rPath.move(to: CGPoint(x: cX - 18 * scale, y: cY - 22 * scale))
      rPath.addLine(to: CGPoint(x: cX - 18 * scale, y: cY + 22 * scale))
      rPath.move(to: CGPoint(x: cX - 24 * scale, y: cY - 20 * scale))
      rPath.addLine(to: CGPoint(x: cX + 12 * scale, y: cY - 20 * scale))
      rPath.addLine(to: CGPoint(x: cX + 14 * scale, y: cY - 9 * scale))
      rPath.addLine(to: CGPoint(x: cX + 10 * scale, y: cY + 1 * scale))
      rPath.addLine(to: CGPoint(x: cX - 18 * scale, y: cY + 1 * scale))
      rPath.move(to: CGPoint(x: cX + 4 * scale, y: cY + 1 * scale))
      rPath.addLine(to: CGPoint(x: cX + 20 * scale, y: cY + 22 * scale))
      context.stroke(
        rPath,
        with: .color(.white),
        style: StrokeStyle(lineWidth: max(1.4, 10 * scale), lineCap: .round, lineJoin: .round)
      )

      // Dimension callouts on the right (yellow top, black bottom).
      let calloutW = max(0.7, 2.2 * scale)
      let dotR = max(1.0, 4.3 * scale)
      var topLine = Path()
      topLine.move(to: CGPoint(x: px(275.8), y: py(27.5)))
      topLine.addLine(to: CGPoint(x: px(368.1), y: py(27.5)))
      context.stroke(topLine, with: .color(Color(red: 1.0, green: 0.816, blue: 0.0)), lineWidth: calloutW)
      context.fill(
        Path(ellipseIn: CGRect(x: px(368) - dotR, y: py(27.5) - dotR, width: dotR * 2, height: dotR * 2)),
        with: .color(Color(red: 1.0, green: 0.816, blue: 0.0))
      )
      var botLine = Path()
      botLine.move(to: CGPoint(x: px(367.5), y: py(121.7)))
      botLine.addLine(to: CGPoint(x: px(367.5), y: py(211.3)))
      context.stroke(botLine, with: .color(.black), lineWidth: calloutW)
      context.fill(
        Path(ellipseIn: CGRect(x: px(368) - dotR, y: py(209.4) - dotR, width: dotR * 2, height: dotR * 2)),
        with: .color(.black)
      )
    }
  }
}

#if canImport(UIKit)
  import UIKit
  @MainActor public final class SystemCommandHost: CommandHost {
    private let presenter: () -> UIViewController?
    private let notifications: EweNotificationCenter
    public init(
      presenter: @escaping () -> UIViewController?,
      notifications: EweNotificationCenter = .shared
    ) {
      self.presenter = presenter
      self.notifications = notifications
      notifications.installForegroundDelegate()
    }
    public func sendNotification(title: String, body: String, subtitle: String? = nil) -> Bool {
      notifications.post(EweNotificationPayload(title: title, body: body, subtitle: subtitle))
      return true
    }
    public func run(_ command: ewe_ui_NativeCommandId, args: [String: Value]) -> Bool {
      switch command {
      case .haptic:
        UIImpactFeedbackGenerator().impactOccurred()
        return true
      case .openUrl:
        guard case .text(let string) = args["url"], let url = URL(string: string) else {
          return false
        }
        UIApplication.shared.open(url)
        return true
      case .share:
        guard case .text(let text) = args["text"], let parent = presenter() else { return false }
        let controller = UIActivityViewController(activityItems: [text], applicationActivities: nil)
        controller.popoverPresentationController?.sourceView = parent.view
        parent.present(controller, animated: true)
        return true
      default: return false
      }
    }
  }
#endif
