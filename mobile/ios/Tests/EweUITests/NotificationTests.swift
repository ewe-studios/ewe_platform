import EweWire
import FlatBuffers
import Foundation
import XCTest

@testable import EweUI

@MainActor private final class RecordingNotificationCommands: CommandHost {
  var sent: [(title: String, body: String, subtitle: String?)] = []
  func run(_ command: ewe_ui_NativeCommandId, args: [String: Value]) -> Bool { true }
  func sendNotification(title: String, body: String, subtitle: String?) -> Bool {
    sent.append((title: title, body: body, subtitle: subtitle))
    return true
  }
}

final class NotificationTests: XCTestCase {
  @MainActor func testNotificationOverlayDetectionAndCloseButtonVisibility() {
    for classes in [
      "notification-stack toast-top-right",
      "notification-layer",
      "toast-layer",
      "kit-notification-layer",
      "notification-region",
      "notification live-region-polite",
    ] {
      let node = NodeRecord(10, .stack)
      node.props[.utilityClasses] = .text(classes)
      let tokens = classes.split(whereSeparator: { $0.isWhitespace })
      XCTAssertTrue(
        EweScreen.isNotificationOverlay(node, classTokens: tokens),
        "Expected \(classes) to hoist as a floating notification overlay")
    }

    let alertNotice = NodeRecord(11, .stack)
    alertNotice.props[.id] = .text("alert-dialog-notification")
    XCTAssertTrue(EweScreen.isNotificationOverlay(alertNotice, classTokens: []))

    let closeButton = NodeRecord(12, .button)
    closeButton.props[.utilityClasses] = .text("notification-close hover-only")
    XCTAssertFalse(
      EweScreen.isHiddenDesktopElement(closeButton),
      "Touch iOS must keep notification-close buttons visible")

    let diffPlus = NodeRecord(13, .button)
    diffPlus.props[.utilityClasses] = .text("hover-only diff-add-comment")
    #if os(iOS)
      XCTAssertTrue(EweScreen.isHiddenDesktopElement(diffPlus))
    #endif

    let expireButton = NodeRecord(14, .button)
    expireButton.props[.utilityClasses] = .text("toast-expire")
    XCTAssertTrue(EweScreen.isHiddenDesktopElement(expireButton))
  }

  @MainActor func testNativeNotificationCommandDispatchesToCommandHostAndCenter() throws {
    var b = FlatBufferBuilder()
    let titleKey = b.create(string: "title")
    let titleVal = ewe_ui_TextValue.createTextValue(&b, vOffset: b.create(string: "Build Ready"))
    let titleArg = ewe_ui_NativeArg.createNativeArg(
      &b, nameOffset: titleKey, valueType: .text, valueOffset: titleVal)

    let bodyKey = b.create(string: "body")
    let bodyVal = ewe_ui_TextValue.createTextValue(
      &b, vOffset: b.create(string: "Release artifacts uploaded."))
    let bodyArg = ewe_ui_NativeArg.createNativeArg(
      &b, nameOffset: bodyKey, valueType: .text, valueOffset: bodyVal)

    let args = b.createVector(ofOffsets: [titleArg, bodyArg])
    let cmd = ewe_ui_NativeCommand.createNativeCommand(&b, command: .unknown, argsVectorOffset: args)
    let op = ewe_ui_Operation.createOperation(&b, mobileType: .nativecommand, mobileOffset: cmd)
    let msg = ewe_ui_Message.createMessage(&b, operationOffset: op)
    let rows = b.createVector(ofOffsets: [msg])
    let frameBody = ewe_ui_FrameMessage.createFrameMessage(&b, messagesVectorOffset: rows)
    let frame = ewe_ui_Frame.createFrame(
      &b, schemaVersion: 1, kindType: .framemessage, kindOffset: frameBody)
    ewe_ui_Frame.finish(&b, end: frame)

    let host = RecordingNotificationCommands()
    let store = NodeStore(commands: host)
    XCTAssertTrue(store.receive(Data(b.sizedByteArray)))
    XCTAssertTrue(store.reports.isEmpty)
    XCTAssertEqual(host.sent.count, 1)
    XCTAssertEqual(host.sent[0].title, "Build Ready")
    XCTAssertEqual(host.sent[0].body, "Release artifacts uploaded.")

    var delivered: [EweNotificationPayload] = []
    let center = EweNotificationCenter { payload in
      delivered.append(payload)
    }
    let payload = EweNotificationPayload(
      identifier: "test-1", title: "Lunch", body: "Today at 12:00 PM")
    center.post(payload)
    XCTAssertEqual(delivered, [payload])

    #if canImport(UserNotifications)
      let options = ForegroundBannerDelegate.foregroundPresentationOptions
      XCTAssertTrue(options.contains(.banner))
      XCTAssertTrue(options.contains(.list))
      XCTAssertTrue(options.contains(.sound))
    #endif
  }
}
