#if os(iOS)
  import SwiftUI

  private struct ToggleAppearanceKey: EnvironmentKey {
    static let defaultValue: (@MainActor @Sendable (ColorScheme) -> Void)? = nil
  }

  private struct ToggleDesignStyleKey: EnvironmentKey {
    static let defaultValue: (@MainActor @Sendable (EweDesignStyle) -> Void)? = nil
  }

  public extension EnvironmentValues {
    var eweToggleAppearance: (@MainActor @Sendable (ColorScheme) -> Void)? {
      get { self[ToggleAppearanceKey.self] }
      set { self[ToggleAppearanceKey.self] = newValue }
    }

    var eweToggleDesignStyle: (@MainActor @Sendable (EweDesignStyle) -> Void)? {
      get { self[ToggleDesignStyleKey.self] }
      set { self[ToggleDesignStyleKey.self] = newValue }
    }
  }

  extension NodeRecord {
    var isEnabled: Bool { props[.enabled] != .bool(false) }
    var label: String { props[.a11yLabel]?.description ?? text ?? "" }
    var value: String { props[.value]?.description ?? "" }
    var isChecked: Bool { props[.checked] == .bool(true) }
  }

  @MainActor extension EweScreen {
    func rootNavigation(_ root: NodeRecord) -> AnyView? {
      let containers = records(root)
      for container in containers {
        let descendants = records(container)
        let candidates = descendants.count == 1 ? [container, descendants[0]] : [container]
        guard let page = candidates.first(where: {
          $0.kind == .stack && records($0).contains(where: { $0.kind == .navigationTitle })
        }) else { continue }
        let siblings = containers.filter { $0 !== container }
        let content = siblings.flatMap { sibling -> [NodeRecord] in
          let children = records(sibling)
          if sibling.kind == .stack, children.count == 1, let child = children.first,
            [NodeKind.listFooter, .modal, .confirmationDialog].contains(child.kind)
          {
            return [child]
          }
          return [sibling]
        }
        return AnyView(
          navigation(page, supplemental: content)
            .modifier(NodeLanguage(node: page))
            .modifier(NodeLanguage(node: container))
            .modifier(NodeLanguage(node: root)))
      }
      return nil
    }

    private func navigation(_ page: NodeRecord, supplemental: [NodeRecord]) -> some View {
      EweNavigationPage(screen: self, page: page, supplemental: supplemental)
    }

    func presentation(_ node: NodeRecord) -> AnyView? {
      let children = records(node)
      if node.kind == .stack, children.contains(where: { $0.kind == .navigationTitle }) {
        return AnyView(navigation(node, supplemental: []))
      }
      switch node.kind {
      case .segmentedControl:
        let classes = node.props[.utilityClasses]?.description ?? ""
        if classes.split(whereSeparator: { $0.isWhitespace }).contains("picker-tabs") {
          return nil
        }
        return AnyView(EweSegmentedControl(screen: self, node: node, options: children))
      case .insetList:
        return AnyView(EweInsetList(screen: self, node: node, footer: nil))
      case .checklistRow:
        return AnyView(EweChecklistRow(screen: self, node: node, children: children))
      case .listFooter:
        return AnyView(EweListFooter(node: node)
          .frame(maxWidth: .infinity, alignment: .leading)
          .padding(.horizontal)
          .padding(.bottom, 12))
      case .confirmationDialog:
        return AnyView(EweConfirmationDialog(screen: self, node: node).id(node.identity))
      default:
        return nil
      }
    }

    fileprivate func actionButton(_ node: NodeRecord, role: ButtonRole? = nil) -> some View {
      Button(node.text ?? "", role: role) { sendTap(node) }
        .modifier(EweNodeStyle(theme: theme, node: node))
        .disabled(!node.isEnabled)
        .accessibilityLabel(node.label)
    }

    fileprivate func sendTap(_ node: NodeRecord) {
      let classes = node.props[.utilityClasses]?.description ?? ""
      let isCopy = classes.split(whereSeparator: { $0.isWhitespace }).contains("clipboard-copy-value")
      let value = node.value
      if isCopy {
        bridge.send(.tap, node: node.id, value: value) {
          EweScreen.writePasteboard(value)
        }
      } else {
        bridge.send(.tap, node: node.id, value: value)
      }
    }

    fileprivate func presentationContent(_ node: NodeRecord) -> [NodeRecord] {
      records(node).flatMap { $0.kind == .stack ? records($0) : [$0] }
    }
  }

  @MainActor private struct EweNavigationPage: View {
    let screen: EweScreen
    let page: NodeRecord
    let supplemental: [NodeRecord]
    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.horizontalSizeClass) private var horizontalSizeClass
    @Environment(\.eweDesignStyle) private var designStyle
    @Environment(\.eweToggleAppearance) private var toggleAppearance
    @Environment(\.eweToggleDesignStyle) private var toggleDesignStyle

    private func findBackButton(in nodes: [NodeRecord]) -> NodeRecord? {
      for node in nodes {
        if node.kind == .toolbarButton, node.props[.id]?.description == "panel-back" {
          return node
        }
        if let found = findBackButton(in: screen.records(node)) {
          return found
        }
      }
      return nil
    }

    var body: some View {
      let children = screen.records(page) + supplemental
      let title = children.first { $0.kind == .navigationTitle }
      let count = children.first { $0.kind == .listFooter }
      let hasList = children.contains { $0.kind == .insetList }
      let backButton = findBackButton(in: children)
      let controls = children.filter {
        $0.kind != .navigationTitle && $0.kind != .toolbarButton
          && (!hasList || $0.kind != .listFooter)
      }
      let classes = page.props[.utilityClasses]?.description ?? ""
      let style = screen.theme.resolve(
        classes, dark: colorScheme == .dark, compact: horizontalSizeClass == .compact)
      NavigationStack {
        ZStack {
          EweTheme.iosSurfaceBackground(
            .canvas, designStyle: designStyle, dark: colorScheme == .dark
          ).ignoresSafeArea()
          let pageSpacing =
            horizontalSizeClass == .compact && !hasList
            ? min(style.gap ?? 10, 10)
            : (style.gap ?? 0)
          let pagePadding: EdgeInsets =
            hasList
            ? EdgeInsets()
            : (horizontalSizeClass == .compact
              ? EdgeInsets(
                top: min(style.padding.top, 8),
                leading: style.padding.leading > 0 ? style.padding.leading : 16,
                bottom: style.padding.bottom,
                trailing: style.padding.trailing > 0 ? style.padding.trailing : 16)
              : style.padding.swiftUI)
          EweColumn(nodes: controls, alignment: .leading, spacing: pageSpacing) { child in
            if child.kind == .insetList {
              EweInsetList(screen: screen, node: child, footer: count)
            } else {
              EweScreen.RecordView(screen: screen, n: child)
            }
          }
          .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
          .padding(pagePadding)
        }
        .navigationTitle(title?.text ?? "")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
          if let backButton {
            ToolbarItem(placement: .navigationBarLeading) {
              Button {
                screen.sendTap(backButton)
              } label: {
                HStack(spacing: 4) {
                  Image(systemName: "chevron.left")
                    .font(.body.weight(.semibold))
                  Text(backButton.text ?? "Back")
                }
              }
              .accessibilityIdentifier(backButton.props[.id]?.description ?? "panel-back")
            }
            if let titleText = title?.text, !titleText.isEmpty {
              ToolbarItem(placement: .principal) {
                Text(titleText)
                  .font(.headline)
                  .lineLimit(1)
                  .accessibilityIdentifier("panel-title")
                  .accessibilityAddTraits(.isHeader)
              }
            }
          }
          ToolbarItemGroup(placement: .primaryAction) {
            ForEach(children.filter { $0.kind == .toolbarButton && $0 !== backButton }, id: \.identity) { action in
              EweToolbarButton(node: action) { screen.sendTap(action) }
                .modifier(EweNodeStyle(theme: screen.theme, node: action))
            }
            if let toggleDesignStyle {
              Button {
                toggleDesignStyle(designStyle)
              } label: {
                Text(designStyle == .appleIOS ? "iOS" : "GPUIKit")
                  .font(.caption.weight(.semibold))
              }
              .accessibilityIdentifier("ewe-design-style-toggle")
              .accessibilityLabel(
                designStyle == .appleIOS
                  ? "Switch to GPUIKit style" : "Switch to Apple iOS style")
            }
            if let toggleAppearance {
              Button {
                toggleAppearance(colorScheme)
              } label: {
                Image(systemName: colorScheme == .dark ? "sun.max" : "moon")
              }
              .accessibilityIdentifier("ewe-appearance-toggle")
              .accessibilityLabel(colorScheme == .dark ? "Switch to light mode" : "Switch to dark mode")
            }
          }
        }
      }
      .eweLayerHost()
    }
  }

  @MainActor private struct EweInsetList: View {
    let screen: EweScreen
    let node: NodeRecord
    let footer: NodeRecord?
    var body: some View {
      List {
        Section {
          ForEach(screen.records(node), id: \.identity) { child in
            EweScreen.RecordView(screen: screen, n: child)
          }
        } footer: {
          if let footer {
            EweListFooter(node: footer)
              .modifier(EweNodeStyle(theme: screen.theme, node: footer))
          }
        }
      }
      .listStyle(.insetGrouped)
    }
  }

  @MainActor private struct EweSegmentedControl: View {
    let screen: EweScreen
    let node: NodeRecord
    let options: [NodeRecord]
    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.eweDesignStyle) private var designStyle

    private enum TabVisualStyle {
      case standard, underline, pill, outline, segmented, folder, dynamic
    }

    @MainActor private struct TabItem: Identifiable {
      let raw: NodeRecord
      let trigger: NodeRecord
      let faces: [NodeRecord]
      let classes: Set<String>

      nonisolated var id: UInt32 { trigger.id }
      nonisolated var scrollId: UInt32 { trigger.id }
      var isSelected: Bool { trigger.isChecked }
      var isEnabled: Bool { trigger.isEnabled }
      var title: String { trigger.text ?? trigger.label }
      var a11yLabel: String { trigger.label.isEmpty ? title : trigger.label }
      var accessibilityId: String { trigger.props[.id]?.description ?? "ewe-node-\(trigger.id)" }
      var isRich: Bool { !faces.isEmpty }
    }

    private var isDark: Bool { colorScheme == .dark }
    private var isApple: Bool { designStyle == .appleIOS }

    private var iosAccent: Color {
      EweTheme.color(isDark ? "#0A84FF" : "#007AFF") ?? Color.accentColor
    }
    private var iosCardBg: Color {
      EweTheme.color(isDark ? "#1C1C1E" : "#FAF9FB") ?? Color(uiColor: .secondarySystemGroupedBackground)
    }
    private var iosTrackBg: Color {
      EweTheme.color(isDark ? "#2C2C2E" : "#E8E8ED") ?? Color(uiColor: .tertiarySystemFill)
    }
    private var iosActiveThumb: Color {
      EweTheme.color(isDark ? "#48484A" : "#FAF9FB") ?? Color(uiColor: .systemBackground)
    }
    private var iosPrimaryText: Color {
      EweTheme.color(isDark ? "#F5F5F7" : "#1C1C1E") ?? Color(uiColor: .label)
    }
    private var iosSecondaryText: Color {
      EweTheme.color(isDark ? "#98989D" : "#636366") ?? Color(uiColor: .secondaryLabel)
    }
    private var iosHairline: Color {
      EweTheme.color(isDark ? "#38383A" : "#E5E5EA") ?? Color(uiColor: .separator)
    }
    private var iosPillActiveBg: Color {
      isDark
        ? Color(.sRGB, red: 10.0 / 255.0, green: 132.0 / 255.0, blue: 1.0, opacity: 0.22)
        : Color(.sRGB, red: 0.0, green: 122.0 / 255.0, blue: 1.0, opacity: 0.14)
    }

    private func unwrapItems() -> [TabItem] {
      options.map { child in
        let childClasses = Set(
          (child.props[.utilityClasses]?.description ?? "")
            .split(whereSeparator: { $0.isWhitespace })
            .map(String.init))
        if child.kind == .stack, childClasses.contains("button-with-content") {
          let sub = screen.records(child)
          let trigger =
            sub.first {
              $0.kind == .button
                && ($0.props[.utilityClasses]?.description
                  .split(whereSeparator: { $0.isWhitespace })
                  .contains("button-with-content-trigger") == true)
            }
            ?? sub.first { $0.kind == .button }
            ?? child
          let faces = sub.filter { $0 !== trigger }
          let triggerClasses = Set(
            (trigger.props[.utilityClasses]?.description ?? "")
              .split(whereSeparator: { $0.isWhitespace })
              .map(String.init))
          return TabItem(raw: child, trigger: trigger, faces: faces, classes: triggerClasses)
        }
        return TabItem(raw: child, trigger: child, faces: [], classes: childClasses)
      }
    }

    private func resolveVisualStyle(
      containerClasses: Set<String>, items: [TabItem]
    ) -> TabVisualStyle {
      let allClasses = items.reduce(into: containerClasses) { acc, item in
        acc.formUnion(item.classes)
      }
      if allClasses.contains("tab-editable") {
        return .dynamic
      }
      if allClasses.contains("tab-underline") || allClasses.contains("kit-tabs-gallery-underline") {
        return .underline
      }
      if allClasses.contains("tab-pill") || allClasses.contains("kit-tabs-gallery-pill") {
        return .pill
      }
      if allClasses.contains("tab-outline") || allClasses.contains("kit-tabs-gallery-outline") {
        return .outline
      }
      if allClasses.contains("tab-folder") {
        return .folder
      }
      if allClasses.contains("tab-segmented") {
        return .segmented
      }
      return .standard
    }

    private func shouldUseScrollable(
      containerClasses: Set<String>, items: [TabItem]
    ) -> Bool {
      let hasFillClass =
        containerClasses.contains("tab-fill-strip")
        || items.contains { $0.classes.contains("tab-fill") }
      if hasFillClass { return false }
      if items.count > 3 { return true }
      if containerClasses.contains("tab-scroll") || containerClasses.contains("tab-scroll-strip") {
        return true
      }
      if items.count == 3 {
        if items.contains(where: \.isRich) { return true }
        if items.contains(where: { $0.title.count > 12 }) { return true }
        if items.reduce(0, { $0 + max($1.title.count, 4) }) > 28 { return true }
      } else if items.count == 2 {
        if items.contains(where: { $0.title.count > 18 }) { return true }
      }
      return false
    }

    private func containsNamedDescendant(in record: NodeRecord) -> Bool {
      if let id = record.props[.id]?.description, !id.isEmpty { return true }
      return screen.records(record).contains { containsNamedDescendant(in: $0) }
    }

    var body: some View {
      let items = unwrapItems()
      let containerClasses = Set(
        (node.props[.utilityClasses]?.description ?? "")
          .split(whereSeparator: { $0.isWhitespace })
          .map(String.init))
      let isNativeSegmented =
        containerClasses.isEmpty
        && items.allSatisfy { $0.classes.isEmpty && !$0.isRich }
      if isNativeSegmented {
        Picker(node.label, selection: Binding(
          get: { options.first(where: \.isChecked)?.id },
          set: { id in
            if let action = options.first(where: { $0.id == id }), action.isEnabled {
              screen.sendTap(action)
            }
          }
        )) {
          ForEach(options, id: \.identity) { option in
            Text(option.text ?? "").accessibilityLabel(option.label)
              .modifier(EweNodeStyle(theme: screen.theme, node: option))
              .tag(Optional(option.id))
              .disabled(!option.isEnabled)
          }
        }
        .pickerStyle(.segmented)
        .labelsHidden()
        .disabled(!node.isEnabled)
        .accessibilityIdentifier(node.props[.id]?.description ?? "ewe-node-\(node.id)")
      } else {
        styledTabStrip(items: items, containerClasses: containerClasses)
      }
    }

    @ViewBuilder
    private func styledTabStrip(items: [TabItem], containerClasses: Set<String>) -> some View {
      let visualStyle = resolveVisualStyle(containerClasses: containerClasses, items: items)
      let scrollable = shouldUseScrollable(containerClasses: containerClasses, items: items)
      let selectedScrollId = items.first(where: \.isSelected)?.scrollId
      let spacing: CGFloat = {
        if isApple {
          switch visualStyle {
          case .pill, .outline, .dynamic: return 8
          case .segmented, .folder, .underline, .standard: return 0
          }
        }
        switch visualStyle {
        case .pill, .outline, .dynamic: return 8
        case .segmented, .folder, .underline, .standard: return 4
        }
      }()
      let showDivider =
        isApple
        ? (visualStyle == .standard || visualStyle == .underline)
        : (visualStyle == .underline || visualStyle == .folder)
      let isSegmentedTrack = visualStyle == .segmented || (!isApple && visualStyle == .dynamic)

      VStack(alignment: .leading, spacing: 0) {
        if scrollable {
          ScrollViewReader { proxy in
            ScrollView(.horizontal, showsIndicators: false) {
              HStack(spacing: spacing) {
                ForEach(Array(items.enumerated()), id: \.element.id) { index, item in
                  if isApple && (visualStyle == .segmented || visualStyle == .folder),
                    index > 0, !item.isSelected, !items[index - 1].isSelected
                  {
                    Rectangle()
                      .fill(iosHairline)
                      .frame(width: 1, height: visualStyle == .segmented ? 18 : 16)
                  }
                  tabItemView(item, style: visualStyle, scrollable: true)
                    .id(item.scrollId)
                }
              }
              .padding(isSegmentedTrack ? 3 : 0)
              .padding(.leading, isApple && visualStyle == .folder ? 6 : 0)
              .padding(.top, isApple && visualStyle == .folder ? 6 : 0)
              .padding(.trailing, 24)
            }
            .environment(\.eweInsideHorizontalScroll, true)
            .onAppear {
              if let selectedScrollId, selectedScrollId != items.first?.scrollId {
                proxy.scrollTo(selectedScrollId, anchor: .center)
              }
            }
            .onChange(of: selectedScrollId) { _, newValue in
              guard let target = newValue else { return }
              withAnimation(.easeInOut(duration: 0.22)) {
                proxy.scrollTo(target, anchor: .center)
              }
            }
          }
          .background(trackBackground(for: visualStyle))
        } else {
          HStack(spacing: spacing) {
            ForEach(Array(items.enumerated()), id: \.element.id) { index, item in
              if isApple && visualStyle == .segmented,
                index > 0, !item.isSelected, !items[index - 1].isSelected
              {
                Rectangle()
                  .fill(iosHairline)
                  .frame(width: 1, height: 18)
              }
              tabItemView(item, style: visualStyle, scrollable: false)
            }
          }
          .padding(isSegmentedTrack ? 3 : 0)
          .frame(maxWidth: .infinity)
          .background(trackBackground(for: visualStyle))
        }
        if showDivider {
          Rectangle()
            .fill(isApple ? iosHairline : Color(uiColor: .separator).opacity(0.45))
            .frame(height: isApple ? 0.5 : 1)
        }
      }
      .clipShape(
        RoundedRectangle(
          cornerRadius: isApple && visualStyle == .underline ? 12 : 0,
          style: .continuous))
      .frame(maxWidth: .infinity, alignment: .leading)
      .disabled(!node.isEnabled)
      .accessibilityIdentifier(node.props[.id]?.description ?? "ewe-node-\(node.id)")
    }

    @ViewBuilder
    private func trackBackground(for visualStyle: TabVisualStyle) -> some View {
      if isApple {
        switch visualStyle {
        case .segmented:
          RoundedRectangle(cornerRadius: 10, style: .continuous)
            .fill(iosTrackBg)
        case .standard, .underline:
          iosCardBg
        case .folder:
          iosTrackBg
        case .pill, .outline, .dynamic:
          Color.clear
        }
      } else if visualStyle == .segmented || visualStyle == .dynamic {
        RoundedRectangle(cornerRadius: 10, style: .continuous)
          .fill(
            colorScheme == .dark
              ? Color(uiColor: .tertiarySystemFill)
              : Color(uiColor: .secondarySystemFill))
      } else {
        Color.clear
      }
    }

    private func labelColor(for item: TabItem, style: TabVisualStyle) -> Color {
      if !item.isEnabled {
        return isApple ? iosSecondaryText.opacity(0.6) : Color(uiColor: .secondaryLabel)
      }
      if isApple {
        if item.isSelected {
          switch style {
          case .standard, .underline, .pill, .outline, .dynamic:
            return iosAccent
          case .segmented, .folder:
            return iosPrimaryText
          }
        }
        switch style {
        case .outline, .dynamic:
          return iosPrimaryText
        case .standard, .underline, .pill, .segmented, .folder:
          return iosSecondaryText
        }
      }
      if item.isSelected {
        switch style {
        case .pill:
          return colorScheme == .dark ? .black : .white
        case .underline, .outline, .segmented, .folder, .standard, .dynamic:
          return Color(uiColor: .label)
        }
      }
      return Color(uiColor: .secondaryLabel)
    }

    @ViewBuilder
    private func itemBackground(for item: TabItem, style: TabVisualStyle) -> some View {
      if isApple {
        switch style {
        case .pill:
          Capsule()
            .fill(item.isSelected ? iosPillActiveBg : iosTrackBg)
        case .outline:
          RoundedRectangle(cornerRadius: 10, style: .continuous)
            .fill(item.isSelected ? iosPillActiveBg : iosCardBg)
            .overlay(
              RoundedRectangle(cornerRadius: 10, style: .continuous)
                .stroke(item.isSelected ? iosAccent : iosHairline, lineWidth: 1))
        case .dynamic:
          RoundedRectangle(cornerRadius: 10, style: .continuous)
            .fill(item.isSelected ? iosPillActiveBg : iosTrackBg)
            .overlay(
              RoundedRectangle(cornerRadius: 10, style: .continuous)
                .stroke(item.isSelected ? iosAccent.opacity(0.4) : iosHairline, lineWidth: 0.75))
        case .segmented:
          if item.isSelected {
            RoundedRectangle(cornerRadius: 8, style: .continuous)
              .fill(iosActiveThumb)
              .overlay(
                RoundedRectangle(cornerRadius: 8, style: .continuous)
                  .stroke(
                    isDark ? Color.white.opacity(0.08) : Color.black.opacity(0.05),
                    lineWidth: 0.5))
              .shadow(color: Color.black.opacity(isDark ? 0.35 : 0.12), radius: 2, y: 1)
          } else {
            Color.clear
          }
        case .folder:
          let shape = UnevenRoundedRectangle(
            topLeadingRadius: 10, bottomLeadingRadius: 0, bottomTrailingRadius: 0, topTrailingRadius: 10,
            style: .continuous)
          if item.isSelected {
            shape.fill(iosCardBg)
          } else {
            Color.clear
          }
        case .standard, .underline:
          Color.clear
        }
      } else {
        switch style {
        case .pill:
          if item.isSelected {
            Capsule().fill(Color(uiColor: .label))
          } else {
            Capsule().fill(Color.clear)
          }
        case .outline:
          if item.isSelected {
            RoundedRectangle(cornerRadius: 8, style: .continuous)
              .fill(Color(uiColor: .secondarySystemGroupedBackground))
              .overlay(
                RoundedRectangle(cornerRadius: 8, style: .continuous)
                  .stroke(Color(uiColor: .separator), lineWidth: 1))
          } else {
            RoundedRectangle(cornerRadius: 8, style: .continuous)
              .stroke(Color(uiColor: .separator).opacity(0.45), lineWidth: 1)
          }
        case .segmented, .dynamic:
          if item.isSelected {
            RoundedRectangle(cornerRadius: 8, style: .continuous)
              .fill(
                colorScheme == .dark
                  ? Color(uiColor: .secondarySystemBackground)
                  : Color(uiColor: .systemBackground))
              .shadow(color: Color.black.opacity(colorScheme == .dark ? 0.25 : 0.1), radius: 2, y: 1)
          } else {
            Color.clear
          }
        case .folder:
          let shape = UnevenRoundedRectangle(
            topLeadingRadius: 8, bottomLeadingRadius: 0, bottomTrailingRadius: 0, topTrailingRadius: 8,
            style: .continuous)
          if item.isSelected {
            shape
              .fill(
                colorScheme == .dark
                  ? Color(uiColor: .secondarySystemBackground)
                  : Color(uiColor: .systemBackground))
              .overlay(shape.stroke(Color(uiColor: .separator).opacity(0.6), lineWidth: 1))
          } else {
            Color.clear
          }
        case .standard:
          if item.isSelected {
            RoundedRectangle(cornerRadius: 8, style: .continuous)
              .fill(Color(uiColor: .secondarySystemFill))
          } else {
            Color.clear
          }
        case .underline:
          Color.clear
        }
      }
    }

    @ViewBuilder
    private func tabItemView(
      _ item: TabItem, style: TabVisualStyle, scrollable: Bool
    ) -> some View {
      let fg = labelColor(for: item, style: style)
      let indicatorColor = isApple ? iosAccent : Color(uiColor: .label)
      let hasNamedChild =
        item.isRich && item.faces.contains { containsNamedDescendant(in: $0) }
      let faceContent = VStack(spacing: 0) {
        Group {
          if item.isRich {
            HStack(alignment: .center, spacing: 6) {
              ForEach(item.faces, id: \.renderIdentity) { face in
                EweScreen.RecordView(screen: screen, n: face)
              }
            }
          } else {
            Text(item.title)
              .font(.subheadline.weight(item.isSelected ? .semibold : .regular))
              .lineLimit(1)
              .truncationMode(.tail)
          }
        }
        .foregroundStyle(fg)
        .fixedSize(horizontal: scrollable, vertical: false)
        .padding(.horizontal, 14)
        .frame(
          minWidth: scrollable ? 88 : 0,
          maxWidth: scrollable ? nil : .infinity,
          minHeight: style == .segmented ? 38 : 44,
          alignment: .center)

        if isApple && style == .standard {
          UnevenRoundedRectangle(
            topLeadingRadius: 2.5, bottomLeadingRadius: 0, bottomTrailingRadius: 0, topTrailingRadius: 2.5,
            style: .continuous)
            .fill(item.isSelected ? indicatorColor : Color.clear)
            .frame(height: 2.5)
            .padding(.horizontal, 14)
        } else if style == .underline {
          Rectangle()
            .fill(item.isSelected ? indicatorColor : Color.clear)
            .frame(height: isApple ? 2 : 2.5)
        }
      }
      .background(itemBackground(for: item, style: style))
      .contentShape(Rectangle())
      .opacity(item.isEnabled ? 1.0 : 0.55)

      if hasNamedChild {
        faceContent
          .onTapGesture {
            if item.isEnabled {
              screen.sendTap(item.trigger)
            }
          }
          .disabled(!item.isEnabled)
          .accessibilityElement(children: .contain)
          .accessibilityAction {
            if item.isEnabled {
              screen.sendTap(item.trigger)
            }
          }
          .accessibilityIdentifier(item.accessibilityId)
          .accessibilityLabel(item.a11yLabel)
          .accessibilityAddTraits(item.isSelected ? [.isButton, .isSelected] : .isButton)
          .accessibilityRemoveTraits(item.isSelected ? [] : .isSelected)
      } else {
        Button {
          if item.isEnabled {
            screen.sendTap(item.trigger)
          }
        } label: {
          faceContent
        }
        .buttonStyle(.plain)
        .disabled(!item.isEnabled)
        .accessibilityIdentifier(item.accessibilityId)
        .accessibilityLabel(item.a11yLabel)
        .accessibilityAddTraits(item.isSelected ? .isSelected : [])
        .accessibilityRemoveTraits(item.isSelected ? [] : .isSelected)
      }
    }
  }

  @MainActor private struct EweChecklistRow: View {
    let screen: EweScreen
    let node: NodeRecord
    let children: [NodeRecord]
    var body: some View {
      let status = children.first { $0.kind == .checkmarkButton }
      let delete = children.first { $0.kind == .destructiveButton }
      return HStack(alignment: .firstTextBaseline, spacing: 12) {
        if let status {
          EweCheckmarkButton(node: status, checked: node.isChecked) { screen.sendTap(status) }
          .modifier(EweNodeStyle(theme: screen.theme, node: status))
        }
        ForEach(children.filter { $0.kind != .checkmarkButton && $0.kind != .destructiveButton },
          id: \.identity) { child in
          EweScreen.RecordView(screen: screen, n: child)
            .strikethrough(node.isChecked && child.kind == .text)
        }
      }
      .disabled(!node.isEnabled)
      .swipeActions(edge: .trailing, allowsFullSwipe: false) {
        if let delete {
          screen.actionButton(delete).tint(.red)
        }
      }
      .accessibilityActions {
        if let delete { screen.actionButton(delete) }
      }
    }
  }

  @MainActor private struct EweConfirmationDialog: View {
    let screen: EweScreen
    let node: NodeRecord
    @State private var presented = false
    var body: some View {
      let controls = screen.presentationContent(node)
      let title = controls.first { $0.kind == .sheetTitle }?.text ?? ""
      Color.clear.frame(width: 0, height: 0)
        .onAppear { presented = true }
        .alert(title, isPresented: $presented) {
          ForEach(controls.filter { $0.kind == .destructiveButton || $0.kind == .submitButton || $0.kind == .button }, id: \.identity) { action in
            screen.actionButton(action, role: action.kind == .destructiveButton ? .destructive : nil)
          }
          if let cancel = controls.first(where: { $0.kind == .cancelButton }) {
            screen.actionButton(cancel, role: .cancel)
          }
        } message: {
          ForEach(controls.filter { $0.kind == .text || $0.kind == .listFooter }, id: \.identity) { child in
            Text(child.text ?? "")
          }
        }
    }
  }
#endif
