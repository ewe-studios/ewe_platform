import XCTest

/// Run each check in the selected simulator with the generated Explorer applications.
@MainActor
final class LanguageUITests: XCTestCase {
  private enum Delivery {
    case local, server
  }

  private enum HeldFocus: String {
    case command = "EWE_EXPLORER_IOS_HELD_SERVER"
    case file = "EWE_EXPLORER_IOS_UNFOCUSED_SERVER"
  }

  private var environment: [String: String] { ProcessInfo.processInfo.environment }

  func testLocalCatalogRapidSearch() throws {
    continueAfterFailure = false
    let bundle = try XCTUnwrap(environment["EWE_EXPLORER_IOS_LOCAL_APP"])
    let app = XCUIApplication(bundleIdentifier: bundle)
    app.launch()
    let components = app.segmentedControls.buttons["Components"]
    XCTAssertTrue(components.waitForExistence(timeout: 50))
    XCTAssertTrue(components.isSelected)
    let checkbox = app.staticTexts["gallery-title-Checkbox"]
    XCTAssertTrue(checkbox.waitForExistence(timeout: 10))

    let search = app.searchFields.firstMatch
    XCTAssertTrue(search.waitForExistence(timeout: 10))
    search.tap()
    search.typeText("Avatar")
    let found = app.staticTexts["gallery-title-Avatar"].waitForExistence(timeout: 10)
    capture(app, "rapid-search-result")
    XCTAssertEqual(search.value as? String, "Avatar")
    XCTAssertTrue(found)
    XCTAssertFalse(checkbox.exists)

    search.buttons["Clear text"].tap()
    XCTAssertTrue(checkbox.waitForExistence(timeout: 10))
  }

  func testServerMobileCatalogAndDetail() throws {
    guard let server = environment["EWE_EXPLORER_IOS_SERVER"], !server.isEmpty else {
      throw XCTSkip("Set EWE_EXPLORER_IOS_SERVER to run the server mobile catalog check.")
    }
    continueAfterFailure = false
    let app = XCUIApplication()
    app.launchEnvironment["EWE_SERVER"] = server
    app.launchEnvironment["EWE_INDEX_PATH"] = "/catalog/frame"
    app.launchEnvironment["EWE_SERVER_ACTIONS"] =
      "component_catalog,select_explorer_section,select_explorer_category,select_explorer_panel,search_explorer_catalog,change_explorer_checkbox,change_explorer_switch,activate_explorer_button,submit_explorer_input,select_explorer_tab,change_explorer_dialog,open_language,change_language,refresh_language_files,open_language_file,open_settings,product_updates,reset_settings,open_order,submit_order,open_workspace,select_workspace_tab,workspace_more_tabs,open_collection,navigate_collection,select_collection_row,open_visuals,move_visual,open_interrupt_case,change_interrupt_task,open_message,change_attachment"
    app.launch()

    let accordionRow = app.buttons["Accordion"]
    XCTAssertTrue(accordionRow.waitForExistence(timeout: 20))
    if let catalogPath = environment["EWE_EXPLORER_IOS_CATALOG_CAPTURE"], !catalogPath.isEmpty {
      let data = app.screenshot().pngRepresentation
      try data.write(to: URL(fileURLWithPath: catalogPath))
    }

    let search = app.searchFields.firstMatch
    XCTAssertTrue(search.waitForExistence(timeout: 10))
    search.tap()
    search.typeText("Checkbox")
    let checkboxRow = app.buttons["Checkbox"]
    XCTAssertTrue(checkboxRow.waitForExistence(timeout: 15))
    checkboxRow.tap()

    let backButton = app.buttons["panel-back"]
    XCTAssertTrue(backButton.waitForExistence(timeout: 15))
    if let capturePath = environment["EWE_EXPLORER_IOS_DETAIL_CAPTURE"], !capturePath.isEmpty {
      let data = app.screenshot().pngRepresentation
      try data.write(to: URL(fileURLWithPath: capturePath))
    }
  }

  func testServerMobileAccordionDetail() throws {
    guard let server = environment["EWE_EXPLORER_IOS_SERVER"], !server.isEmpty else {
      throw XCTSkip("Set EWE_EXPLORER_IOS_SERVER to run the server mobile accordion check.")
    }
    continueAfterFailure = false
    let app = XCUIApplication()
    app.launchEnvironment["EWE_SERVER"] = server
    app.launchEnvironment["EWE_INDEX_PATH"] = "/catalog/frame"
    app.launchEnvironment["EWE_SERVER_ACTIONS"] =
      "component_catalog,select_explorer_section,select_explorer_category,select_explorer_panel,search_explorer_catalog,change_explorer_checkbox,change_explorer_switch,activate_explorer_button,submit_explorer_input,select_explorer_tab,change_explorer_dialog,open_language,change_language,refresh_language_files,open_language_file,open_settings,product_updates,reset_settings,open_order,submit_order,open_workspace,select_workspace_tab,workspace_more_tabs,open_collection,navigate_collection,select_collection_row,open_visuals,move_visual,open_interrupt_case,change_interrupt_task,open_message,change_attachment"
    app.launch()

    let accordionRow = app.buttons["Accordion"]
    XCTAssertTrue(accordionRow.waitForExistence(timeout: 20))
    accordionRow.tap()

    let backButton = app.buttons["panel-back"]
    XCTAssertTrue(backButton.waitForExistence(timeout: 15))
    if let capturePath = environment["EWE_EXPLORER_IOS_ACCORDION_CAPTURE"], !capturePath.isEmpty {
      let data = app.screenshot().pngRepresentation
      try data.write(to: URL(fileURLWithPath: capturePath))
    }
  }

  func testLocalLanguageCases() throws { try cases(.local) }
  func testServerLanguageCases() throws { try cases(.server) }
  func testLocalKeyboard() throws { try keyboard(.local) }
  func testServerKeyboard() throws { try keyboard(.server) }
  func testLocalVoiceOver() throws { try speech(.local) }
  func testServerVoiceOver() throws { try speech(.server) }
  func testLocalHeldReply() async throws { try await heldReply(.local) }
  func testServerHeldReply() async throws { try await heldReply(.server) }
  func testLocalUnfocusedReply() async throws { try await heldReply(.local, focus: .file) }
  func testServerUnfocusedReply() async throws { try await heldReply(.server, focus: .file) }

  private func open(_ mode: Delivery, heldFocus: HeldFocus? = nil) throws -> XCUIApplication {
    let held = heldFocus != nil
    let example = held ? "concurrent-list" : "focused-command"
    continueAfterFailure = false
    let app: XCUIApplication
    switch mode {
    case .local:
      let key = held ? "EWE_EXPLORER_IOS_HELD_LOCAL_APP" : "EWE_EXPLORER_IOS_LOCAL_APP"
      guard let bundle = environment[key], !bundle.isEmpty else {
        throw XCTSkip("Set \(key) to the installed Local Explorer application identifier.")
      }
      app = XCUIApplication(bundleIdentifier: bundle)
      if held { app.launchEnvironment["EWE_EXPLORER_HOLD_LANGUAGE"] = "YES" }
    case .server:
      let key = heldFocus?.rawValue ?? "EWE_EXPLORER_IOS_SERVER"
      guard let endpoint = environment[key], !endpoint.isEmpty else {
        throw XCTSkip("Set \(key) to the loopback Explorer server address.")
      }
      let url = try XCTUnwrap(URL(string: endpoint))
      XCTAssertEqual(url.host, "127.0.0.1")
      if let bundle = environment["EWE_EXPLORER_IOS_SERVER_APP"], !bundle.isEmpty {
        app = XCUIApplication(bundleIdentifier: bundle)
      } else {
        app = XCUIApplication()
      }
      app.launchEnvironment["EWE_SERVER"] = endpoint
      app.launchEnvironment["EWE_INDEX_PATH"] = "/language/\(example)"
      app.launchEnvironment["EWE_SERVER_ACTIONS"] =
        "component_catalog,open_language,change_language,refresh_language_files,open_language_file"
    }
    if held { app.launchEnvironment["EWE_EXPLORER_OBSERVE_SPEECH"] = "YES" }
    app.launch()
    if mode == .local { tap(app, example) }
    expect(app.buttons["file-command"], "File")
    expect(app.staticTexts["private-file-name"], "File")
    return app
  }

  private func tap(_ app: XCUIApplication, _ name: String) {
    let button = app.buttons[name]
    XCTAssertTrue(
      button.waitForExistence(timeout: executionTimeAllowance), "Missing button: \(name)")
    button.tap()
  }

  private func expect(_ element: XCUIElement, _ text: String) {
    let match = XCTNSPredicateExpectation(
      predicate: NSPredicate(format: "exists == YES AND label == %@", text), object: element)
    XCTAssertEqual(XCTWaiter.wait(for: [match], timeout: executionTimeAllowance), .completed, text)
  }

  private func capture(_ app: XCUIApplication, _ name: String) {
    let image = XCTAttachment(screenshot: app.screenshot())
    image.name = name
    image.lifetime = .keepAlways
    add(image)
  }

  private func cases(_ mode: Delivery) throws {
    let app = try open(mode)
    let command = app.buttons["file-command"]
    let name = app.staticTexts["private-file-name"]
    let count = app.staticTexts["photo-counter"]
    let menu = app.staticTexts["file-menu-count"]
    let next = app.staticTexts["next-file"]
    func select(_ example: String) {
      tap(app, "show-catalog")
      tap(app, example)
    }

    tap(app, "language-fr")
    expect(command, "Fichier")
    expect(name, "File")
    tap(app, "file-command")
    expect(menu, "Ouvertures du menu Fichier : 1")
    capture(app, "focused-command")

    select("missing-command")
    expect(count, "Photo 2 sur 5")
    expect(command, "File")
    tap(app, "file-command")
    expect(menu, "Ouvertures du menu Fichier : 1")
    capture(app, "missing-command")

    select("updated-list")
    expect(next, "Notes")
    tap(app, "refresh-file-list")
    expect(next, "Archive")
    expect(command, "Fichier")
    expect(name, "File")
    capture(app, "updated-list")

    // This sequence checks the final state. The overlap fixture separately holds the language reply.
    select("concurrent-list")
    tap(app, "language-en")
    expect(command, "File")
    tap(app, "refresh-file-list")
    expect(next, "Archive")
    tap(app, "language-fr")
    expect(command, "Fichier")
    expect(next, "Archive")
    expect(name, "File")
    capture(app, "concurrent-list-ordered")

    select("photo-order")
    tap(app, "language-ja")
    expect(count, "5枚中2枚目")
    expect(app.staticTexts["selected-photo"], "選択中の写真：2枚目")
    capture(app, "photo-order")

    select("private-name")
    tap(app, "language-fr")
    expect(command, "Fichier")
    expect(name, "File {draft}")
    expect(count, "Photo 2 sur 5")
    capture(app, "private-name")

    select("missing-counter")
    expect(command, "Fichier")
    expect(count, "Photo 2 of 5")
    expect(name, "File")
    capture(app, "missing-counter")
  }

  private func keyboard(_ mode: Delivery) throws {
    try XCTSkipUnless(
      environment["EWE_EXPLORER_IOS_KEYBOARD"] == "YES",
      "Use a dedicated keyboard with Full Keyboard Access.")
    let app = try open(mode)
    let command = app.buttons["file-command"]
    // Visit each visible button at most once.
    for _ in 0..<app.buttons.count {
      if command.hasFocus { break }
      app.typeKey(.tab, modifierFlags: [])
    }
    capture(app, "keyboard-before")
    XCTAssertTrue(command.hasFocus)
    tap(app, "language-fr")
    expect(command, "Fichier")
    XCTAssertTrue(command.hasFocus)
    expect(app.staticTexts["private-file-name"], "File")
    app.typeKey(.space, modifierFlags: [])
    expect(app.staticTexts["file-menu-count"], "Ouvertures du menu Fichier : 1")
    capture(app, "keyboard-after")
  }

  private func speech(_ mode: Delivery) throws {
    try XCTSkipUnless(
      environment["EWE_EXPLORER_IOS_VOICEOVER"] == "YES",
      "Enable this test only on a dedicated simulator.")
    #if compiler(>=6.4)
      guard #available(iOS 27, *) else { throw XCTSkip("VoiceOver automation requires iOS 27.") }
      let service = XCUIDevice.shared.voiceOverService
      try XCTSkipIf(service.isEnabled, "Use a test simulator with VoiceOver off.")
      let app = try open(mode)
      tap(app, "language-fr")
      expect(app.buttons["file-command"], "Fichier")
      expect(app.staticTexts["private-file-name"], "File")
      let steps = app.descendants(matching: .any).count
      try enableVoiceOver()
      var spoken = ""
      do {
        for _ in 0..<steps {
          spoken = try service.moveForward().utterance
          if spoken == "Fichier Bouton" { break }
        }
      } catch {
        try service.disable()
        throw error
      }
      try service.disable()
      XCTAssertEqual(spoken, "Fichier Bouton")
    #else
      throw XCTSkip("VoiceOver automation requires Xcode 27.")
    #endif
  }

  private func heldReply(_ mode: Delivery, focus: HeldFocus = .command) async throws {
    try XCTSkipUnless(
      environment["EWE_EXPLORER_IOS_VOICEOVER"] == "YES",
      "Use a dedicated simulator for VoiceOver.")
    #if compiler(>=6.4)
      guard #available(iOS 27, *) else { throw XCTSkip("VoiceOver automation requires iOS 27.") }
      let service = XCUIDevice.shared.voiceOverService
      try XCTSkipIf(service.isEnabled, "Use a test simulator with VoiceOver off.")
      let focusCommand = focus == .command
      let app = try open(mode, heldFocus: focus)
      let command = app.buttons["file-command"]
      if mode == .server { try await request(focus, "hold-language") }
      tap(app, "language-fr")
      if mode == .local {
        expect(app.staticTexts["probe-language-status"], "Language reply waiting")
      } else {
        try await request(focus, "language-held", method: "GET")
      }
      expect(command, "File")
      let steps = app.descendants(matching: .any).count
      try enableVoiceOver()
      continueAfterFailure = true
      for _ in 0..<steps {
        if try service.moveForward().utterance == "File Button" { break }
      }
      XCTAssertEqual(try service.currentSpeech().utterance, "File Button")
      if !focusCommand { XCTAssertEqual(try service.moveForward().utterance, "File") }

      let changes = app.staticTexts["probe-focus-changes"]
      let announcements = app.staticTexts["probe-announcements"]
      expect(announcements, "Speech: none")
      let before = changes.label
      XCTAssertNotEqual(before, "Changes: 0")

      // The reply must arrive without another tap. A tap would move VoiceOver first.
      if mode == .local {
        let name = CFNotificationName(
          rawValue: "io.ewe.examples.componentexplorer.releaseLanguage" as CFString)
        CFNotificationCenterPostNotification(
          CFNotificationCenterGetDarwinNotifyCenter(), name, nil, nil, true)
      } else {
        try await request(focus, "release-language")
      }

      expect(command, "Fichier")
      expect(app.staticTexts["private-file-name"], "File")
      // VoiceOver adds the role on navigation. A live announcement contains just the changed name.
      let expected = focusCommand ? "Speech: Fichier" : "Speech: none"
      if focusCommand && announcements.label != expected {
        XCTAssertTrue(
          announcements.wait(for: \.label, toEqual: expected, timeout: executionTimeAllowance))
      }
      XCTAssertEqual(changes.label, before)
      XCTAssertEqual(announcements.label, expected)
      let speech = try service.currentSpeech().utterance
      print("Speech after the reply: \(speech)")
      XCTAssertEqual(speech, focusCommand ? "Fichier" : "File")
      if focusCommand {
        XCTAssertEqual(try service.moveForward().utterance, "File")
      }
      XCTAssertEqual(try service.moveBackward().utterance, "Fichier Bouton")
      XCTAssertEqual(announcements.label, expected)
      try service.disable()
      tap(app, "file-command")
      expect(app.staticTexts["file-menu-count"], "Ouvertures du menu Fichier : 1")
    #else
      throw XCTSkip("VoiceOver automation requires Xcode 27.")
    #endif
  }

  #if compiler(>=6.4)
    @available(iOS 27, *)
    private func enableVoiceOver() throws {
      addTeardownBlock {
        try await MainActor.run {
          let service = XCUIDevice.shared.voiceOverService
          if service.isEnabled { try service.disable() }
        }
      }
      try XCUIDevice.shared.voiceOverService.enable()
    }
  #endif

  private func request(_ focus: HeldFocus, _ path: String, method: String = "POST") async throws {
    let address = try XCTUnwrap(environment[focus.rawValue])
    let endpoint = try XCTUnwrap(URL(string: address + "/probe/" + path))
    guard endpoint.host == "127.0.0.1" else { throw URLError(.unsupportedURL) }
    var request = URLRequest(url: endpoint)
    request.httpMethod = method
    let (data, response) = try await URLSession.shared.data(for: request)
    guard (response as? HTTPURLResponse)?.statusCode == 200, data == Data("ok\n".utf8) else {
      throw URLError(.badServerResponse)
    }
  }
}
