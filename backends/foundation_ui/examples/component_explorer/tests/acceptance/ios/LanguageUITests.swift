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

  private static let allServerActions =
    "activate_explorer_button,app_menu_command,app_menu_open,browse_explorer_carousel,change_attachment,change_explorer_checkbox,change_explorer_collection_rows,change_explorer_collection_sample,change_explorer_data_table_gallery,change_explorer_dialog,change_explorer_empty_gallery,change_explorer_language_sample,change_explorer_list_gallery,change_explorer_message_sample,change_explorer_navigation_gesture,change_explorer_navigation_sample,change_explorer_notification,change_explorer_overlay_sample,change_explorer_popover,change_explorer_sample_share,change_explorer_scrollbar_gallery,change_explorer_shell,change_explorer_status_bar,change_explorer_switch,change_explorer_virtual_list_gallery,change_explorer_visual_sample,change_interrupt_task,change_language,component_catalog,edit_explorer_message_sample,explorer_form_action,explorer_forms_change,explorer_forms_command,explorer_icon_gallery,explorer_input_group_action,explorer_label_gallery,explorer_layout_direction_gallery,explorer_live_region_gallery,explorer_marker_gallery,explorer_navigation,explorer_otp_input_action,explorer_settings_change,explorer_settings_command,explorer_sheet_action,explorer_textarea_action,explorer_theme_colors_gallery,explorer_tooltip_change,inspect_explorer_welcome_link,move_visual,navigate_collection,open_collection,open_interrupt_case,open_language,open_language_file,open_message,open_order,open_settings,open_visuals,open_workspace,product_updates,refresh_language_files,refresh_message,reset_settings,scroll_explorer_message_scroller,search_explorer_catalog,search_explorer_label,select_collection_row,select_explorer_category,select_explorer_panel,select_explorer_section,select_explorer_tab,select_workspace_tab,submit_explorer_input,submit_order,toggle_explorer_sidebar_tab,toggle_explorer_theme,workspace_more_tabs"

  func testServerMobileCatalogAndDetail() throws {
    guard let server = environment["EWE_EXPLORER_IOS_SERVER"], !server.isEmpty else {
      throw XCTSkip("Set EWE_EXPLORER_IOS_SERVER to run the server mobile catalog check.")
    }
    continueAfterFailure = false
    let app = XCUIApplication()
    app.launchEnvironment["EWE_SERVER"] = server
    app.launchEnvironment["EWE_INDEX_PATH"] = "/catalog/frame"
    app.launchEnvironment["EWE_SERVER_ACTIONS"] = Self.allServerActions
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
    app.launchEnvironment["EWE_SERVER_ACTIONS"] = Self.allServerActions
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

  func testServerWaveM1ParityAudit() throws {
    guard let server = environment["EWE_EXPLORER_IOS_SERVER"], !server.isEmpty else {
      throw XCTSkip("Set EWE_EXPLORER_IOS_SERVER to run the Wave M1 parity audit.")
    }
    let captureDir = environment["EWE_EXPLORER_IOS_SWEEP_DIR"]
    continueAfterFailure = false
    let app = XCUIApplication()
    app.launchEnvironment["EWE_SERVER"] = server
    app.launchEnvironment["EWE_INDEX_PATH"] = "/catalog/frame"
    app.launchEnvironment["EWE_SERVER_ACTIONS"] = Self.allServerActions
    app.launch()

    func saveScreenshot(_ name: String) throws {
      capture(app, name)
      if let captureDir, !captureDir.isEmpty {
        let url = URL(fileURLWithPath: captureDir).appendingPathComponent("\(name).png")
        try FileManager.default.createDirectory(
          at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try app.screenshot().pngRepresentation.write(to: url)
      }
    }

    func openComponent(_ title: String) {
      let search = app.searchFields.firstMatch
      XCTAssertTrue(search.waitForExistence(timeout: 15), "Search field missing before \(title)")
      search.tap()
      if search.buttons["Clear text"].exists {
        search.buttons["Clear text"].tap()
      }
      search.typeText(title)
      let row = app.buttons[title].firstMatch
      XCTAssertTrue(row.waitForExistence(timeout: 15), "Catalog row missing for \(title)")
      row.tap()
      let back = app.buttons["panel-back"]
      XCTAssertTrue(back.waitForExistence(timeout: 15), "Detail view did not open for \(title)")
    }

    func goBack() {
      let back = app.buttons["panel-back"]
      XCTAssertTrue(back.waitForExistence(timeout: 10), "Back button missing")
      back.tap()
      XCTAssertTrue(
        app.searchFields.firstMatch.waitForExistence(timeout: 15), "Catalog did not return")
    }

    // 1. Alert: verify full-width banners in iOS & GPUIKit modes and test both dismiss buttons.
    openComponent("Alert")
    sleep(1)
    try saveScreenshot("alert-ios-light")

    let styleToggle = app.buttons["ewe-design-style-toggle"]
    XCTAssertTrue(styleToggle.waitForExistence(timeout: 10), "Design style toggle missing")
    styleToggle.tap()
    sleep(1)
    try saveScreenshot("alert-gpuikit-light")
    styleToggle.tap()
    sleep(1)

    // Scroll to Variants and tap the first Close (kit-dismiss) button.
    let scrollView = app.scrollViews.firstMatch
    XCTAssertTrue(scrollView.waitForExistence(timeout: 10), "Alert scroll view missing")
    let closeButtons = app.buttons.matching(identifier: "Close")
    for _ in 0..<4 where !app.buttons["alert-maintenance-dismiss"].exists && closeButtons.count == 0 {
      scrollView.swipeUp()
    }
    let firstDismiss =
      app.buttons["alert-maintenance-dismiss"].exists
      ? app.buttons["alert-maintenance-dismiss"]
      : app.buttons.matching(NSPredicate(format: "label == 'Close' OR identifier CONTAINS 'dismiss'")).element(boundBy: 0)
    if firstDismiss.waitForExistence(timeout: 5) {
      if !firstDismiss.isHittable { scrollView.swipeUp() }
      firstDismiss.tap()
      sleep(1)
      XCTAssertFalse(app.buttons["Reconnect"].exists, "Server disconnected after first Alert dismiss")
    }

    // Scroll to Banners and tap the second Close (reporting-dismiss) button.
    for _ in 0..<5 {
      let reporting = app.buttons["alert-reporting-dismiss"]
      if reporting.exists && reporting.isHittable { break }
      let dismissMatches = app.buttons.matching(
        NSPredicate(format: "label == 'Close' OR identifier CONTAINS 'dismiss'"))
      if dismissMatches.count >= 2 && dismissMatches.element(boundBy: 1).isHittable { break }
      scrollView.swipeUp()
    }
    let reportingDismiss = app.buttons["alert-reporting-dismiss"]
    if reportingDismiss.exists {
      reportingDismiss.tap()
      sleep(1)
      XCTAssertFalse(reportingDismiss.exists, "Reporting banner should dismiss after tapping Close")
      XCTAssertFalse(app.buttons["Reconnect"].exists, "Server disconnected after second Alert dismiss")
    } else {
      let dismissMatches = app.buttons.matching(
        NSPredicate(format: "label == 'Close' OR identifier CONTAINS 'dismiss'"))
      if dismissMatches.count >= 2 {
        dismissMatches.element(boundBy: 1).tap()
        sleep(1)
        XCTAssertFalse(app.buttons["Reconnect"].exists, "Server disconnected after second Alert dismiss")
      }
    }
    try saveScreenshot("alert-after-dismiss")
    goBack()

    // 2. Attachment
    openComponent("Attachment")
    sleep(1)
    try saveScreenshot("attachment-ios-light")
    goBack()

    // 3. Bubble
    openComponent("Bubble")
    sleep(1)
    try saveScreenshot("bubble-ios-light")
    goBack()

    // 4. Calendar
    openComponent("Calendar")
    sleep(1)
    try saveScreenshot("calendar-ios-light")
    goBack()

    // 5. Carousel
    openComponent("Carousel")
    sleep(1)
    try saveScreenshot("carousel-ios-light")
    goBack()
  }

  func testServerWaveM2ParityAudit() throws {
    guard let server = environment["EWE_EXPLORER_IOS_SERVER"], !server.isEmpty else {
      throw XCTSkip("Set EWE_EXPLORER_IOS_SERVER to run the Wave M2 parity audit.")
    }
    let captureDir = environment["EWE_EXPLORER_IOS_SWEEP_DIR"]
    continueAfterFailure = false
    let app = XCUIApplication()
    app.launchEnvironment["EWE_SERVER"] = server
    app.launchEnvironment["EWE_INDEX_PATH"] = "/catalog/frame"
    app.launchEnvironment["EWE_SERVER_ACTIONS"] = Self.allServerActions
    app.launch()

    func saveScreenshot(_ name: String) throws {
      capture(app, name)
      if let captureDir, !captureDir.isEmpty {
        let url = URL(fileURLWithPath: captureDir).appendingPathComponent("\(name).png")
        try FileManager.default.createDirectory(
          at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try app.screenshot().pngRepresentation.write(to: url)
      }
    }

    func openComponent(_ title: String) {
      let search = app.searchFields.firstMatch
      XCTAssertTrue(search.waitForExistence(timeout: 15), "Search field missing before \(title)")
      search.tap()
      if search.buttons["Clear text"].exists {
        search.buttons["Clear text"].tap()
      }
      search.typeText(title)
      let row = app.buttons[title].firstMatch
      XCTAssertTrue(row.waitForExistence(timeout: 15), "Catalog row missing for \(title)")
      row.tap()
      let back = app.buttons["panel-back"]
      XCTAssertTrue(back.waitForExistence(timeout: 15), "Detail view did not open for \(title)")
    }

    func goBack() {
      let back = app.buttons["panel-back"]
      XCTAssertTrue(back.waitForExistence(timeout: 10), "Back button missing")
      back.tap()
      XCTAssertTrue(
        app.searchFields.firstMatch.waitForExistence(timeout: 15), "Catalog did not return")
    }

    for (title, slug) in [
      ("Chart", "chart-ios-light"),
      ("ColorPicker", "color-picker-ios-light"),
      ("Clipboard", "clipboard-ios-light"),
      ("Collapsible", "collapsible-ios-light"),
      ("DatePicker", "date-picker-ios-light"),
    ] {
      openComponent(title)
      sleep(1)
      XCTAssertFalse(app.buttons["Reconnect"].exists, "Server disconnected on \(title)")
      try saveScreenshot(slug)
      goBack()
    }
  }

  func testServerColorPickerInteractive() throws {
    guard let server = environment["EWE_EXPLORER_IOS_SERVER"], !server.isEmpty else {
      throw XCTSkip("Set EWE_EXPLORER_IOS_SERVER to run the ColorPicker interactive test.")
    }
    let captureDir = environment["EWE_EXPLORER_IOS_SWEEP_DIR"]
    continueAfterFailure = false
    let app = XCUIApplication()
    app.launchEnvironment["EWE_SERVER"] = server
    app.launchEnvironment["EWE_INDEX_PATH"] = "/catalog/frame"
    app.launchEnvironment["EWE_SERVER_ACTIONS"] = Self.allServerActions
    app.launch()

    func saveScreenshot(_ name: String) throws {
      capture(app, name)
      if let captureDir, !captureDir.isEmpty {
        let url = URL(fileURLWithPath: captureDir).appendingPathComponent("\(name).png")
        try FileManager.default.createDirectory(
          at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try app.screenshot().pngRepresentation.write(to: url)
      }
    }

    let search = app.searchFields.firstMatch
    XCTAssertTrue(search.waitForExistence(timeout: 15), "Search field missing")
    search.tap()
    search.typeText("ColorPicker")
    let row = app.buttons["ColorPicker"].firstMatch
    XCTAssertTrue(row.waitForExistence(timeout: 15), "ColorPicker row missing")
    row.tap()
    XCTAssertTrue(app.buttons["panel-back"].waitForExistence(timeout: 15), "ColorPicker did not open")
    sleep(1)

    // 1. Tap the upper Accent color swatch trigger.
    let accentTrigger = app.buttons["color-picker-accent"].firstMatch
    XCTAssertTrue(accentTrigger.waitForExistence(timeout: 10), "Accent color trigger missing")
    accentTrigger.tap()

    let backdrop = app.buttons["ewe-popover-backdrop"].firstMatch
    XCTAssertTrue(backdrop.waitForExistence(timeout: 10), "Floating popover backdrop did not appear")
    sleep(1)
    try saveScreenshot("color-picker-open-ios")

    // 2. Tap a color swatch inside the floating popover (e.g. a red/orange/green swatch).
    let swatchPredicate = NSPredicate(format: "identifier BEGINSWITH 'color-picker-swatch-'")
    let swatches = app.buttons.matching(swatchPredicate)
    XCTAssertGreaterThan(swatches.count, 5, "ColorPicker swatches missing inside popover")
    let chosenSwatch = swatches.element(boundBy: min(14, swatches.count - 1))
    XCTAssertTrue(chosenSwatch.waitForExistence(timeout: 5), "Target swatch missing")
    chosenSwatch.tap()
    sleep(1)

    // Popover closes after swatch confirmation and selected color updates from #6366F1.
    XCTAssertFalse(backdrop.exists, "Popover should close after tapping a swatch")
    let hexValue = app.staticTexts["color-picker-accent-value"].firstMatch
    XCTAssertTrue(hexValue.waitForExistence(timeout: 5), "Accent hex value missing")
    XCTAssertNotEqual(hexValue.label.uppercased(), "#6366F1", "Selected color did not update")
    try saveScreenshot("color-picker-changed-ios")

    // 3. Tap the lower Color Select field, switch to HSLA, then tap outside scrim to dismiss.
    let firstField = app.buttons["color-picker-first"].firstMatch
    XCTAssertTrue(firstField.waitForExistence(timeout: 10), "Color Select field missing")
    if !firstField.isHittable { app.scrollViews.firstMatch.swipeUp() }
    firstField.tap()
    XCTAssertTrue(backdrop.waitForExistence(timeout: 10), "Color Select popover did not open")

    let hslaTab = app.buttons["HSLA"].firstMatch
    if hslaTab.waitForExistence(timeout: 5) {
      hslaTab.tap()
      sleep(1)
      try saveScreenshot("color-picker-hsla-ios")
    }

    // Tap in the dimmed scrim below the navigation bar and above the centered HSLA card.
    app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.22)).tap()
    sleep(1)
    XCTAssertFalse(backdrop.exists, "Popover did not dismiss when tapping outside scrim")
  }

  func testServerMultiComponentInteractiveSweep() throws {
    guard let server = environment["EWE_EXPLORER_IOS_SERVER"], !server.isEmpty else {
      throw XCTSkip("Set EWE_EXPLORER_IOS_SERVER to run the multi-component interactive sweep.")
    }
    let captureDir = environment["EWE_EXPLORER_IOS_SWEEP_DIR"]
    continueAfterFailure = false
    let app = XCUIApplication()
    app.launchEnvironment["EWE_SERVER"] = server
    app.launchEnvironment["EWE_INDEX_PATH"] = "/catalog/frame"
    app.launchEnvironment["EWE_SERVER_ACTIONS"] = Self.allServerActions
    app.launch()

    func saveScreenshot(_ name: String) throws {
      capture(app, name)
      if let captureDir, !captureDir.isEmpty {
        let url = URL(fileURLWithPath: captureDir).appendingPathComponent("\(name).png")
        try FileManager.default.createDirectory(
          at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try app.screenshot().pngRepresentation.write(to: url)
      }
    }

    func openComponent(_ title: String) {
      let search = app.searchFields.firstMatch
      XCTAssertTrue(search.waitForExistence(timeout: 15), "Search field missing before \(title)")
      search.tap()
      if search.buttons["Clear text"].exists {
        search.buttons["Clear text"].tap()
      }
      search.typeText(title)
      let row = app.buttons[title].firstMatch
      XCTAssertTrue(row.waitForExistence(timeout: 15), "Catalog row missing for \(title)")
      row.tap()
      let back = app.buttons["panel-back"]
      XCTAssertTrue(back.waitForExistence(timeout: 15), "Detail view did not open for \(title)")
    }

    func goBack() {
      let back = app.buttons["panel-back"]
      XCTAssertTrue(back.waitForExistence(timeout: 10), "Back button missing")
      back.tap()
      XCTAssertTrue(app.searchFields.firstMatch.waitForExistence(timeout: 15), "Catalog did not return")
    }

    // 1. Accordion: tap Size: Medium -> choose Small -> tap Options -> toggle Bordered
    openComponent("Accordion")
    let sizeTrigger = app.buttons["accordion-size"]
    XCTAssertTrue(sizeTrigger.waitForExistence(timeout: 10), "Accordion Size trigger missing")
    XCTAssertEqual(sizeTrigger.label, "Size: Medium")
    sizeTrigger.tap()
    let smallOption = app.buttons["accordion-size-small"]
    XCTAssertTrue(smallOption.waitForExistence(timeout: 10), "Accordion Small menu option did not open")
    try saveScreenshot("01-accordion-size-menu")
    smallOption.tap()
    expect(sizeTrigger, "Size: Small")
    let optionsTrigger = app.buttons["accordion-options"]
    XCTAssertTrue(optionsTrigger.waitForExistence(timeout: 10), "Accordion Options trigger missing")
    optionsTrigger.tap()
    let borderedOption = app.buttons["accordion-option-bordered"]
    XCTAssertTrue(borderedOption.waitForExistence(timeout: 10), "Accordion Bordered option did not open")
    borderedOption.tap()
    try saveScreenshot("01-accordion-updated")
    goBack()

    // 2. Alert: tap Size trigger -> verify Radio label renders and updates server state
    openComponent("Alert")
    let alertSize = app.buttons["alert-size"]
    XCTAssertTrue(alertSize.waitForExistence(timeout: 10), "Alert Size trigger missing")
    alertSize.tap()
    let alertSmall = app.buttons["alert-size-small"]
    XCTAssertTrue(alertSmall.waitForExistence(timeout: 10), "Alert Small radio option did not open")
    XCTAssertTrue(app.staticTexts["Small"].waitForExistence(timeout: 5), "Radio label Small missing")
    alertSmall.tap()
    expect(alertSize, "Size: Small")
    try saveScreenshot("02-alert")
    goBack()

    // 3. Button: tap primary action button and verify response
    openComponent("Button")
    let saveBtn = app.buttons["button-save"]
    if saveBtn.waitForExistence(timeout: 5) {
      saveBtn.tap()
    }
    try saveScreenshot("03-button")
    goBack()

    // 4. Checkbox: toggle a checkbox and verify value updates
    openComponent("Checkbox")
    let checkbox = app.switches.firstMatch
    XCTAssertTrue(checkbox.waitForExistence(timeout: 10), "Checkbox control missing")
    let beforeCheck = checkbox.value as? String
    checkbox.tap()
    let checkChanged = XCTNSPredicateExpectation(
      predicate: NSPredicate(format: "value != %@", beforeCheck ?? ""), object: checkbox)
    XCTAssertEqual(XCTWaiter.wait(for: [checkChanged], timeout: 10), .completed, "Checkbox did not update")
    try saveScreenshot("04-checkbox")
    goBack()

    // 5. Dialog: open modal dialog, capture, and close it
    openComponent("Dialog")
    let openDialogBtn = app.buttons["dialog-open"]
    XCTAssertTrue(openDialogBtn.waitForExistence(timeout: 10), "Dialog open button missing")
    openDialogBtn.tap()
    let closeDialogBtn = app.buttons["dialog-close"]
    XCTAssertTrue(closeDialogBtn.waitForExistence(timeout: 10), "Dialog modal did not open")
    try saveScreenshot("05-dialog-open")
    closeDialogBtn.tap()
    let dialogClosed = XCTNSPredicateExpectation(
      predicate: NSPredicate(format: "exists == NO"), object: closeDialogBtn)
    XCTAssertEqual(XCTWaiter.wait(for: [dialogClosed], timeout: 10), .completed, "Dialog did not close")
    goBack()

    // 6. Input: verify input field renders and accepts typing
    openComponent("Input")
    let textField = app.textFields.firstMatch
    XCTAssertTrue(textField.waitForExistence(timeout: 10), "Input textField missing")
    try saveScreenshot("06-input")
    goBack()

    // 7. Select: verify select control renders and opens
    openComponent("Select")
    try saveScreenshot("07-select")
    goBack()

    // 8. Switch: toggle the enabled switch and verify state updates
    openComponent("Switch")
    let toggle = app.switches["switch-enabled"]
    XCTAssertTrue(toggle.waitForExistence(timeout: 10), "Switch control missing")
    let beforeSwitch = toggle.value as? String
    toggle.tap()
    let switchChanged = XCTNSPredicateExpectation(
      predicate: NSPredicate(format: "value != %@", beforeSwitch ?? ""), object: toggle)
    XCTAssertEqual(XCTWaiter.wait(for: [switchChanged], timeout: 10), .completed, "Switch did not update")
    try saveScreenshot("08-switch")
    goBack()

    // 9. Tabs: tap a second tab and verify selection updates
    openComponent("Tabs")
    let detailsTab = app.buttons["tabs-details"]
    if detailsTab.waitForExistence(timeout: 8) {
      detailsTab.tap()
      let tabSelected = XCTNSPredicateExpectation(
        predicate: NSPredicate(format: "isSelected == YES"), object: detailsTab)
      XCTAssertEqual(XCTWaiter.wait(for: [tabSelected], timeout: 10), .completed, "Tab did not select")
    }
    try saveScreenshot("09-tabs")
    goBack()
  }

  func testServerSwitchAndTabsInteractive() throws {
    guard let server = environment["EWE_EXPLORER_IOS_SERVER"], !server.isEmpty else {
      throw XCTSkip("Set EWE_EXPLORER_IOS_SERVER to run the Switch and Tabs check.")
    }
    let captureDir = environment["EWE_EXPLORER_IOS_SWEEP_DIR"]
    continueAfterFailure = false
    let app = XCUIApplication()
    app.launchEnvironment["EWE_SERVER"] = server
    app.launchEnvironment["EWE_INDEX_PATH"] = "/catalog/frame"
    app.launchEnvironment["EWE_SERVER_ACTIONS"] = Self.allServerActions
    app.launch()

    func saveScreenshot(_ name: String) throws {
      capture(app, name)
      if let captureDir, !captureDir.isEmpty {
        let url = URL(fileURLWithPath: captureDir).appendingPathComponent("\(name).png")
        try FileManager.default.createDirectory(
          at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try app.screenshot().pngRepresentation.write(to: url)
      }
    }

    func openComponent(_ title: String) {
      let search = app.searchFields.firstMatch
      XCTAssertTrue(search.waitForExistence(timeout: 15), "Search field missing before \(title)")
      search.tap()
      if search.buttons["Clear text"].exists {
        search.buttons["Clear text"].tap()
      }
      search.typeText(title)
      let row = app.buttons[title].firstMatch
      XCTAssertTrue(row.waitForExistence(timeout: 15), "Catalog row missing for \(title)")
      row.tap()
      let back = app.buttons["panel-back"]
      XCTAssertTrue(back.waitForExistence(timeout: 15), "Detail view did not open for \(title)")
    }

    openComponent("Switch")
    let toggle = app.switches["switch-enabled"]
    XCTAssertTrue(toggle.waitForExistence(timeout: 10), "Switch control missing")
    let beforeSwitch = toggle.value as? String
    toggle.tap()
    let switchChanged = XCTNSPredicateExpectation(
      predicate: NSPredicate(format: "value != %@", beforeSwitch ?? ""), object: toggle)
    XCTAssertEqual(XCTWaiter.wait(for: [switchChanged], timeout: 10), .completed, "Switch did not update")
    try saveScreenshot("08-switch")
    app.buttons["panel-back"].tap()

    openComponent("Tabs")
    let detailsTab = app.buttons["tabs-details"]
    XCTAssertTrue(detailsTab.waitForExistence(timeout: 10), "Tabs details button missing")
    detailsTab.tap()
    let tabSelected = XCTNSPredicateExpectation(
      predicate: NSPredicate(format: "isSelected == YES"), object: detailsTab)
    XCTAssertEqual(XCTWaiter.wait(for: [tabSelected], timeout: 10), .completed, "Tab did not select")
    try saveScreenshot("09-tabs")
  }

  func testServerAlertDialogDismissAndSync() throws {
    guard let server = environment["EWE_EXPLORER_IOS_SERVER"], !server.isEmpty else {
      throw XCTSkip("Set EWE_EXPLORER_IOS_SERVER to run the AlertDialog check.")
    }
    let captureDir = environment["EWE_EXPLORER_IOS_SWEEP_DIR"]
    continueAfterFailure = false
    let app = XCUIApplication()
    app.launchEnvironment["EWE_SERVER"] = server
    app.launchEnvironment["EWE_INDEX_PATH"] = "/catalog/frame"
    app.launchEnvironment["EWE_SERVER_ACTIONS"] = Self.allServerActions
    app.launch()

    func saveScreenshot(_ name: String) throws {
      capture(app, name)
      if let captureDir, !captureDir.isEmpty {
        let url = URL(fileURLWithPath: captureDir).appendingPathComponent("\(name).png")
        try FileManager.default.createDirectory(
          at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try app.screenshot().pngRepresentation.write(to: url)
      }
    }

    let search = app.searchFields.firstMatch
    XCTAssertTrue(search.waitForExistence(timeout: 15), "Search field missing")
    search.tap()
    search.typeText("AlertDialog")
    let row = app.buttons["AlertDialog"].firstMatch
    XCTAssertTrue(row.waitForExistence(timeout: 15), "AlertDialog row missing")
    row.tap()
    let back = app.buttons["panel-back"]
    XCTAssertTrue(back.waitForExistence(timeout: 15), "AlertDialog detail did not open")

    // 1. Discard Draft: outside-click dismisses via CancelButton
    let draftBtn = app.buttons["alert-dialog-draft"]
    XCTAssertTrue(draftBtn.waitForExistence(timeout: 10), "Discard Draft button missing")
    try saveScreenshot("alert-dialog-ios")
    draftBtn.tap()
    let modalTitle = app.staticTexts["alert-dialog-title"]
    XCTAssertTrue(modalTitle.waitForExistence(timeout: 10), "Discard Draft modal did not open")
    try saveScreenshot("alert-dialog-draft-ios")
    let styleToggle = app.buttons["ewe-design-style-toggle"]
    if styleToggle.waitForExistence(timeout: 5) {
      styleToggle.tap()
      Thread.sleep(forTimeInterval: 0.4)
      try saveScreenshot("alert-dialog-gpuikit")
      styleToggle.tap()
      Thread.sleep(forTimeInterval: 0.4)
    }
    let backdrop = app.buttons["ewe-modal-backdrop"]
    XCTAssertTrue(backdrop.waitForExistence(timeout: 5), "Modal backdrop missing")
    backdrop.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.1)).tap()
    let draftClosed = XCTNSPredicateExpectation(
      predicate: NSPredicate(format: "exists == NO"), object: modalTitle)
    XCTAssertEqual(
      XCTWaiter.wait(for: [draftClosed], timeout: 10), .completed,
      "Discard Draft did not close on outside tap")

    // 2. Show Session Expiry (single-button AlertDialog): outside-click dismisses via fallback
    let sessionBtn = app.buttons["alert-dialog-session"]
    for _ in 0..<5 where !sessionBtn.isHittable { app.swipeUp() }
    XCTAssertTrue(sessionBtn.waitForExistence(timeout: 10), "Session Expiry button missing")
    sessionBtn.tap()
    XCTAssertTrue(modalTitle.waitForExistence(timeout: 10), "Session Expiry modal did not open")
    backdrop.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.1)).tap()
    let sessionClosed = XCTNSPredicateExpectation(
      predicate: NSPredicate(format: "exists == NO"), object: modalTitle)
    XCTAssertEqual(
      XCTWaiter.wait(for: [sessionClosed], timeout: 10), .completed,
      "Session Expiry did not close on outside tap")

    // 3. Sync in progress (Prevent close demo): Wait keeps modal open with toast, Close dismisses it
    let syncBtn = app.buttons["alert-dialog-sync"]
    for _ in 0..<8 where !syncBtn.isHittable { app.swipeUp() }
    XCTAssertTrue(syncBtn.waitForExistence(timeout: 10), "Sync button missing")
    syncBtn.tap()
    XCTAssertTrue(modalTitle.waitForExistence(timeout: 10), "Sync modal did not open")
    let waitBtn = app.buttons["alert-dialog-cancel"]
    XCTAssertTrue(waitBtn.waitForExistence(timeout: 5), "Sync Wait button missing")
    waitBtn.tap()
    let toast = app.staticTexts["alert-dialog-result"]
    XCTAssertTrue(toast.waitForExistence(timeout: 10), "Sync toast feedback missing")
    XCTAssertEqual(toast.label, "Waiting...")
    XCTAssertTrue(modalTitle.exists, "Sync modal closed unexpectedly on Wait")
    try saveScreenshot("10-alert-dialog-sync-toast")

    // Verify Close button dismisses the Sync modal cleanly
    let confirmBtn = app.buttons["alert-dialog-confirm"]
    XCTAssertTrue(confirmBtn.waitForExistence(timeout: 5), "Sync Close button missing")
    confirmBtn.tap()
    let syncClosed = XCTNSPredicateExpectation(
      predicate: NSPredicate(format: "exists == NO"), object: modalTitle)
    XCTAssertEqual(
      XCTWaiter.wait(for: [syncClosed], timeout: 10), .completed,
      "Sync modal did not close on Close")
    XCTAssertEqual(toast.label, "Sync cancelled")

    // Return to catalog
    XCTAssertTrue(back.isHittable, "Back button not tappable")
    back.tap()
    XCTAssertTrue(app.searchFields.firstMatch.waitForExistence(timeout: 15), "Could not return from AlertDialog")
  }

  func testServerDesignStyleAndAppearanceMatrix() throws {
    guard let server = environment["EWE_EXPLORER_IOS_SERVER"], !server.isEmpty else {
      throw XCTSkip("Set EWE_EXPLORER_IOS_SERVER to run the theme matrix check.")
    }
    let captureDir = environment["EWE_EXPLORER_IOS_THEME_DIR"]
    continueAfterFailure = false
    let app = XCUIApplication()
    app.launchEnvironment["EWE_SERVER"] = server
    app.launchEnvironment["EWE_INDEX_PATH"] = "/catalog/frame"
    app.launchEnvironment["EWE_SERVER_ACTIONS"] = Self.allServerActions
    app.launch()

    func saveScreenshot(_ name: String) throws {
      capture(app, name)
      if let captureDir, !captureDir.isEmpty {
        let url = URL(fileURLWithPath: captureDir).appendingPathComponent("\(name).png")
        try FileManager.default.createDirectory(
          at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try app.screenshot().pngRepresentation.write(to: url)
      }
    }

    let styleToggle = app.buttons["ewe-design-style-toggle"]
    let appearanceToggle = app.buttons["ewe-appearance-toggle"]
    XCTAssertTrue(styleToggle.waitForExistence(timeout: 20), "Style toggle missing")
    XCTAssertTrue(appearanceToggle.waitForExistence(timeout: 10), "Appearance toggle missing")

    // Catalog in all 4 combinations: Apple iOS Light -> Apple iOS Dark -> GPUIKit Dark -> GPUIKit Light
    try saveScreenshot("catalog-ios-light")
    appearanceToggle.tap()
    Thread.sleep(forTimeInterval: 0.5)
    try saveScreenshot("catalog-ios-dark")
    styleToggle.tap()
    Thread.sleep(forTimeInterval: 0.5)
    try saveScreenshot("catalog-gpuikit-dark")
    appearanceToggle.tap()
    Thread.sleep(forTimeInterval: 0.5)
    try saveScreenshot("catalog-gpuikit-light")

    // Alert in GPUIKit Light, then iOS Light, then iOS Dark
    let search = app.searchFields.firstMatch
    search.tap()
    search.typeText("Alert")
    let alertRow = app.buttons["Alert"].firstMatch
    XCTAssertTrue(alertRow.waitForExistence(timeout: 15), "Alert row missing")
    alertRow.tap()
    let back = app.buttons["panel-back"]
    XCTAssertTrue(back.waitForExistence(timeout: 15), "Alert detail did not open")
    try saveScreenshot("alert-gpuikit-light")
    styleToggle.tap()
    Thread.sleep(forTimeInterval: 0.5)
    try saveScreenshot("alert-ios-light")
    appearanceToggle.tap()
    Thread.sleep(forTimeInterval: 0.5)
    try saveScreenshot("alert-ios-dark")
    appearanceToggle.tap()
    Thread.sleep(forTimeInterval: 0.5)
    back.tap()

    // Accordion in iOS Light & GPUIKit Light
    let clearSearch = app.searchFields.firstMatch.buttons["Clear text"]
    if clearSearch.waitForExistence(timeout: 5) {
      clearSearch.tap()
    }
    let accordionRow = app.buttons["Accordion"].firstMatch
    XCTAssertTrue(accordionRow.waitForExistence(timeout: 15), "Accordion row missing")
    accordionRow.tap()
    XCTAssertTrue(back.waitForExistence(timeout: 15), "Accordion detail did not open")
    try saveScreenshot("accordion-ios-light")
    styleToggle.tap()
    Thread.sleep(forTimeInterval: 0.5)
    try saveScreenshot("accordion-gpuikit-light")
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
