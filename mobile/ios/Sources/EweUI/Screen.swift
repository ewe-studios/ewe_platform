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
  func records(_ node: NodeRecord) -> [NodeRecord] {
    node.children.compactMap(store.record).filter { $0.props[.hidden] != .bool(true) }
  }
  private func children(_ n: NodeRecord) -> some View {
    ForEach(n.children.compactMap(store.record), id: \.renderIdentity) { child in
      RecordView(screen: self, n: child)
    }
  }
  private func node(_ id: UInt32) -> AnyView {
    guard let n = store.record(id) else { return AnyView(EmptyView()) }
    return AnyView(RecordView(screen: self, n: n))
  }
  @MainActor struct RecordView: View {
    let screen: EweScreen
    let n: NodeRecord
    @State var input = ""
    @Environment(\.eweSheetDraft) private var sheetDraft
    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.horizontalSizeClass) private var horizontalSizeClass
    var body: some View {
      rendered.modifier(NodeLanguage(node: n))
    }
    private var rendered: AnyView {
      #if os(iOS)
        if n.props[.hidden] != .bool(true), let presentation = screen.presentation(n) {
          return AnyView(presentation.modifier(EweNodeStyle(theme: screen.theme, node: n)))
        }
      #endif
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
      let content: AnyView
      switch n.kind {
      case .stack, .segmentedControl:
        let forceVertical = compact && resolved.layoutNarrow == .vertical
        let isHorizontal =
          !forceVertical
          && (n.props[.axis] == .axis("Horizontal")
            || (n.props[.axis] == nil && resolved.layout == .horizontal))
        let childRecords = screen.records(n)
        let hasFlexibleChild = childRecords.contains { child in
          if child.kind == .spacer { return true }
          let childClasses = child.props[.utilityClasses]?.description ?? ""
          let childStyle = screen.theme.resolve(
            childClasses, dark: colorScheme == .dark, compact: compact)
          return childStyle.fillWidth || (childStyle.flexGrow ?? 0) > 0
        }
        let stack: AnyView
        if childRecords.isEmpty, let icon = resolved.buttonIcon {
          let symbol = icon == "arrow.right" && compact ? "chevron.right" : icon
          stack = AnyView(
            Image(systemName: symbol)
              .font(.system(size: 14, weight: .semibold))
          )
        } else if isHorizontal && (resolved.flexWrap || (compact && !hasFlexibleChild && childRecords.count >= 2)) {
          let gap = spacing ?? 8
          stack = AnyView(
            EweWrapLayout(spacing: gap, verticalSpacing: gap) {
              screen.children(n)
            })
        } else if isHorizontal {
          stack = AnyView(
            HStack(alignment: verticalAlign, spacing: spacing) {
              screen.children(n)
            })
        } else {
          stack = AnyView(
            EweColumn(nodes: screen.records(n), alignment: horizontalAlign, spacing: spacing) { child in
              RecordView(screen: screen, n: child)
            })
        }
        if case .text = n.props[.id], n.kind == .stack {
          content = AnyView(EweForm { stack })
        } else {
          content = stack
        }
      case .toolbar:
        let isVertical =
          n.props[.axis] == .axis("Vertical")
          || (n.props[.axis] == nil && resolved.layout == .vertical)
        if isVertical {
          content = AnyView(
            VStack(alignment: horizontalAlign, spacing: spacing ?? 8) {
              screen.children(n)
            })
        } else {
          content = AnyView(
            HStack(alignment: verticalAlign, spacing: spacing ?? 8) {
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
      case .scroll: content = AnyView(ScrollView { screen.children(n) })
      case .list:
        content = AnyView(
          ScrollView {
            LazyVStack(alignment: horizontalAlign, spacing: spacing) {
              screen.children(n)
            }
          })
      case .text:
        if compact, classes.split(separator: " ").contains("explorer-card-description") {
          content = AnyView(Text(n.text ?? "").lineLimit(1).truncationMode(.tail))
        } else {
          content = AnyView(Text(n.text ?? ""))
        }
      case .sheetTitle: content = AnyView(EweSheetTitle(node: n))
      case .navigationTitle: content = AnyView(EweNavigationTitle(node: n))
      case .listFooter: content = AnyView(EweListFooter(node: n))
      #if os(iOS)
      case .drawingSurface:
        content = AnyView(EweDrawingSurface(name: n.props[.id]?.description ?? String(n.id),
          graphics: { try screen.store.graphics() },
          report: { screen.store.onError?("Graphics", $0.localizedDescription) }))
      #endif
      case .image:
        if case .text(let source) = n.props[.source] {
          content = AnyView(AsyncImage(url: URL(string: source))
            .accessibilityLabel(n.props[.a11yLabel]?.description ?? ""))
        } else {
          content = AnyView(EmptyView())
        }
      case .button:
        let childRecords = screen.records(n)
        let selectedTraits: AccessibilityTraits =
          n.props[.checked] == .bool(true) ? .isSelected : []
        if !childRecords.isEmpty {
          let isHorizontal =
            n.props[.axis] == .axis("Horizontal")
            || (n.props[.axis] == nil && resolved.layout == .horizontal)
          content = AnyView(
            Button {
              screen.sendButton(n, draft: sheetDraft)
            } label: {
              Group {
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
              .frame(maxWidth: .infinity, alignment: .leading)
              .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityAddTraits(selectedTraits)
          )
        } else if resolved.buttonStyle == "icon", let icon = resolved.buttonIcon {
          content = AnyView(
            Button {
              screen.sendButton(n, draft: sheetDraft)
            } label: {
              Image(systemName: icon)
                .font(.system(size: 16, weight: .semibold))
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityAddTraits(selectedTraits)
          )
        } else if resolved.buttonStyle == "field" {
          content = AnyView(
            Button {
              screen.sendButton(n, draft: sheetDraft)
            } label: {
              HStack(spacing: 8) {
                Text(n.text ?? "")
                Spacer(minLength: 8)
                if let icon = resolved.buttonIcon {
                  Image(systemName: icon)
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(.secondary)
                }
              }
              .frame(maxWidth: .infinity, alignment: .leading)
              .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityAddTraits(selectedTraits)
          )
        } else if resolved.background != nil || resolved.borderColor != nil {
          let label = Text(n.text ?? "")
            .lineLimit(1)
            .fixedSize(horizontal: !resolved.fillWidth, vertical: false)
            .contentShape(Rectangle())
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
          content = AnyView(
            Button {
              screen.sendButton(n, draft: sheetDraft)
            } label: {
              Text(n.text ?? "")
                .lineLimit(1)
                .fixedSize(horizontal: !resolved.fillWidth, vertical: false)
            }
            .accessibilityAddTraits(selectedTraits)
          )
        }
      case .submitButton:
        content = AnyView(EweSubmitButton(node: n) { screen.sendButton(n, draft: sheetDraft) })
      case .cancelButton:
        content = AnyView(EweCancelButton(node: n) { screen.sendButton(n, draft: sheetDraft) })
      case .destructiveButton:
        content = AnyView(EweDestructiveButton(node: n) { screen.sendButton(n, draft: sheetDraft) })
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
        #if os(iOS)
          if n.kind == .searchInput {
            content = AnyView(EweSearchField(node: n, bridge: screen.bridge))
            break
          }
        #endif
        let text = Binding<String>(
          get: { sheetDraft?.value(for: n) ?? input },
          set: { value in
            if let sheetDraft { sheetDraft.set(value, for: n) } else { input = value }
            screen.bridge.send(.change, node: n.id, value: value)
          })
        let field = TextField(n.props[.placeholder]?.description ?? "", text: text)
          .onSubmit { screen.bridge.send(.submit, node: n.id, value: text.wrappedValue) }
          .onAppear { input = n.props[.value]?.description ?? "" }
          .onChange(of: n.props[.value]) { _, _ in sheetDraft?.set(nil, for: n) }
        content = sheetDraft == nil ? AnyView(field) : AnyView(field.textFieldStyle(.roundedBorder))
      case .toggle:
        content = AnyView(
          Toggle(
            n.text ?? n.props[.a11yLabel]?.description ?? "",
            isOn: Binding(
              get: { n.props[.checked] == .bool(true) },
              set: { screen.bridge.send(.change, node: n.id, checked: $0) })))
      case .checkbox:
        content = AnyView(
          EweCheckbox(node: n) { checked in
            screen.bridge.send(.change, node: n.id, checked: checked)
          })
      case .radio:
        content = AnyView(
          EweRadio(node: n, children: { screen.children(n) }) {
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
        content = AnyView(
          EweSlider(node: n) { value in
            screen.bridge.send(.change, node: n.id, value: value)
          })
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
      let identified: AnyView
      switch n.kind {
      case .list, .stack, .overlay, .scroll, .bottomSheet, .toolbar, .select, .combobox, .command,
        .rangeSlider:
        identified = AnyView(content.accessibilityElement(children: .contain))
      default: identified = content
      }
      let styled = identified.modifier(EweNodeStyle(theme: screen.theme, node: n, sizeNode: true))
        .disabled(n.props[.enabled] == .bool(false))
        .accessibilityIdentifier(n.props[.id]?.description ?? "ewe-node-\(n.id)")
      let accessible: AnyView
      if case .text(let label) = n.props[.a11yLabel] {
        #if os(iOS)
          if n.kind == .button {
            accessible = AnyView(styled.modifier(CommandLabel(label: label)))
          } else {
            accessible = AnyView(styled.accessibilityLabel(label))
          }
        #else
          accessible = AnyView(styled.accessibilityLabel(label))
        #endif
      } else {
        accessible = AnyView(styled)
      }
      return Group {
        if n.props[.hidden] != .bool(true) { screen.store.behaviours.apply(accessible, to: n) }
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

  func body(content: Content) -> some View {
    let limitWidth = style.maxWidth == .percent(100)
    let limitHeight = style.maxHeight == .percent(100)
    let propWidth = node.points(.width)
    let propHeight = node.points(.height)
    let styleWidth: CGFloat? = if case .points(let pts) = style.width { pts } else { nil }
    let styleHeight: CGFloat? = if case .points(let pts) = style.height { pts } else { nil }
    let width = propWidth ?? styleWidth
    let height = propHeight ?? styleHeight

    var view = AnyView(content.frame(
      width: limitWidth ? nil : width, height: limitHeight ? nil : height))

    if limitWidth, let width {
      view = AnyView(view.frame(minWidth: 0, idealWidth: width, maxWidth: width))
    }
    if limitHeight, let height {
      view = AnyView(view.frame(minHeight: 0, idealHeight: height, maxHeight: height))
    }

    let maxWidthPoints: CGFloat? = if case .points(let pts) = style.maxWidth { pts } else { nil }
    let maxHeightPoints: CGFloat? = if case .points(let pts) = style.maxHeight { pts } else { nil }
    let resolvedMaxWidth: CGFloat? =
      maxWidthPoints ?? ((style.fillWidth || (style.flexGrow ?? 0) > 0) ? .infinity : nil)
    let resolvedMaxHeight: CGFloat? = maxHeightPoints ?? (style.fillHeight ? .infinity : nil)
    let frameAlignment = resolvedFrameAlignment()

    if style.minWidth != nil || style.minHeight != nil || style.flexBasis != nil
      || resolvedMaxWidth != nil || resolvedMaxHeight != nil
    {
      view = AnyView(
        view.frame(
          minWidth: style.minWidth,
          idealWidth: style.flexBasis,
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
    if case .percent(let value) = style.maxHeight, value < 100 {
      view = AnyView(
        view.containerRelativeFrame(.vertical) { size, _ in max(0, size * value / 100) })
    }
    return view
  }

  private func resolvedFrameAlignment() -> Alignment {
    let horizontal: HorizontalAlignment
    switch style.textAlign {
    case .center: horizontal = .center
    case .trailing: horizontal = .trailing
    case .leading: horizontal = .leading
    case nil:
      if style.justifyContent == .center || style.alignItems == .center
        || style.buttonStyle == "icon"
        || (node.kind == .button && style.buttonStyle != "field" && node.children.isEmpty)
      {
        horizontal = .center
      } else if style.justifyContent == .end || style.alignItems == .end {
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

  var body: some View {
    let sources = node.checkboxValues.map { checked in
      Source(checked: Binding(get: { checked }, set: onChange))
    }
    let control = Toggle(sources: sources, isOn: \.checked) {
      if let title = node.text { Text(title) }
    }
    #if os(macOS)
      control.toggleStyle(.checkbox)
    #else
      control.toggleStyle(EweCheckboxStyle())
    #endif
  }
}

private struct EweCheckboxStyle: ToggleStyle {
  func makeBody(configuration: Configuration) -> some View {
    let symbol =
      configuration.isMixed
      ? "minus.square.fill" : (configuration.isOn ? "checkmark.square.fill" : "square")
    Button {
      configuration.isOn = configuration.isMixed || !configuration.isOn
    } label: {
      HStack {
        Image(systemName: symbol)
        configuration.label
      }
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
      .command, .rangeSlider,
    ].contains(kind),
      case .text(let name) = props[.id] {
      return .namedControl(kind, name)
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
#if canImport(UIKit)
  import UIKit
  @MainActor public final class SystemCommandHost: CommandHost {
    private let presenter: () -> UIViewController?
    public init(presenter: @escaping () -> UIViewController?) { self.presenter = presenter }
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
