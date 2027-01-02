#if os(iOS)
  import EweWire
  import SwiftUI

  @MainActor extension EweScreen {
    /// Intercept Calendar cards, multi-month wrappers, and month/year pickers in Apple iOS style.
    func iosCalendarView(_ node: NodeRecord) -> AnyView? {
      let classes = node.props[.utilityClasses]?.description ?? ""
      let tokens = classes.split(whereSeparator: { $0.isWhitespace })
      if node.kind == .scroll, tokens.contains("kit-calendar-scroll") {
        if let calendarNode = records(node).first(where: { child in
          (child.props[.utilityClasses]?.description ?? "")
            .split(whereSeparator: { $0.isWhitespace })
            .contains("kit-calendar")
        }) {
          return AnyView(EweIOSCalendarCard(screen: self, node: calendarNode))
        }
      }
      if node.kind == .stack, tokens.contains("kit-calendar") {
        return AnyView(EweIOSCalendarCard(screen: self, node: node))
      }
      if node.kind == .stack, tokens.contains("kit-calendar-picker") {
        return AnyView(
          EweCalendarWheelPicker(screen: self, node: node, standalone: true))
      }
      return nil
    }
  }

  /// Authentic Apple iOS Calendar card with 7-column day grid, vertical multi-month stacking,
  /// and native SwiftUI drum-wheel month/year selection.
  @MainActor struct EweIOSCalendarCard: View {
    let screen: EweScreen
    let node: NodeRecord
    @Environment(\.colorScheme) private var colorScheme

    private var isDark: Bool { colorScheme == .dark }
    private var cardBg: Color {
      EweTheme.color(isDark ? "#1C1C1E" : "#FAF9FB")
        ?? Color(uiColor: .secondarySystemGroupedBackground)
    }
    private var hairline: Color {
      EweTheme.color(isDark ? "#38383A" : "#E5E5EA") ?? Color(uiColor: .separator)
    }
    private var primaryText: Color {
      EweTheme.color(isDark ? "#F5F5F7" : "#1C1C1E") ?? Color(uiColor: .label)
    }
    private var secondaryText: Color {
      EweTheme.color(isDark ? "#98989D" : "#636366") ?? Color(uiColor: .secondaryLabel)
    }
    private var iosAccent: Color {
      EweTheme.color(isDark ? "#0A84FF" : "#007AFF") ?? Color.accentColor
    }
    private var pillActiveBg: Color {
      isDark
        ? Color(.sRGB, red: 10.0 / 255.0, green: 132.0 / 255.0, blue: 1.0, opacity: 0.22)
        : Color(.sRGB, red: 0.0, green: 122.0 / 255.0, blue: 1.0, opacity: 0.14)
    }
    private var chevronBg: Color {
      EweTheme.color(isDark ? "#2C2C2E" : "#F2F2F7") ?? Color(uiColor: .tertiarySystemFill)
    }

    private func classTokens(of record: NodeRecord) -> Set<String> {
      Set(
        (record.props[.utilityClasses]?.description ?? "")
          .split(whereSeparator: { $0.isWhitespace })
          .map(String.init))
    }

    private func unwrapTrigger(_ record: NodeRecord) -> NodeRecord {
      let tokens = classTokens(of: record)
      if record.kind == .stack, tokens.contains("button-with-content") {
        let sub = screen.records(record)
        return sub.first(where: {
          $0.kind == .button
            && classTokens(of: $0).contains("button-with-content-trigger")
        }) ?? sub.first(where: { $0.kind == .button }) ?? record
      }
      return record
    }

    private func collectButtons(in record: NodeRecord) -> [NodeRecord] {
      let tokens = classTokens(of: record)
      if record.kind == .button {
        return [record]
      }
      if record.kind == .stack, tokens.contains("button-with-content") {
        return [unwrapTrigger(record)]
      }
      return screen.records(record).flatMap { collectButtons(in: $0) }
    }

    private func collectTitles(in record: NodeRecord) -> [NodeRecord] {
      let tokens = classTokens(of: record)
      if record.kind == .text, tokens.contains("kit-calendar-title") {
        return [record]
      }
      return screen.records(record).flatMap { collectTitles(in: $0) }
    }

    private func collectMonths(in record: NodeRecord) -> [NodeRecord] {
      let tokens = classTokens(of: record)
      if record.kind == .stack, tokens.contains("kit-calendar-month") {
        return [record]
      }
      return screen.records(record).flatMap { collectMonths(in: $0) }
    }

    private func sendTap(_ trigger: NodeRecord) {
      guard trigger.isEnabled,
        trigger.actions[.tap] != nil,
        screen.store.record(trigger.id) != nil
      else { return }
      screen.bridge.send(.tap, node: trigger.id, value: trigger.value)
    }

    var body: some View {
      let children = screen.records(node)
      let navNode = children.first { classTokens(of: $0).contains("kit-calendar-nav") }
      let pickerNode = children.first { classTokens(of: $0).contains("kit-calendar-picker") }
      let gridsNode = children.first { classTokens(of: $0).contains("kit-calendar-grids") }
      let months = gridsNode.map { collectMonths(in: $0) } ?? collectMonths(in: node)
      let navChildren = navNode.map { screen.records($0) } ?? []
      let selectorsNode = navChildren.first { classTokens(of: $0).contains("kit-calendar-selectors") }
      let selectorButtons = selectorsNode.map { collectButtons(in: $0) } ?? []
      let multiTitles = selectorsNode.map { collectTitles(in: $0) } ?? []
      let arrowTriggers: [NodeRecord] = navChildren.compactMap { child in
        let tokens = classTokens(of: child)
        guard !tokens.contains("kit-calendar-selectors") else { return nil }
        let trigger = unwrapTrigger(child)
        return trigger.kind == .button ? trigger : nil
      }
      let prevButton = arrowTriggers.first
      let nextButton = arrowTriggers.count > 1 ? arrowTriggers.last : nil
      let cardId = node.props[.id]?.description ?? "ewe-node-\(node.id)"

      VStack(alignment: .leading, spacing: 12) {
        if navNode != nil {
          navigationHeader(
            prevButton: prevButton,
            nextButton: nextButton,
            selectorButtons: selectorButtons,
            multiTitles: multiTitles)
        }

        if let pickerNode {
          EweCalendarWheelPicker(screen: screen, node: pickerNode, standalone: false)
        } else {
          VStack(alignment: .leading, spacing: 16) {
            ForEach(Array(months.enumerated()), id: \.element.id) { index, monthNode in
              if index > 0 {
                Rectangle()
                  .fill(hairline)
                  .frame(height: 0.5)
              }
              VStack(alignment: .leading, spacing: 8) {
                if index < multiTitles.count {
                  let titleNode = multiTitles[index]
                  let titleId = titleNode.props[.id]?.description ?? "ewe-node-\(titleNode.id)"
                  Text(titleNode.text ?? "")
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(primaryText)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(.horizontal, 4)
                    .accessibilityIdentifier(titleId)
                }
                EweIOSCalendarMonthGrid(screen: screen, node: monthNode)
              }
            }
          }
        }
      }
      .padding(14)
      .frame(maxWidth: .infinity, alignment: .leading)
      .background(
        RoundedRectangle(cornerRadius: 14, style: .continuous)
          .fill(cardBg)
      )
      .overlay(
        RoundedRectangle(cornerRadius: 14, style: .continuous)
          .stroke(hairline, lineWidth: 0.5)
      )
      .accessibilityElement(children: .contain)
      .accessibilityIdentifier(cardId)
    }

    @ViewBuilder
    private func navigationHeader(
      prevButton: NodeRecord?,
      nextButton: NodeRecord?,
      selectorButtons: [NodeRecord],
      multiTitles: [NodeRecord]
    ) -> some View {
      if !selectorButtons.isEmpty {
        HStack(spacing: 6) {
          HStack(spacing: 6) {
            ForEach(selectorButtons, id: \.id) { selector in
              let isOpen = selector.isChecked
              let selectorId = selector.props[.id]?.description ?? "ewe-node-\(selector.id)"
              let title = selector.text ?? selector.label
              Button {
                sendTap(selector)
              } label: {
                HStack(spacing: 4) {
                  Text(title)
                    .font(.subheadline.weight(.semibold))
                    .lineLimit(1)
                    .fixedSize(horizontal: true, vertical: false)
                  Image(systemName: isOpen ? "chevron.up" : "chevron.down")
                    .font(.system(size: 11, weight: .semibold))
                }
                .foregroundStyle(isOpen ? iosAccent : primaryText)
                .padding(.horizontal, 9)
                .padding(.vertical, 6)
                .background(
                  Capsule()
                    .fill(isOpen ? pillActiveBg : chevronBg)
                )
              }
              .buttonStyle(.plain)
              .disabled(!selector.isEnabled)
              .accessibilityIdentifier(selectorId)
              .accessibilityLabel(title)
              .accessibilityAddTraits(isOpen ? .isSelected : [])
              .accessibilityRemoveTraits(isOpen ? [] : .isSelected)
            }
          }

          Spacer(minLength: 4)

          HStack(spacing: 6) {
            if let prevButton {
              chevronButton(prevButton, systemName: "chevron.left")
            }
            if let nextButton {
              chevronButton(nextButton, systemName: "chevron.right")
            }
          }
        }
      } else {
        HStack(spacing: 8) {
          if let prevButton {
            chevronButton(prevButton, systemName: "chevron.left")
          }
          Spacer(minLength: 8)
          if let first = multiTitles.first?.text, let last = multiTitles.last?.text, !first.isEmpty {
            Text(first == last ? first : "\(first) – \(last)")
              .font(.footnote.weight(.medium))
              .foregroundStyle(secondaryText)
              .lineLimit(1)
              .minimumScaleFactor(0.85)
          }
          Spacer(minLength: 8)
          if let nextButton {
            chevronButton(nextButton, systemName: "chevron.right")
          }
        }
      }
    }

    @ViewBuilder
    private func chevronButton(_ trigger: NodeRecord, systemName: String) -> some View {
      let buttonId = trigger.props[.id]?.description ?? "ewe-node-\(trigger.id)"
      let label = trigger.label.isEmpty ? (systemName == "chevron.left" ? "Previous" : "Next") : trigger.label
      Button {
        sendTap(trigger)
      } label: {
        Image(systemName: systemName)
          .font(.system(size: 13, weight: .semibold))
          .foregroundStyle(trigger.isEnabled ? iosAccent : secondaryText.opacity(0.4))
          .frame(width: 32, height: 32)
          .background(Circle().fill(chevronBg))
          .contentShape(Circle())
      }
      .buttonStyle(.plain)
      .disabled(!trigger.isEnabled)
      .accessibilityIdentifier(buttonId)
      .accessibilityLabel(label)
    }
  }

  /// Seven-column Apple iOS Calendar month grid with equal column spacing and native day styling.
  @MainActor private struct EweIOSCalendarMonthGrid: View {
    let screen: EweScreen
    let node: NodeRecord
    @Environment(\.colorScheme) private var colorScheme

    private var isDark: Bool { colorScheme == .dark }
    private var primaryText: Color {
      EweTheme.color(isDark ? "#F5F5F7" : "#1C1C1E") ?? Color(uiColor: .label)
    }
    private var weekdayText: Color {
      EweTheme.color(isDark ? "#98989D" : "#8E8E93") ?? Color(uiColor: .secondaryLabel)
    }
    private var adjacentText: Color {
      EweTheme.color(isDark ? "#636366" : "#AEAEB2") ?? Color(uiColor: .tertiaryLabel)
    }
    private var iosAccent: Color {
      EweTheme.color(isDark ? "#0A84FF" : "#007AFF") ?? Color.accentColor
    }
    private var todayBg: Color {
      isDark
        ? Color(.sRGB, red: 10.0 / 255.0, green: 132.0 / 255.0, blue: 1.0, opacity: 0.22)
        : Color(.sRGB, red: 0.0, green: 122.0 / 255.0, blue: 1.0, opacity: 0.14)
    }
    private var rangeBg: Color {
      isDark
        ? Color(.sRGB, red: 10.0 / 255.0, green: 132.0 / 255.0, blue: 1.0, opacity: 0.20)
        : Color(.sRGB, red: 0.0, green: 122.0 / 255.0, blue: 1.0, opacity: 0.12)
    }

    private func classTokens(of record: NodeRecord) -> Set<String> {
      Set(
        (record.props[.utilityClasses]?.description ?? "")
          .split(whereSeparator: { $0.isWhitespace })
          .map(String.init))
    }

    var body: some View {
      let children = screen.records(node)
      let dayGrid = children.first { classTokens(of: $0).contains("calendar-day-grid") }
      let weekdayRow = children.first { $0 !== dayGrid }
      let weekdays = weekdayRow.map { screen.records($0) } ?? []
      let weekRows = dayGrid.map { screen.records($0) } ?? []
      let monthId = node.props[.id]?.description ?? "ewe-node-\(node.id)"

      VStack(spacing: 4) {
        if !weekdays.isEmpty {
          HStack(spacing: 0) {
            ForEach(weekdays, id: \.id) { weekday in
              Text(weekday.text ?? "")
                .font(.caption.weight(.semibold))
                .foregroundStyle(weekdayText)
                .frame(maxWidth: .infinity, minHeight: 26)
            }
          }
        }

        ForEach(weekRows, id: \.id) { row in
          let cells = screen.records(row)
          HStack(spacing: 0) {
            ForEach(cells, id: \.id) { cell in
              dayCell(cell)
            }
          }
        }
      }
      .frame(maxWidth: .infinity)
      .accessibilityElement(children: .contain)
      .accessibilityIdentifier(monthId)
    }

    @ViewBuilder
    private func dayCell(_ cell: NodeRecord) -> some View {
      let tokens = classTokens(of: cell)
      let cellId = cell.props[.id]?.description ?? "ewe-node-\(cell.id)"
      if cell.kind == .text || tokens.contains("calendar-adjacent") {
        Text(cell.text ?? "")
          .font(.callout)
          .foregroundStyle(adjacentText)
          .frame(maxWidth: .infinity, minHeight: 38)
          .accessibilityIdentifier(cellId)
      } else {
        let isSelected = cell.isChecked || tokens.contains("calendar-selected")
        let isToday = tokens.contains("calendar-today")
        let isInRange = tokens.contains("calendar-in-range")
        let isDisabled =
          !cell.isEnabled || tokens.contains("calendar-disabled") || cell.actions[.tap] == nil
        let dayText = cell.text ?? ""
        let a11yLabel = cell.label.isEmpty ? dayText : cell.label
        Button {
          guard !isDisabled,
            !cell.value.isEmpty,
            screen.store.record(cell.id) != nil
          else { return }
          screen.bridge.send(.tap, node: cell.id, value: cell.value)
        } label: {
          ZStack {
            if isInRange && !isSelected {
              RoundedRectangle(cornerRadius: 8, style: .continuous)
                .fill(rangeBg)
                .frame(height: 34)
            }
            if isSelected {
              Circle()
                .fill(iosAccent)
                .frame(width: 34, height: 34)
            } else if isToday && !isDisabled {
              Circle()
                .fill(todayBg)
                .frame(width: 34, height: 34)
            }
            Text(dayText)
              .font(.callout.weight(isSelected || (isToday && !isDisabled) ? .semibold : .regular))
              .foregroundStyle(
                isSelected
                  ? Color.white
                  : (isDisabled
                    ? adjacentText.opacity(0.65)
                    : (isToday ? iosAccent : primaryText)))
          }
          .frame(maxWidth: .infinity, minHeight: 38)
          .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .disabled(isDisabled)
        .accessibilityIdentifier(cellId)
        .accessibilityLabel(a11yLabel)
        .accessibilityAddTraits(isSelected ? .isSelected : [])
        .accessibilityRemoveTraits(isSelected ? [] : .isSelected)
      }
    }
  }

  /// Authentic Apple iOS 3D drum/wheel picker for Calendar month and year selection.
  @MainActor struct EweCalendarWheelPicker: View {
    private struct WheelOption: Identifiable, Hashable {
      let id: UInt32
      let accessibilityId: String
      let title: String
      let value: String
      let isSelected: Bool
      let isEnabled: Bool
      let hasTapAction: Bool
    }

    let screen: EweScreen
    let node: NodeRecord
    let standalone: Bool

    @Environment(\.colorScheme) private var colorScheme
    @State private var selectedNodeId: UInt32 = 0
    @State private var initialized = false

    private var isDark: Bool { colorScheme == .dark }
    private var cardBg: Color {
      EweTheme.color(isDark ? "#1C1C1E" : "#FAF9FB")
        ?? Color(uiColor: .secondarySystemGroupedBackground)
    }
    private var hairline: Color {
      EweTheme.color(isDark ? "#38383A" : "#E5E5EA") ?? Color(uiColor: .separator)
    }
    private var secondaryText: Color {
      EweTheme.color(isDark ? "#98989D" : "#636366") ?? Color(uiColor: .secondaryLabel)
    }
    private var iosAccent: Color {
      EweTheme.color(isDark ? "#0A84FF" : "#007AFF") ?? Color.accentColor
    }

    private func collectOptions(in record: NodeRecord) -> [WheelOption] {
      let children = screen.records(record)
      var results: [WheelOption] = []
      for child in children {
        if child.kind == .button {
          results.append(
            WheelOption(
              id: child.id,
              accessibilityId: child.props[.id]?.description ?? "ewe-node-\(child.id)",
              title: child.text ?? child.label,
              value: child.value,
              isSelected: child.isChecked,
              isEnabled: child.isEnabled,
              hasTapAction: child.actions[.tap] != nil))
        } else {
          results.append(contentsOf: collectOptions(in: child))
        }
      }
      return results
    }

    private func commit(_ option: WheelOption) {
      guard option.isEnabled,
        option.hasTapAction,
        screen.store.record(option.id) != nil
      else { return }
      screen.bridge.send(.tap, node: option.id, value: option.value)
    }

    var body: some View {
      let options = collectOptions(in: node)
      let activeOption = options.first(where: \.isSelected) ?? options.first
      let activeId = activeOption?.id ?? 0
      let pickerId = node.props[.id]?.description ?? "ewe-node-\(node.id)"
      let heading: String = {
        if let label = node.props[.a11yLabel]?.description, !label.isEmpty {
          return label
        }
        return options.count == 12 ? "Choose a month" : "Choose a year"
      }()

      let pickerBody = VStack(spacing: 0) {
        HStack {
          Text(heading)
            .font(.footnote.weight(.semibold))
            .foregroundStyle(secondaryText)
          Spacer(minLength: 8)
          Button("Done") {
            let target =
              options.first(where: { $0.id == selectedNodeId }) ?? activeOption
            if let target {
              commit(target)
            }
          }
          .font(.subheadline.weight(.semibold))
          .foregroundStyle(iosAccent)
          .buttonStyle(.plain)
          .accessibilityIdentifier("\(pickerId)-done")
        }
        .padding(.horizontal, 4)
        .padding(.bottom, 8)

        Rectangle()
          .fill(hairline)
          .frame(height: 0.5)

        if !options.isEmpty {
          Picker(heading, selection: $selectedNodeId) {
            ForEach(options) { option in
              Text(option.title)
                .font(.title3)
                .tag(option.id)
            }
          }
          .pickerStyle(.wheel)
          .labelsHidden()
          .frame(maxWidth: .infinity)
          .frame(height: 184)
          .clipped()

          // Keep individual month/year option buttons reachable for UI automation tests
          // without adding visible chrome below the native iOS drum wheel.
          HStack(spacing: 0) {
            ForEach(options) { option in
              Button {
                selectedNodeId = option.id
                commit(option)
              } label: {
                Color.primary.opacity(0.001)
                  .frame(maxWidth: .infinity, minHeight: 8, maxHeight: 8)
                  .contentShape(Rectangle())
              }
              .buttonStyle(.plain)
              .disabled(!option.isEnabled)
              .accessibilityIdentifier(option.accessibilityId)
              .accessibilityLabel(option.title)
              .accessibilityAddTraits(option.isSelected ? .isSelected : [])
              .accessibilityRemoveTraits(option.isSelected ? [] : .isSelected)
            }
          }
          .padding(.top, 4)
          .frame(height: 12)
        }
      }
      .onAppear {
        if !initialized || !options.contains(where: { $0.id == selectedNodeId }) {
          selectedNodeId = activeId
          initialized = true
        }
      }
      .onChange(of: activeId) { _, newValue in
        selectedNodeId = newValue
      }
      .accessibilityElement(children: .contain)
      .accessibilityIdentifier(pickerId)

      if standalone {
        pickerBody
          .padding(14)
          .frame(maxWidth: .infinity, alignment: .leading)
          .background(
            RoundedRectangle(cornerRadius: 14, style: .continuous)
              .fill(cardBg)
          )
          .overlay(
            RoundedRectangle(cornerRadius: 14, style: .continuous)
              .stroke(hairline, lineWidth: 0.5)
          )
      } else {
        pickerBody
      }
    }
  }
#endif
