import EweWire
import FlatBuffers
import XCTest

@testable import EweUI

@MainActor private final class RecordingCommands: CommandHost {
  var seen: [ewe_ui_NativeCommandId] = []
  func run(_ command: ewe_ui_NativeCommandId, args: [String: Value]) -> Bool {
    seen.append(command)
    return true
  }
}

final class MobileOperationTests: XCTestCase {
  @MainActor func testNativeCommandsWebViewAndCustomBehaviour() async throws {
    var b = FlatBufferBuilder()
    var messages: [Offset] = []
    func row(_ kind: ewe_ui_MobileOperation, _ body: Offset) {
      let op = ewe_ui_Operation.createOperation(&b, mobileType: kind, mobileOffset: body)
      messages.append(ewe_ui_Message.createMessage(&b, operationOffset: op))
    }
    let haptic = ewe_ui_NativeCommand.createNativeCommand(&b, command: .haptic)
    row(.nativecommand, haptic)
    let unknown = ewe_ui_NativeCommand.createNativeCommand(&b)
    row(.nativecommand, unknown)
    let url = b.create(string: "https://example.com/view")
    let web = ewe_ui_MountWebView.createMountWebView(&b, nodeId: 70, parentId: 1, urlOffset: url)
    row(.mountwebview, web)
    let name = b.create(string: "pull_to_refresh")
    let custom = ewe_ui_MobileBehaviour.createMobileBehaviour(&b, nodeId: 70, customOffset: name)
    row(.mobilebehaviour, custom)
    let rows = b.createVector(ofOffsets: messages)
    let body = ewe_ui_FrameMessage.createFrameMessage(&b, messagesVectorOffset: rows)
    let frame = ewe_ui_Frame.createFrame(
      &b, schemaVersion: 1, kindType: .framemessage, kindOffset: body)
    ewe_ui_Frame.finish(&b, end: frame)
    let host = RecordingCommands()
    let store = NodeStore(commands: host)
    let node = try XCTUnwrap(store.make(70, .stack, 0))
    store.behaviours.register("pull_to_refresh") { view, _ in view }
    XCTAssertTrue(store.receive(Data(b.sizedByteArray)))
    XCTAssertEqual(host.seen, [.haptic])
    XCTAssertEqual(store.reports, [Report(code: "UnknownCommand", row: 1)])
    XCTAssertEqual(node.webViewURL, "https://example.com/view")
    XCTAssertEqual(node.webViewParent, 1)
    XCTAssertEqual(node.behaviours, ["pull_to_refresh"])
  }

  @MainActor func testDrawingPropertyDecodesFromSetPropAndColumnarBatch() throws {
    func buildDrawingPayload() -> [UInt8] {
      var db = FlatBufferBuilder()
      let name = db.create(string: "series_line")
      ewe_ui_DrawingMark.startVectorOfCommands(4, in: &db)
      _ = db.create(struct: ewe_ui_DrawingCommand(
        verb: .close, x: 0, y: 0, controlX: 0, controlY: 0, nextControlX: 0, nextControlY: 0))
      _ = db.create(struct: ewe_ui_DrawingCommand(
        verb: .cubic, x: 0.9, y: 0.2, controlX: 0.4, controlY: 0.3,
        nextControlX: 0.7, nextControlY: 0.1))
      _ = db.create(struct: ewe_ui_DrawingCommand(
        verb: .line, x: 0.5, y: 0.4, controlX: 0, controlY: 0, nextControlX: 0, nextControlY: 0))
      _ = db.create(struct: ewe_ui_DrawingCommand(
        verb: .move, x: 0.1, y: 0.8, controlX: 0, controlY: 0, nextControlX: 0, nextControlY: 0))
      let cmds = db.endVector(len: 4)
      let mark = ewe_ui_DrawingMark.createDrawingMark(
        &db, nameOffset: name, color: 0x2563EBFF, strokeWidth: 0.04, commandsVectorOffset: cmds)
      let marks = db.createVector(ofOffsets: [mark])
      let value = ewe_ui_DrawingValue.createDrawingValue(&db, fit: .contain, marksVectorOffset: marks)
      db.finish(offset: value)
      return db.sizedByteArray
    }

    let expected = DrawingSpec(
      fit: .contain,
      marks: [
        DrawingMark(
          name: "series_line",
          color: 0x2563EBFF,
          strokeWidth: 0.04,
          commands: [
            .move(0.1, 0.8),
            .line(0.5, 0.4),
            .cubic(0.4, 0.3, 0.7, 0.1, 0.9, 0.2),
            .close,
          ])
      ])

    // 1. Direct SetProp decoding.
    var b = FlatBufferBuilder()
    let name = b.create(string: "series_line")
    ewe_ui_DrawingMark.startVectorOfCommands(4, in: &b)
    _ = b.create(struct: ewe_ui_DrawingCommand(
      verb: .close, x: 0, y: 0, controlX: 0, controlY: 0, nextControlX: 0, nextControlY: 0))
    _ = b.create(struct: ewe_ui_DrawingCommand(
      verb: .cubic, x: 0.9, y: 0.2, controlX: 0.4, controlY: 0.3,
      nextControlX: 0.7, nextControlY: 0.1))
    _ = b.create(struct: ewe_ui_DrawingCommand(
      verb: .line, x: 0.5, y: 0.4, controlX: 0, controlY: 0, nextControlX: 0, nextControlY: 0))
    _ = b.create(struct: ewe_ui_DrawingCommand(
      verb: .move, x: 0.1, y: 0.8, controlX: 0, controlY: 0, nextControlX: 0, nextControlY: 0))
    let cmds = b.endVector(len: 4)
    let mark = ewe_ui_DrawingMark.createDrawingMark(
      &b, nameOffset: name, color: 0x2563EBFF, strokeWidth: 0.04, commandsVectorOffset: cmds)
    let marks = b.createVector(ofOffsets: [mark])
    let drawingOffset = ewe_ui_DrawingValue.createDrawingValue(
      &b, fit: .contain, marksVectorOffset: marks)
    let setProp = ewe_ui_SetProp.createSetProp(
      &b, nodeId: 80, prop: .drawing, valueType: .drawing, valueOffset: drawingOffset)
    let op = ewe_ui_Operation.createOperation(&b, uiType: .setprop, uiOffset: setProp)
    let msg = ewe_ui_Message.createMessage(&b, operationOffset: op)
    let rows = b.createVector(ofOffsets: [msg])
    let body = ewe_ui_FrameMessage.createFrameMessage(&b, messagesVectorOffset: rows)
    let frame = ewe_ui_Frame.createFrame(
      &b, schemaVersion: 1, kindType: .framemessage, kindOffset: body)
    ewe_ui_Frame.finish(&b, end: frame)

    let store = NodeStore()
    let directNode = try XCTUnwrap(store.make(80, .drawingSurface, 0))
    XCTAssertTrue(store.receive(Data(b.sizedByteArray)))
    XCTAssertTrue(store.reports.isEmpty)
    XCTAssertEqual(directNode.props[.drawing], .drawing(expected))

    // 2. ColumnarBatch decoding.
    let blob = buildDrawingPayload()
    var cb = FlatBufferBuilder()
    let opCodes = cb.createVector([ewe_ui_UiOperation.setprop.rawValue])
    let nodeIds = cb.createVector([UInt32(81)])
    let argA = cb.createVector([UInt32(ewe_ui_PropId.drawing.rawValue)])
    let argB = cb.createVector([UInt32(0)])
    let blobAOff = cb.createVector([UInt32(0), UInt32(blob.count)])
    let blobBOff = cb.createVector([UInt32(0), UInt32(0)])
    let blobBytes = cb.createVector(blob)
    let batch = ewe_ui_ColumnarBatch.createColumnarBatch(
      &cb, opCodesVectorOffset: opCodes, nodeIdsVectorOffset: nodeIds,
      argAVectorOffset: argA, argBVectorOffset: argB,
      blobAOffVectorOffset: blobAOff, blobBOffVectorOffset: blobBOff,
      blobBytesVectorOffset: blobBytes)
    let cop = ewe_ui_Operation.createOperation(&cb, columnarOffset: batch)
    let cmsg = ewe_ui_Message.createMessage(&cb, operationOffset: cop)
    let crows = cb.createVector(ofOffsets: [cmsg])
    let cbody = ewe_ui_FrameMessage.createFrameMessage(&cb, messagesVectorOffset: crows)
    let cframe = ewe_ui_Frame.createFrame(
      &cb, schemaVersion: 1, kindType: .framemessage, kindOffset: cbody)
    ewe_ui_Frame.finish(&cb, end: cframe)

    let columnarNode = try XCTUnwrap(store.make(81, .drawingSurface, 0))
    XCTAssertTrue(store.receive(Data(cb.sizedByteArray)))
    XCTAssertTrue(store.reports.isEmpty)
    XCTAssertEqual(columnarNode.props[.drawing], .drawing(expected))
  }

  @MainActor func testExternalLinkDispatchesOpenUrlCommand() throws {
    @MainActor final class NoopCore: ActionCore {
      func applyCapsFrame(_ frame: Data) throws {}
      func trigger(reference: String, event: EventInput) async throws -> Data? { nil }
    }
    let host = RecordingCommands()
    let store = NodeStore(commands: host)
    let bridge = EventBridge(store: store, core: NoopCore())
    let screen = EweScreen(store: store, bridge: bridge)
    let link = try XCTUnwrap(store.make(90, .button, 0))
    link.props[.utilityClasses] = .text("description-link external-link")
    link.props[.value] = .text("https://example.com/docs")
    screen.sendButton(link, draft: nil)
    XCTAssertEqual(host.seen, [.openUrl])
  }
}
