import EweWire
import FlatBuffers
import Foundation
import Observation
import SwiftUI
import XCTest

@testable import EweUI

private func textFrame(_ sequence: UInt64, _ label: String, node: UInt32 = 42, ack: UInt64 = 0)
  -> Data
{
  var b = FlatBufferBuilder()
  let string = b.create(string: label)
  let text = ewe_ui_SetText.createSetText(&b, nodeId: node, textOffset: string)
  let op = ewe_ui_Operation.createOperation(&b, uiType: .settext, uiOffset: text)
  let message = ewe_ui_Message.createMessage(&b, operationOffset: op)
  let messages = b.createVector(ofOffsets: [message])
  let body = ewe_ui_FrameMessage.createFrameMessage(&b, ack: ack, messagesVectorOffset: messages)
  let frame = ewe_ui_Frame.createFrame(
    &b, schemaVersion: 1, streamId: 9, sequenceId: sequence, kindType: .framemessage,
    kindOffset: body)
  ewe_ui_Frame.finish(&b, end: frame)
  return Data(b.sizedByteArray)
}

@MainActor private final class CapturingCore: ActionCore {
  var events: [EventInput] = []
  var capabilities: [Data] = []
  var invoked: (() -> Void)?
  var fail = false
  func applyCapsFrame(_ frame: Data) throws { capabilities.append(frame) }
  func trigger(reference: String, event: EventInput) async throws -> Data? {
    events.append(event)
    invoked?()
    if fail { throw CocoaError(.coderInvalidValue) }
    return nil
  }
}

@MainActor private final class FakeChannel: Channel {
  var closed = false
  func close() { closed = true }
}
@MainActor private final class FakeChannels: ChannelFactory {
  var connections: [(UInt64, FakeChannel)] = []
  var receiveFrames: [@MainActor (Data) -> Void] = []
  func open(
    endpoint: URL, transport: String, streamId: UInt64, resumeFrom: UInt64,
    onFrame: @escaping @MainActor (Data) -> Void, onError: @escaping @MainActor (String) -> Void
  ) -> any Channel {
    let channel = FakeChannel()
    connections.append((resumeFrom, channel))
    receiveFrames.append(onFrame)
    return channel
  }
}

final class RendererTests: XCTestCase {
  @MainActor func testCommandLanguageChangesWithoutReplacingTheNamedControl() throws {
    let store = NodeStore()
    let command = try XCTUnwrap(store.make(40, .button, 0))
    command.props[.id] = .text("file-command")
    let replacement = try XCTUnwrap(store.make(41, .button, 0))
    replacement.props[.id] = .text("file-command")
    replacement.props[.a11yLabel] = .text("Fichier")
    XCTAssertEqual(command.renderIdentity, replacement.renderIdentity)
    XCTAssertNotEqual(command.renderIdentity, try XCTUnwrap(store.make(42, .button, 0)).renderIdentity)
    let page = try XCTUnwrap(store.make(43, .stack, 0))
    XCTAssertNil(page.renderLocale)
    XCTAssertNil(page.renderDirection)
    page.props[.lang] = .text("ar")
    page.props[.dir] = .text("rtl")
    XCTAssertEqual(page.renderLocale?.identifier, "ar")
    XCTAssertEqual(page.renderDirection, .rightToLeft)
    replacement.props[.lang] = .text("fr")
    replacement.props[.dir] = .text("ltr")
    XCTAssertEqual(replacement.renderLocale?.identifier, "fr")
    XCTAssertEqual(replacement.renderDirection, .leftToRight)
    replacement.props[.dir] = .text("auto")
    XCTAssertNil(replacement.renderDirection)
  }

  @MainActor func testOrderingAndObservation() async throws {
    let store = NodeStore()
    let a = try XCTUnwrap(store.make(42, .button, 0))
    let b = try XCTUnwrap(store.make(43, .text, 0))
    let observed = expectation(description: "updated node")
    let other = expectation(description: "unmodified node")
    other.isInverted = true
    withObservationTracking({ _ = a.text }, onChange: { observed.fulfill() })
    withObservationTracking({ _ = b.text }, onChange: { other.fulfill() })
    store.setCursor(stream: 9, sequence: 1)
    store.receive(textFrame(3, "three"))
    XCTAssertNil(a.text)
    store.receive(textFrame(20, "answer", ack: 5))
    XCTAssertEqual(a.text, "answer")
    store.receive(textFrame(2, "two"))
    XCTAssertEqual(a.text, "three")
    store.receive(textFrame(2, "replayed"))
    XCTAssertEqual(a.text, "three")
    await fulfillment(of: [observed, other], timeout: 0.05)
  }

  @MainActor func testGapReconnectsAndRemovalCloses() async throws {
    let channels = FakeChannels()
    let host = LiveMountHost(factory: channels)
    let store = NodeStore(live: host, sleep: { _ in await Task.yield() })
    let mount = try XCTUnwrap(store.make(50, .stack, 0))
    mount.live = LiveSpec(
      kind: "Stream", channelID: 9, transport: "Sse", endpoint: "/count", resumeFrom: 0)
    host.reconcile(store)
    XCTAssertTrue(channels.connections.isEmpty)
    store.insert(50, 1, 0)
    host.reconcile(store)
    let gap = expectation(description: "resume from cursor")
    store.setCursor(stream: 9, sequence: 7)
    store.onGap = { stream, cursor in
      XCTAssertEqual(stream, 9)
      XCTAssertEqual(cursor, 7)
      gap.fulfill()
    }
    store.receive(textFrame(9, "gap"))
    await fulfillment(of: [gap], timeout: 2)
    XCTAssertEqual(channels.connections.map { $0.0 }, [0, 7])
    XCTAssertTrue(channels.connections[0].1.closed)
    store.remove(50, 0)
    XCTAssertTrue(channels.connections[1].1.closed)
    let local = try XCTUnwrap(store.make(51, .stack, 0))
    local.live = LiveSpec(
      kind: "Stream", channelID: 10, transport: "Local", endpoint: "", resumeFrom: 0)
    store.insert(51, 1, 0)
    host.reconcile(store)
    XCTAssertEqual(channels.connections.count, 2)
  }

  @MainActor func testEventUsesStateOnControlAndReportsFailure() async throws {
    let store = NodeStore()
    let core = CapturingCore()
    let bridge = EventBridge(store: store, core: core)
    let parent = try XCTUnwrap(store.make(40, .stack, 0))
    let control = try XCTUnwrap(store.make(42, .button, 0))
    store.insert(42, 40, 0)
    parent.state = Data([99])
    control.state = Data([1, 2, 3])
    bridge.send(.tap, node: 42)
    XCTAssertTrue(core.events.isEmpty)
    control.actions[.tap] = "server:edit"
    let failed = expectation(description: "trigger error")
    core.fail = true
    store.onError = { code, _ in
      XCTAssertEqual(code, "ActionFailed")
      failed.fulfill()
    }
    bridge.send(.tap, node: 42, value: "hello", checked: true)
    await fulfillment(of: [failed], timeout: 2)
    let event = try XCTUnwrap(core.events.first)
    XCTAssertEqual(event.state, control.state)
    XCTAssertEqual(event.parentNode, 40)
    XCTAssertEqual(event.value, "hello")
    XCTAssertTrue(event.checked)
  }

  @MainActor func testRapidSearchUsesFreshStateForTheLastQuery() async throws {
    let store = NodeStore()
    let core = CapturingCore()
    let bridge = EventBridge(store: store, core: core)
    let search = try XCTUnwrap(store.make(42, .searchInput, 0))
    search.actions[.change] = "server:search"
    search.state = Data([1])

    let sent = expectation(description: "Send the first and latest queries")
    sent.expectedFulfillmentCount = 2
    core.invoked = {
      search.state = Data([2])
      sent.fulfill()
    }
    for query in ["A", "Av", "Ava", "Avatar"] {
      bridge.send(.change, node: search.id, value: query)
    }
    await fulfillment(of: [sent], timeout: 2)
    XCTAssertEqual(core.events.map(\.value), ["A", "Avatar"])
    XCTAssertEqual(core.events.map(\.state), [Data([1]), Data([2])])
  }

  @MainActor func testSwitchSendsOneChangeAndKeepsItsNamedIdentity() async throws {
    let store = NodeStore()
    let core = CapturingCore()
    let bridge = EventBridge(store: store, core: core)
    let control = try XCTUnwrap(store.make(42, .toggle, 0))
    control.props[.id] = .text("product-updates")
    control.actions[.change] = "server:product_updates"
    control.props[.enabled] = .bool(false)
    bridge.send(.change, node: 42, checked: true)

    control.props[.enabled] = .bool(true)
    let sent = expectation(description: "Send one switch change")
    core.invoked = { sent.fulfill() }
    bridge.send(.change, node: 42, checked: true)
    bridge.send(.change, node: 42, checked: true)
    await fulfillment(of: [sent], timeout: 2)
    XCTAssertEqual(core.events.map(\.value), ["true"])
    XCTAssertEqual(core.events.map(\.checked), [true])

    let replacement = try XCTUnwrap(store.make(43, .toggle, 0))
    replacement.props[.id] = .text("product-updates")
    replacement.props[.checked] = .bool(true)
    XCTAssertEqual(replacement.renderIdentity, control.renderIdentity)
  }

  // WHY: A mixed checkbox must keep its name and submit one checked value.
  // WHAT: Verify locked and repeated activation at the native action boundary.
  @MainActor func testCheckboxSendsOneChangeAndKeepsItsNamedIdentity() async throws {
    let store = NodeStore()
    let core = CapturingCore()
    let bridge = EventBridge(store: store, core: core)
    let control = try XCTUnwrap(store.make(42, .checkbox, 0))
    control.props[.id] = .text("all-files")
    control.props[.checked] = .bool(true)
    control.props[.indeterminate] = .bool(true)
    control.actions[.change] = "server:all_files"
    control.props[.enabled] = .bool(false)
    bridge.send(.change, node: 42, checked: true)

    control.props[.enabled] = .bool(true)
    let sent = expectation(description: "Send one checkbox change")
    core.invoked = { [weak core] in if core?.events.count == 1 { sent.fulfill() } }
    bridge.send(.change, node: 42, checked: true)
    bridge.send(.change, node: 42, checked: true)
    await fulfillment(of: [sent], timeout: 2)
    XCTAssertEqual(core.events.map(\.value), ["true"])
    XCTAssertEqual(core.events.map(\.checked), [true])

    let replacement = try XCTUnwrap(store.make(43, .checkbox, 0))
    replacement.props[.id] = .text("all-files")
    replacement.props[.checked] = .bool(true)
    XCTAssertEqual(replacement.renderIdentity, control.renderIdentity)
  }

  // WHY: The Apple renderer must keep the mixed flag from either frame encoding.
  // WHAT: Apply both encodings and reject an invalid column value.
  @MainActor func testCheckboxMixedFlagSurvivesNativeFrames() throws {
    func frame(_ sequence: UInt64, _ operation: (inout FlatBufferBuilder) -> Offset) -> Data {
      var builder = FlatBufferBuilder()
      let op = operation(&builder)
      let message = ewe_ui_Message.createMessage(&builder, operationOffset: op)
      let messages = builder.createVector(ofOffsets: [message])
      let body = ewe_ui_FrameMessage.createFrameMessage(&builder, messagesVectorOffset: messages)
      let frame = ewe_ui_Frame.createFrame(
        &builder, schemaVersion: 1, streamId: 9, sequenceId: sequence, kindType: .framemessage,
        kindOffset: body)
      ewe_ui_Frame.finish(&builder, end: frame)
      return Data(builder.sizedByteArray)
    }

    func mixedColumn(_ sequence: UInt64, _ bits: UInt32) -> Data {
      frame(sequence) { builder in
        let codes = builder.createVector([ewe_ui_UiOperation.setprop.rawValue])
        let nodes = builder.createVector([UInt32(42)])
        let keys = builder.createVector([UInt32(ewe_ui_PropId.indeterminate.rawValue)])
        let values = builder.createVector([bits])
        let starts = builder.createVector([UInt32(0), UInt32(0)])
        let batch = ewe_ui_ColumnarBatch.createColumnarBatch(
          &builder, opCodesVectorOffset: codes, nodeIdsVectorOffset: nodes, argAVectorOffset: keys,
          argBVectorOffset: values, blobAOffVectorOffset: starts, blobBOffVectorOffset: starts)
        return ewe_ui_Operation.createOperation(&builder, columnarOffset: batch)
      }
    }

    let store = NodeStore()
    let checkbox = try XCTUnwrap(store.make(42, .checkbox, 0))
    XCTAssertTrue(
      store.receive(
        frame(1) { builder in
          let value = ewe_ui_BoolValue.createBoolValue(&builder, v: false)
          let prop = ewe_ui_SetProp.createSetProp(
            &builder, nodeId: 42, prop: .indeterminate, valueType: .bool, valueOffset: value)
          return ewe_ui_Operation.createOperation(&builder, uiType: .setprop, uiOffset: prop)
        }))
    XCTAssertEqual(checkbox.props[.indeterminate], .bool(false))

    XCTAssertTrue(store.receive(mixedColumn(2, 1)))
    XCTAssertEqual(checkbox.props[.indeterminate], .bool(true))

    _ = store.receive(mixedColumn(3, 2))
    XCTAssertEqual(checkbox.props[.indeterminate], .bool(true))
    XCTAssertEqual(store.reports.last?.code, "BadFrame")
  }

  // WHY: The native Toggle needs distinct selected and clear sources for a mixed state.
  // WHAT: Map the three checkbox states to the Toggle sources.
  @MainActor func testCheckboxProvidesNativeMixedSources() throws {
    let checkbox = try XCTUnwrap(NodeStore().make(42, .checkbox, 0))
    XCTAssertEqual(checkbox.checkboxValues, [false])
    checkbox.props[.checked] = .bool(true)
    XCTAssertEqual(checkbox.checkboxValues, [true])
    checkbox.props[.indeterminate] = .bool(true)
    XCTAssertEqual(checkbox.checkboxValues, [false, true])
  }

  @MainActor func testTapReadsFreshAttachmentAndLaterChannelFrame() async throws {
    let channels = FakeChannels()
    let host = LiveMountHost(factory: channels)
    let store = NodeStore(live: host)
    let core = CapturingCore()
    let bridge = EventBridge(store: store, core: core)
    let parent = try XCTUnwrap(store.make(40, .stack, 0))
    let control = try XCTUnwrap(store.make(42, .button, 0))
    let sibling = try XCTUnwrap(store.make(43, .button, 0))
    for record in [control, sibling] {
      record.actions[.tap] = "server:edit"
      store.insert(record.id, 40, 0)
    }
    parent.state = Data([99])
    parent.live = LiveSpec(
      kind: "Stream", channelID: 9, transport: "Sse", endpoint: "/count", resumeFrom: 0)
    store.insert(40, 1, 0)
    host.reconcile(store)

    func attach(_ bytes: [UInt8]) -> Bool {
      var builder = FlatBufferBuilder()
      let state = builder.createVector(bytes)
      let attachment = ewe_ui_AttachState.createAttachState(&builder, rootNode: 42, stateVectorOffset: state)
      let operation = ewe_ui_Operation.createOperation(&builder, uiType: .attachstate, uiOffset: attachment)
      let message = ewe_ui_Message.createMessage(&builder, operationOffset: operation)
      let messages = builder.createVector(ofOffsets: [message])
      let body = ewe_ui_FrameMessage.createFrameMessage(&builder, messagesVectorOffset: messages)
      let frame = ewe_ui_Frame.createFrame(&builder, schemaVersion: 1, kindType: .framemessage, kindOffset: body)
      ewe_ui_Frame.finish(&builder, end: frame)
      return store.receive(Data(builder.sizedByteArray))
    }
    func tap(_ id: UInt32) async {
      let sent = expectation(description: "action reaches the core")
      core.invoked = { sent.fulfill() }
      bridge.send(.tap, node: id)
      await fulfillment(of: [sent], timeout: 2)
    }

    XCTAssertTrue(attach([1, 255, 2]))
    await tap(42)
    XCTAssertTrue(attach([4, 0, 5]))
    await tap(42)
    await tap(43)
    XCTAssertEqual(core.events.map(\.state), [Data([1, 255, 2]), Data([4, 0, 5]), Data()])
    XCTAssertEqual(core.events.map(\.parentNode), [40, 40, 40])
    XCTAssertNil(control.text)

    let incoming = try XCTUnwrap(channels.receiveFrames.first)
    incoming(textFrame(1, "socket reply"))
    XCTAssertEqual(control.text, "socket reply")
    XCTAssertNil(sibling.text)
  }

  @MainActor func testUnknownRowPreservesTheNextOperationAndDeliversCapabilitiesOnce() throws {
    let store = NodeStore()
    let core = CapturingCore()
    _ = EventBridge(store: store, core: core)
    let record = try XCTUnwrap(store.make(42, .text, 0))
    var builder = FlatBufferBuilder()
    func textRow(_ id: UInt32, _ label: String) -> Offset {
      let string = builder.create(string: label)
      let text = ewe_ui_SetText.createSetText(&builder, nodeId: id, textOffset: string)
      let operation = ewe_ui_Operation.createOperation(&builder, uiType: .settext, uiOffset: text)
      return ewe_ui_Message.createMessage(&builder, operationOffset: operation)
    }
    let unknown = textRow(99, "missing")
    let known = textRow(42, "kept")
    let caps = ewe_ui_ServerCaps.createServerCaps(
      &builder, status: .ok, schemaVersion: 1, vocabularyVersion: 13, streamId: 9)
    let control = ewe_ui_Control.createControl(&builder, capsOffset: caps)
    let capability = ewe_ui_Message.createMessage(&builder, controlOffset: control)
    let rows = builder.createVector(ofOffsets: [unknown, known, capability])
    let body = ewe_ui_FrameMessage.createFrameMessage(&builder, messagesVectorOffset: rows)
    let frame = ewe_ui_Frame.createFrame(
      &builder, schemaVersion: 1, streamId: 9, sequenceId: 0, kindType: .framemessage,
      kindOffset: body)
    ewe_ui_Frame.finish(&builder, end: frame)
    let bytes = Data(builder.sizedByteArray)

    XCTAssertTrue(store.receive(bytes))
    XCTAssertEqual(store.reports, [Report(code: "UnknownNode", row: 0, node: 99)])
    XCTAssertEqual(record.text, "kept")
    XCTAssertEqual(core.capabilities, [bytes])
  }

  @MainActor func testMalformedFramesAndUnknownNode() async throws {
    let good = textFrame(0, "x")
    XCTAssertFalse(NodeStore().receive(Data(repeating: 255, count: 16)))
    for size in 0..<good.count {
      let s = NodeStore()
      _ = s.receive(good.prefix(size))
      XCTAssertFalse(s.reports.isEmpty)
    }
    let small = NodeStore(maxFrameBytes: 10)
    XCTAssertFalse(small.receive(good))
    XCTAssertEqual(small.reports.first?.code, "TooLarge")
    let s = NodeStore()
    XCTAssertTrue(s.receive(good))
    XCTAssertEqual(s.reports.first?.code, "UnknownNode")
  }

  #if os(macOS)
    @MainActor func testEveryCoreViewLaysOut() async throws {
      let store = NodeStore()
      let core = CapturingCore()
      let kinds: [NodeKind] = [
        .stack, .overlay, .scroll, .list, .text, .image, .button, .textInput, .toggle, .checkbox,
        .spacer,
        .unknown,
      ]
      for (index, kind) in kinds.enumerated() {
        let id = UInt32(80 + index)
        _ = store.make(id, kind, index)
        store.insert(id, 1, index)
      }
      let view = NSHostingView(
        rootView: EweScreen(store: store, bridge: EventBridge(store: store, core: core)))
      view.frame = CGRect(x: 0, y: 0, width: 320, height: 640)
      view.layoutSubtreeIfNeeded()
      XCTAssertGreaterThan(view.fittingSize.height, 0)
    }
  #endif
}
