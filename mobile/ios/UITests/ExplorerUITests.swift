import Foundation
import XCTest

/// Generic XCUITest command loop for live iOS acceptance specifications.
///
/// Component tests drive this runner from Rust through `IosAcceptanceBridge`
/// and `IosExplorerDriver` without writing per-component Swift code.
@MainActor
final class ExplorerUITests: XCTestCase {
  private struct ElementFrame: Encodable {
    let x: Double
    let y: Double
    let width: Double
    let height: Double
  }

  private struct ElementState: Encodable {
    let id: String
    let exists: Bool
    let label: String
    let value: String?
    let selected: Bool
    let enabled: Bool
    let hittable: Bool
    let frame: ElementFrame?
  }

  private struct RelaunchPayload: Decodable {
    let renderMode: String
    let serverEndpoint: String?
    let indexPath: String
    let serverActions: [String]
    let localBundleId: String?
    let serverBundleId: String?
  }

  private struct CommandResponse: Encodable {
    let ok: Bool
    let error: String?
    let elements: [ElementState]
    let screenshotPath: String?
    let visibleIds: [String]

    static func success(
      elements: [ElementState] = [],
      screenshotPath: String? = nil,
      visibleIds: [String] = []
    ) -> CommandResponse {
      CommandResponse(
        ok: true,
        error: nil,
        elements: elements,
        screenshotPath: screenshotPath,
        visibleIds: visibleIds
      )
    }

    static func failure(_ message: String) -> CommandResponse {
      CommandResponse(
        ok: false,
        error: message,
        elements: [],
        screenshotPath: nil,
        visibleIds: []
      )
    }
  }

  private static let defaultServerActions =
    "activate_explorer_button,app_menu_command,app_menu_open,browse_explorer_carousel,change_attachment,change_explorer_checkbox,change_explorer_collection_rows,change_explorer_collection_sample,change_explorer_data_table_gallery,change_explorer_dialog,change_explorer_empty_gallery,change_explorer_language_sample,change_explorer_list_gallery,change_explorer_message_sample,change_explorer_navigation_gesture,change_explorer_navigation_sample,change_explorer_notification,change_explorer_overlay_sample,change_explorer_popover,change_explorer_sample_share,change_explorer_scrollbar_gallery,change_explorer_shell,change_explorer_status_bar,change_explorer_switch,change_explorer_virtual_list_gallery,change_explorer_visual_sample,change_interrupt_task,change_language,component_catalog,edit_explorer_message_sample,explorer_form_action,explorer_forms_change,explorer_forms_command,explorer_icon_gallery,explorer_input_group_action,explorer_label_gallery,explorer_layout_direction_gallery,explorer_live_region_gallery,explorer_marker_gallery,explorer_navigation,explorer_otp_input_action,explorer_settings_change,explorer_settings_command,explorer_sheet_action,explorer_textarea_action,explorer_theme_colors_gallery,explorer_tooltip_change,inspect_explorer_welcome_link,move_visual,navigate_collection,open_collection,open_interrupt_case,open_language,open_language_file,open_message,open_order,open_settings,open_visuals,open_workspace,product_updates,refresh_language_files,refresh_message,reset_settings,scroll_explorer_message_scroller,search_explorer_catalog,search_explorer_label,select_collection_row,select_explorer_category,select_explorer_panel,select_explorer_section,select_explorer_tab,select_workspace_tab,submit_explorer_input,submit_order,toggle_explorer_sidebar_tab,toggle_explorer_theme,workspace_more_tabs"

  private var env: [String: String] { ProcessInfo.processInfo.environment }

  func testExplorerCommandLoop() async throws {
    continueAfterFailure = false
    guard let mailboxString = env["EWE_EXPLORER_MAILBOX"], !mailboxString.isEmpty else {
      throw XCTSkip("Set EWE_EXPLORER_MAILBOX to run the generic Explorer command loop.")
    }
    let mailbox = try XCTUnwrap(
      URL(string: mailboxString),
      "EWE_EXPLORER_MAILBOX must be a valid HTTP URL"
    )

    let pollMs = Int(env["EWE_EXPLORER_POLL_MS"] ?? "") ?? 100
    let timeoutSeconds = Double(Int(env["EWE_EXPLORER_TIMEOUT_MS"] ?? "") ?? 15_000) / 1000.0
    let launchTimeoutSeconds =
      Double(Int(env["EWE_EXPLORER_LAUNCH_TIMEOUT_MS"] ?? "") ?? 30_000) / 1000.0
    let maxScrollAttempts = max(0, Int(env["EWE_EXPLORER_MAX_SCROLL"] ?? "") ?? 6)
    let maxSnapshotDepth = max(8, Int(env["EWE_EXPLORER_MAX_SNAPSHOT_DEPTH"] ?? "") ?? 62)
    let keepAttachments = env["EWE_EXPLORER_KEEP_ATTACHMENTS"] == "1"
    let renderMode = env["EWE_EXPLORER_RENDER_MODE"] ?? "server"

    var app = try buildApplication(renderMode: renderMode)
    app.launch()

    while true {
      let command = try await fetchNextCommand(mailbox: mailbox)
      if command == "wait" {
        try await Task.sleep(for: .milliseconds(pollMs))
        continue
      }
      if command == "finish" {
        _ = try await sendFinished(mailbox: mailbox)
        return
      }

      let response = execute(
        command: command,
        app: &app,
        timeout: timeoutSeconds,
        launchTimeout: launchTimeoutSeconds,
        maxScroll: maxScrollAttempts,
        maxSnapshotDepth: maxSnapshotDepth,
        keepAttachments: keepAttachments
      )
      try await postObservation(mailbox: mailbox, response: response)
    }
  }

  private func buildApplication(renderMode: String) throws -> XCUIApplication {
    if renderMode == "on-device" {
      let bundleId = try XCTUnwrap(
        env["EWE_EXPLORER_LOCAL_APP"],
        "OnDevice mode requires EWE_EXPLORER_LOCAL_APP"
      )
      return XCUIApplication(bundleIdentifier: bundleId)
    }

    let server = try XCTUnwrap(
      env["EWE_EXPLORER_SERVER"],
      "ServerRendered mode requires EWE_EXPLORER_SERVER"
    )
    let app: XCUIApplication
    if let serverBundle = env["EWE_EXPLORER_SERVER_APP"], !serverBundle.isEmpty {
      app = XCUIApplication(bundleIdentifier: serverBundle)
    } else {
      app = XCUIApplication()
    }
    app.launchEnvironment["EWE_SERVER"] = server
    app.launchEnvironment["EWE_INDEX_PATH"] = env["EWE_EXPLORER_INDEX_PATH"] ?? "/catalog/frame"
    let actions = env["EWE_EXPLORER_SERVER_ACTIONS"] ?? ""
    app.launchEnvironment["EWE_SERVER_ACTIONS"] =
      actions.isEmpty ? Self.defaultServerActions : actions
    return app
  }

  private func execute(
    command: String,
    app: inout XCUIApplication,
    timeout: TimeInterval,
    launchTimeout: TimeInterval,
    maxScroll: Int,
    maxSnapshotDepth: Int,
    keepAttachments: Bool
  ) -> CommandResponse {
    if command == "health" {
      return .success()
    }

    if command == "dump_ids" {
      let descendants = app.descendants(matching: .any).allElementsBoundByIndex
      var ids: [String] = []
      var seen: Set<String> = []
      let cap = min(64, maxSnapshotDepth)
      for element in descendants {
        let identifier = element.identifier
        if !identifier.isEmpty && seen.insert(identifier).inserted {
          ids.append(identifier)
          if ids.count >= cap {
            break
          }
        }
      }
      return .success(visibleIds: ids)
    }

    if let encodedPayload = command.stripPrefix("relaunch:") {
      guard let jsonString = decodeBase64(encodedPayload),
        let data = jsonString.data(using: .utf8),
        let payload = try? JSONDecoder().decode(RelaunchPayload.self, from: data)
      else {
        return .failure("Invalid Base64 JSON payload in relaunch command")
      }
      app.terminate()
      let nextApp: XCUIApplication
      if payload.renderMode == "on-device" {
        guard let bundleId = payload.localBundleId, !bundleId.isEmpty else {
          return .failure("OnDevice relaunch requires localBundleId")
        }
        nextApp = XCUIApplication(bundleIdentifier: bundleId)
      } else {
        guard let server = payload.serverEndpoint, !server.isEmpty else {
          return .failure("ServerRendered relaunch requires serverEndpoint")
        }
        if let serverBundle = payload.serverBundleId, !serverBundle.isEmpty {
          nextApp = XCUIApplication(bundleIdentifier: serverBundle)
        } else {
          nextApp = XCUIApplication()
        }
        nextApp.launchEnvironment["EWE_SERVER"] = server
        nextApp.launchEnvironment["EWE_INDEX_PATH"] = payload.indexPath
        let actions = payload.serverActions.joined(separator: ",")
        nextApp.launchEnvironment["EWE_SERVER_ACTIONS"] =
          actions.isEmpty ? Self.defaultServerActions : actions
      }
      nextApp.launch()
      app = nextApp
      return waitForCatalogReady(app: app, launchTimeout: launchTimeout)
    }

    if command == "launch" {
      return waitForCatalogReady(app: app, launchTimeout: launchTimeout)
    }

    if command == "back" {
      let back = app.buttons["panel-back"].firstMatch
      guard back.waitForExistence(timeout: timeout) else {
        return .failure("Back button 'panel-back' did not appear")
      }
      back.tap()
      let ready = app.searchFields.firstMatch.waitForExistence(timeout: timeout)
      return ready ? .success() : .failure("Catalog did not return after tapping panel-back")
    }

    if let encodedTitle = command.stripPrefix("open:") {
      guard let title = decodeBase64(encodedTitle) else {
        return .failure("Invalid Base64 title in open command")
      }
      return openPanel(title: title, app: app, timeout: timeout, maxScroll: maxScroll)
    }

    if let encodedId = command.stripPrefix("tap:") {
      guard let id = decodeBase64(encodedId) else {
        return .failure("Invalid Base64 id in tap command")
      }
      guard let element = locate(id: id, in: app, timeout: timeout, maxScroll: maxScroll) else {
        return .failure("Element '\(id)' not found for tap")
      }
      safeTap(element: element, in: app)
      return .success()
    }

    if let payload = command.stripPrefix("type:") {
      let parts = payload.split(separator: ":", maxSplits: 1, omittingEmptySubsequences: false)
      guard parts.count == 2,
        let id = decodeBase64(String(parts[0])),
        let text = decodeBase64(String(parts[1]))
      else {
        return .failure("Invalid Base64 payload in type command")
      }
      guard let element = locate(id: id, in: app, timeout: timeout, maxScroll: maxScroll) else {
        return .failure("Element '\(id)' not found for type")
      }
      let target = resolveTextInput(from: element)
      guard target.exists || target.waitForExistence(timeout: min(timeout, 2.0)) else {
        return .failure("Text input '\(id)' did not exist before typing")
      }
      guard ensureKeyboardFocus(on: target, in: app) else {
        let matchCount = app.descendants(matching: .any).matching(identifier: id).count
        let tfCount = app.textFields.matching(identifier: id).count
        let kbExists = app.keyboards.firstMatch.exists
        if target.exists {
          return .failure(
            "Text input '\(id)' did not acquire focus before typing (exists=true, enabled=\(target.isEnabled), hittable=\(target.isHittable), type=\(target.elementType.rawValue), frame=\(target.frame), kb=\(kbExists), matches=\(matchCount), tfMatches=\(tfCount))"
          )
        }
        return .failure(
          "Text input '\(id)' did not acquire focus before typing (exists=false, kb=\(kbExists), matches=\(matchCount), tfMatches=\(tfCount))"
        )
      }
      target.typeText(text)
      // Verify typed text read-back and retry once if synthetic keystrokes dropped.
      if !text.isEmpty && target.exists && target.elementType != .secureTextField {
        let observed = (target.value as? String) ?? ""
        if !observed.contains(text) {
          clearField(element: target, in: app)
          if ensureKeyboardFocus(on: target, in: app) {
            target.typeText(text)
          }
        }
      }
      return .success()
    }

    if let encodedId = command.stripPrefix("clear:") {
      guard let id = decodeBase64(encodedId) else {
        return .failure("Invalid Base64 id in clear command")
      }
      guard let element = locate(id: id, in: app, timeout: timeout, maxScroll: maxScroll) else {
        return .failure("Element '\(id)' not found for clear")
      }
      let target = resolveTextInput(from: element)
      clearField(element: target, in: app)
      return .success()
    }

    if let encodedKey = command.stripPrefix("key:") {
      guard let keyName = decodeBase64(encodedKey) else {
        return .failure("Invalid Base64 key in key command")
      }
      switch keyName {
      case "down":
        app.typeKey(.downArrow, modifierFlags: [])
      case "up":
        app.typeKey(.upArrow, modifierFlags: [])
      case "left":
        app.typeKey(.leftArrow, modifierFlags: [])
      case "right":
        app.typeKey(.rightArrow, modifierFlags: [])
      case "tab":
        app.typeKey(.tab, modifierFlags: [])
      case "shift-tab":
        app.typeKey(.tab, modifierFlags: [.shift])
      case "return", "enter":
        app.typeKey(.return, modifierFlags: [])
      case "escape":
        app.typeKey(.escape, modifierFlags: [])
        CFNotificationCenterPostNotification(
          CFNotificationCenterGetDarwinNotifyCenter(),
          CFNotificationName("io.ewe.ui.escape" as CFString),
          nil,
          nil,
          true
        )
      default:
        return .failure("Unsupported key name '\(keyName)'")
      }
      return .success()
    }

    if let payload = command.stripPrefix("scroll:") {
      let parts = payload.split(separator: ":", maxSplits: 1, omittingEmptySubsequences: false)
      guard parts.count == 2 else {
        return .failure("Malformed scroll command")
      }
      let direction = String(parts[0])
      let target: XCUIElement
      if !parts[1].isEmpty, let id = decodeBase64(String(parts[1])) {
        target = app.descendants(matching: .any).matching(identifier: id).firstMatch
      } else {
        target = app.scrollViews.firstMatch
      }
      guard target.waitForExistence(timeout: timeout) else {
        return .failure("Scroll container not found")
      }
      guard antiFlingSwipe(on: target, direction: direction) else {
        return .failure("Unsupported scroll direction '\(direction)'")
      }
      return .success()
    }

    if let encodedIds = command.stripPrefix("read:") {
      guard let jsonString = decodeBase64(encodedIds),
        let data = jsonString.data(using: .utf8),
        let ids = try? JSONDecoder().decode([String].self, from: data)
      else {
        return .failure("Invalid Base64 JSON ids in read command")
      }
      let states = readElements(ids: ids, in: app)
      return .success(elements: states)
    }

    if let delayText = command.stripPrefix("settle:") {
      let ms = Double(Int(delayText) ?? 250)
      RunLoop.current.run(until: Date().addingTimeInterval(ms / 1000.0))
      return .success()
    }

    if let payload = command.stripPrefix("screenshot:") {
      let parts = payload.split(separator: ":", maxSplits: 1, omittingEmptySubsequences: false)
      guard parts.count == 2, let name = decodeBase64(String(parts[0])) else {
        return .failure("Invalid screenshot command payload")
      }
      let shot = app.screenshot()
      if keepAttachments {
        let attachment = XCTAttachment(screenshot: shot)
        attachment.name = name
        attachment.lifetime = .keepAlways
        add(attachment)
      }
      var writtenPath: String?
      if !parts[1].isEmpty, let destPath = decodeBase64(String(parts[1])) {
        let url = URL(fileURLWithPath: destPath)
        do {
          try FileManager.default.createDirectory(
            at: url.deletingLastPathComponent(),
            withIntermediateDirectories: true
          )
          try shot.pngRepresentation.write(to: url)
          writtenPath = destPath
        } catch {
          return .failure("Write screenshot to \(destPath) failed: \(error.localizedDescription)")
        }
      }
      return .success(screenshotPath: writtenPath)
    }

    return .failure("Unknown ExplorerUITests command: '\(command)'")
  }

  private func waitForCatalogReady(
    app: XCUIApplication,
    launchTimeout: TimeInterval
  ) -> CommandResponse {
    let search = app.searchFields.firstMatch
    let accordion = app.buttons["Accordion"].firstMatch
    let components = app.segmentedControls.buttons["Components"].firstMatch
    let deadline = Date().addingTimeInterval(launchTimeout)
    var step = 0.025
    while Date() < deadline {
      if search.exists || accordion.exists || components.exists {
        return .success()
      }
      RunLoop.current.run(until: Date().addingTimeInterval(step))
      step = min(step * 2.0, 0.1)
    }
    return .failure("Explorer catalog did not appear within \(Int(launchTimeout))s")
  }

  private func openPanel(
    title: String,
    app: XCUIApplication,
    timeout: TimeInterval,
    maxScroll: Int
  ) -> CommandResponse {
    let existingTitle = readElement(id: "panel-title", in: app)
    if existingTitle.exists && existingTitle.label == title {
      return .success()
    }
    let existingBack = app.buttons["panel-back"].firstMatch
    if existingBack.exists && existingBack.isHittable {
      existingBack.tap()
      _ = app.searchFields.firstMatch.waitForExistence(timeout: min(timeout, 5.0))
    }

    let search = app.searchFields.firstMatch
    if search.exists || search.waitForExistence(timeout: timeout) {
      search.tap()
      let clear = search.buttons["Clear text"].firstMatch
      if clear.exists && clear.isHittable {
        clear.tap()
      }
      search.typeText(title)
    }

    let rowById = app.buttons[title].firstMatch
    let rowByTitle = app.staticTexts["gallery-title-\(title)"].firstMatch
    let filterDeadline = Date().addingTimeInterval(min(timeout, 8.0))
    var target: XCUIElement?
    var filterStep = 0.03
    while Date() < filterDeadline {
      if rowById.exists && rowById.isHittable {
        target = rowById
        break
      }
      if rowByTitle.exists && rowByTitle.isHittable {
        target = rowByTitle
        break
      }
      RunLoop.current.run(until: Date().addingTimeInterval(filterStep))
      filterStep = min(filterStep * 2.0, 0.12)
    }

    if target == nil {
      let scroll = app.scrollViews.firstMatch
      if scroll.exists {
        for _ in 0..<maxScroll {
          if rowById.exists && rowById.isHittable {
            target = rowById
            break
          }
          if rowByTitle.exists && rowByTitle.isHittable {
            target = rowByTitle
            break
          }
          scroll.swipeUp()
          RunLoop.current.run(until: Date().addingTimeInterval(0.1))
        }
      }
    }

    guard let row = target else {
      return .failure(
        "Catalog row '\(title)' did not become hittable (rowById.exists=\(rowById.exists), rowByTitle.exists=\(rowByTitle.exists))"
      )
    }
    row.tap()

    let backById = app.buttons["panel-back"].firstMatch
    let backByLabel = app.navigationBars.buttons["Back"].firstMatch
    let openDeadline = Date().addingTimeInterval(timeout)
    var openStep = 0.03
    while Date() < openDeadline {
      if backById.exists || backByLabel.exists {
        return .success()
      }
      RunLoop.current.run(until: Date().addingTimeInterval(openStep))
      openStep = min(openStep * 2.0, 0.12)
    }
    return .failure("Panel '\(title)' did not open (missing panel-back)")
  }

  /// Tap an element while guarding against on-screen keyboard overlap.
  private func safeTap(element: XCUIElement, in app: XCUIApplication) {
    let keyboard = app.keyboards.firstMatch
    if keyboard.exists && !keyboard.frame.isEmpty && keyboard.frame.intersects(element.frame) {
      dismissKeyboardIfPossible(in: app)
      // If the keyboard still partially covers the target, aim at the clear strip above it.
      if keyboard.exists && !keyboard.frame.isEmpty && keyboard.frame.intersects(element.frame) {
        let elemFrame = element.frame
        let kbTop = keyboard.frame.minY
        let clearHeight = kbTop - elemFrame.minY
        if clearHeight > 4.0 && elemFrame.height > 0.0 {
          let normY = max(0.05, min(0.95, (clearHeight * 0.5) / elemFrame.height))
          element.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: normY)).tap()
          return
        }
      }
    }
    if element.isHittable {
      element.tap()
    } else {
      element.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
    }
  }

  private func dismissKeyboardIfPossible(in app: XCUIApplication) {
    let keyboard = app.keyboards.firstMatch
    for label in ["Hide keyboard", "Done", "Return", "Search"] {
      let button = keyboard.buttons[label].firstMatch
      if button.exists && button.isHittable {
        button.tap()
        RunLoop.current.run(until: Date().addingTimeInterval(0.08))
        return
      }
    }
    app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.08)).tap()
    RunLoop.current.run(until: Date().addingTimeInterval(0.08))
  }

  /// Resolve an inner text input when the matched identifier belongs to a wrapper container.
  private func resolveTextInput(from element: XCUIElement) -> XCUIElement {
    guard element.exists else { return element }
    switch element.elementType {
    case .textField, .searchField, .secureTextField, .textView:
      return element
    default:
      break
    }
    let textField = element.textFields.firstMatch
    if textField.exists {
      return textField
    }
    let searchField = element.searchFields.firstMatch
    if searchField.exists {
      return searchField
    }
    let secureField = element.secureTextFields.firstMatch
    if secureField.exists {
      return secureField
    }
    let textView = element.textViews.firstMatch
    if textView.exists {
      return textView
    }
    return element
  }

  /// Check whether an element currently owns keyboard focus without raising KVC exceptions.
  private func hasKeyboardFocus(_ element: XCUIElement) -> Bool {
    guard element.exists else { return false }
    let selector = Selector(("hasKeyboardFocus"))
    guard element.responds(to: selector) else { return false }
    return (element.value(forKey: "hasKeyboardFocus") as? Bool) == true
  }

  /// Tap the input safely and wait for focus before sending synthetic keystrokes.
  private func ensureKeyboardFocus(on target: XCUIElement, in app: XCUIApplication) -> Bool {
    guard target.exists else { return false }
    let canQueryFocus = target.responds(to: Selector(("hasKeyboardFocus")))
    for attempt in 0..<2 {
      if attempt == 0 {
        safeTap(element: target, in: app)
      } else {
        target.coordinate(withNormalizedOffset: CGVector(dx: 0.2, dy: 0.5)).press(forDuration: 0.05)
      }
      let deadline = Date().addingTimeInterval(attempt == 0 ? 0.45 : 0.75)
      while Date() < deadline {
        if !target.exists { return false }
        if hasKeyboardFocus(target) { return true }
        if !canQueryFocus && app.keyboards.firstMatch.exists { return true }
        RunLoop.current.run(until: Date().addingTimeInterval(0.05))
      }
      if hasKeyboardFocus(target) { return true }
    }
    return target.exists && (!canQueryFocus || hasKeyboardFocus(target))
  }

  private func clearField(element: XCUIElement, in app: XCUIApplication) {
    let target = resolveTextInput(from: element)
    guard target.exists else { return }
    let clearButton = target.buttons["Clear text"].firstMatch
    if clearButton.exists && clearButton.isHittable {
      clearButton.tap()
      return
    }
    guard ensureKeyboardFocus(on: target, in: app) else { return }
    let current = (target.value as? String) ?? ""
    if !current.isEmpty {
      target.typeKey("a", modifierFlags: .command)
      target.typeText(XCUIKeyboardKey.delete.rawValue)
      let remaining = (target.value as? String) ?? ""
      if !remaining.isEmpty && remaining != target.placeholderValue {
        let deletes = String(
          repeating: XCUIKeyboardKey.delete.rawValue, count: remaining.count + 4)
        target.typeText(deletes)
      }
    }
  }

  /// Perform a press-drag-hold swipe to move scroll views without unintended fling momentum,
  /// or a fast swipe (`up-fast` / `down-fast`) to cover long scrollable galleries quickly.
  @discardableResult
  private func antiFlingSwipe(on target: XCUIElement, direction: String) -> Bool {
    let start: CGVector
    let end: CGVector
    var velocity: XCUIGestureVelocity = .default
    var holdDuration: TimeInterval = 0.15
    switch direction {
    case "up":
      // Swipe along the right gutter margin so interactive canvases (for example charts
      // with DragGesture(minimumDistance: 0)) do not intercept vertical ScrollView drags,
      // while avoiding the left-edge interactive pop back-swipe gesture.
      // Keep the swipe travel (44% of height) smaller than the safe viewport window so tall
      // cards cannot jump over the hittable region between navigation bar and bottom edge.
      start = CGVector(dx: 0.97, dy: 0.72)
      end = CGVector(dx: 0.97, dy: 0.28)
    case "down":
      start = CGVector(dx: 0.97, dy: 0.28)
      end = CGVector(dx: 0.97, dy: 0.72)
    case "up-fast":
      start = CGVector(dx: 0.97, dy: 0.82)
      end = CGVector(dx: 0.97, dy: 0.18)
      velocity = .fast
      holdDuration = 0.0
    case "down-fast":
      start = CGVector(dx: 0.97, dy: 0.18)
      end = CGVector(dx: 0.97, dy: 0.82)
      velocity = .fast
      holdDuration = 0.0
    case "left":
      start = CGVector(dx: 0.75, dy: 0.5)
      end = CGVector(dx: 0.25, dy: 0.5)
    case "right":
      start = CGVector(dx: 0.25, dy: 0.5)
      end = CGVector(dx: 0.75, dy: 0.5)
    default:
      return false
    }
    let fromCoord = target.coordinate(withNormalizedOffset: start)
    let toCoord = target.coordinate(withNormalizedOffset: end)
    fromCoord.press(
      forDuration: holdDuration > 0 ? 0.05 : 0.02,
      thenDragTo: toCoord,
      withVelocity: velocity,
      thenHoldForDuration: holdDuration
    )
    return true
  }

  private func findElement(id: String, in app: XCUIApplication) -> XCUIElement? {
    // Query once across all windows and presentation layers instead of multiple sequential IPC snapshots.
    let direct = app.descendants(matching: .any).matching(identifier: id).firstMatch
    if direct.exists {
      return direct
    }
    return nil
  }

  private func locate(
    id: String,
    in app: XCUIApplication,
    timeout: TimeInterval,
    maxScroll: Int
  ) -> XCUIElement? {
    if let immediate = findElement(id: id, in: app), immediate.isHittable {
      return immediate
    }

    let quickDeadline = Date().addingTimeInterval(min(timeout, 0.35))
    var step = 0.03
    while Date() < quickDeadline {
      if let element = findElement(id: id, in: app), element.isHittable {
        return element
      }
      RunLoop.current.run(until: Date().addingTimeInterval(step))
      step = min(step * 2.0, 0.1)
    }

    let scroll = app.scrollViews.firstMatch
    if scroll.exists {
      var prevFrame: CGRect?
      for _ in 0..<maxScroll {
        if let element = findElement(id: id, in: app) {
          if element.isHittable {
            return element
          }
          let frame = element.frame
          if let last = prevFrame, last == frame {
            return element
          }
          prevFrame = frame
        }
        antiFlingSwipe(on: scroll, direction: "up")
        RunLoop.current.run(until: Date().addingTimeInterval(0.1))
      }
    }

    let finalDeadline = Date().addingTimeInterval(min(timeout, 2.0))
    var finalStep = 0.05
    while Date() < finalDeadline {
      if let element = findElement(id: id, in: app) {
        return element
      }
      RunLoop.current.run(until: Date().addingTimeInterval(finalStep))
      finalStep = min(finalStep * 2.0, 0.15)
    }
    return nil
  }

  private func collectStaticTextLabels(in snapshot: any XCUIElementSnapshot) -> String {
    var parts: [String] = []
    func visit(_ node: any XCUIElementSnapshot) {
      if node.elementType == .staticText {
        if !node.label.isEmpty {
          parts.append(node.label)
        }
      } else {
        for child in node.children {
          visit(child)
        }
      }
    }
    for child in snapshot.children {
      visit(child)
    }
    return parts.joined()
  }

  private func indexSnapshots(
    in root: any XCUIElementSnapshot,
    wanted: Set<String>
  ) -> [String: any XCUIElementSnapshot] {
    var found: [String: any XCUIElementSnapshot] = [:]
    func visit(_ node: any XCUIElementSnapshot) {
      let identifier = node.identifier
      if !identifier.isEmpty && wanted.contains(identifier) && found[identifier] == nil {
        found[identifier] = node
        if found.count == wanted.count {
          return
        }
      }
      for child in node.children {
        visit(child)
        if found.count == wanted.count {
          return
        }
      }
    }
    // Prefer top-most windows first so modal sheets/alerts take precedence over background nodes.
    let topChildren = root.children
    if topChildren.count > 1 {
      for child in topChildren.reversed() {
        visit(child)
        if found.count == wanted.count {
          return found
        }
      }
    } else {
      visit(root)
    }
    return found
  }

  private func readElements(ids: [String], in app: XCUIApplication) -> [ElementState] {
    if ids.isEmpty {
      return []
    }
    if let root = try? app.snapshot() {
      let viewport = root.frame
      let matched = indexSnapshots(in: root, wanted: Set(ids))
      return ids.map { id in
        guard let snap = matched[id] else {
          if ids.count == 1 {
            return readElement(id: id, in: app)
          }
          return ElementState(
            id: id,
            exists: false,
            label: "",
            value: nil,
            selected: false,
            enabled: false,
            hittable: false,
            frame: nil
          )
        }
        let rawValue: String?
        if let stringValue = snap.value as? String, !stringValue.isEmpty {
          rawValue = stringValue
        } else if let numberValue = snap.value as? NSNumber {
          rawValue = numberValue.stringValue
        } else if [.textField, .searchField, .secureTextField, .textView].contains(snap.elementType),
          let placeholder = snap.placeholderValue, !placeholder.isEmpty
        {
          rawValue = placeholder
        } else if let stringValue = snap.value as? String {
          rawValue = stringValue
        } else {
          rawValue = nil
        }
        var resolvedLabel = snap.label
        if resolvedLabel.isEmpty && snap.elementType == .other {
          let combined = collectStaticTextLabels(in: snap)
          if !combined.isEmpty {
            resolvedLabel = combined
          }
        }
        let rect = snap.frame
        let onScreen = !rect.isEmpty && viewport.intersects(rect)
        let hittable: Bool
        if onScreen {
          let elem = app.descendants(matching: .any).matching(identifier: id).firstMatch
          hittable = elem.isHittable
        } else {
          hittable = false
        }
        return ElementState(
          id: id,
          exists: true,
          label: resolvedLabel,
          value: rawValue,
          selected: snap.isSelected,
          enabled: snap.isEnabled,
          hittable: hittable,
          frame: ElementFrame(
            x: Double(rect.origin.x),
            y: Double(rect.origin.y),
            width: Double(rect.size.width),
            height: Double(rect.size.height)
          )
        )
      }
    }
    return ids.map { readElement(id: $0, in: app) }
  }

  private func readElement(id: String, in app: XCUIApplication) -> ElementState {
    guard let element = findElement(id: id, in: app) else {
      return ElementState(
        id: id,
        exists: false,
        label: "",
        value: nil,
        selected: false,
        enabled: false,
        hittable: false,
        frame: nil
      )
    }

    let rawValue: String?
    if let stringValue = element.value as? String, !stringValue.isEmpty {
      rawValue = stringValue
    } else if let numberValue = element.value as? NSNumber {
      rawValue = numberValue.stringValue
    } else if [.textField, .searchField, .secureTextField, .textView].contains(element.elementType),
      let placeholder = element.placeholderValue, !placeholder.isEmpty
    {
      rawValue = placeholder
    } else if let stringValue = element.value as? String {
      rawValue = stringValue
    } else {
      rawValue = nil
    }

    var resolvedLabel = element.label
    if resolvedLabel.isEmpty && element.elementType == .other {
      let combined = element.staticTexts.allElementsBoundByIndex.map(\.label).joined()
      if !combined.isEmpty {
        resolvedLabel = combined
      }
    }

    let rect = element.frame
    return ElementState(
      id: id,
      exists: true,
      label: resolvedLabel,
      value: rawValue,
      selected: element.isSelected,
      enabled: element.isEnabled,
      hittable: element.isHittable,
      frame: ElementFrame(
        x: Double(rect.origin.x),
        y: Double(rect.origin.y),
        width: Double(rect.size.width),
        height: Double(rect.size.height)
      )
    )
  }

  private func fetchNextCommand(mailbox: URL) async throws -> String {
    let (bytes, response) = try await URLSession.shared.data(from: mailbox.appending(path: "next"))
    guard (response as? HTTPURLResponse)?.statusCode == 200 else {
      throw URLError(.badServerResponse)
    }
    return String(decoding: bytes, as: UTF8.self)
  }

  private func sendFinished(mailbox: URL) async throws -> String {
    let (bytes, response) = try await URLSession.shared.data(
      from: mailbox.appending(path: "finished")
    )
    guard (response as? HTTPURLResponse)?.statusCode == 200 else {
      throw URLError(.badServerResponse)
    }
    return String(decoding: bytes, as: UTF8.self)
  }

  private func postObservation(mailbox: URL, response: CommandResponse) async throws {
    var request = URLRequest(url: mailbox.appending(path: "observed"))
    request.httpMethod = "POST"
    request.setValue("application/json", forHTTPHeaderField: "Content-Type")
    request.httpBody = try JSONEncoder().encode(response)
    let (_, httpResponse) = try await URLSession.shared.data(for: request)
    guard (httpResponse as? HTTPURLResponse)?.statusCode == 200 else {
      throw URLError(.badServerResponse)
    }
  }

  private func decodeBase64(_ value: String) -> String? {
    guard let data = Data(base64Encoded: value) else { return nil }
    return String(data: data, encoding: .utf8)
  }
}

private extension String {
  func stripPrefix(_ prefix: String) -> String? {
    guard hasPrefix(prefix) else { return nil }
    return String(dropFirst(prefix.count))
  }
}
