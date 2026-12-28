import EweWire
import FlatBuffers
import Foundation
import SwiftUI
import XCTest
@testable import EweUI

@MainActor private final class ParityActionCore: ActionCore {
  var events: [(String, EventInput)] = []

  func applyCapsFrame(_ frame: Data) throws {}

  func trigger(reference: String, event: EventInput) async throws -> Data? {
    events.append((reference, event))
    return nil
  }
}

private func frameWithOperations(_ operations: (inout FlatBufferBuilder) -> [Offset]) -> Data {
  var builder = FlatBufferBuilder()
  let rows = operations(&builder).map { op in
    ewe_ui_Message.createMessage(&builder, operationOffset: op)
  }
  let vector = builder.createVector(ofOffsets: rows)
  let body = ewe_ui_FrameMessage.createFrameMessage(&builder, messagesVectorOffset: vector)
  let frame = ewe_ui_Frame.createFrame(
    &builder,
    schemaVersion: 1,
    streamId: 1,
    sequenceId: 1,
    kindType: .framemessage,
    kindOffset: body
  )
  ewe_ui_Frame.finish(&builder, end: frame)
  return Data(builder.sizedByteArray)
}

private func createNodeOp(_ builder: inout FlatBufferBuilder, id: UInt32, kind: ewe_ui_NodeKind)
  -> Offset
{
  let create = ewe_ui_CreateNode.createCreateNode(&builder, nodeId: id, kind: kind)
  return ewe_ui_Operation.createOperation(&builder, uiType: .createnode, uiOffset: create)
}

private func appendChildOp(_ builder: inout FlatBufferBuilder, parent: UInt32, child: UInt32)
  -> Offset
{
  let append = ewe_ui_AppendChild.createAppendChild(&builder, parentId: parent, childId: child)
  return ewe_ui_Operation.createOperation(&builder, uiType: .appendchild, uiOffset: append)
}

private func setTextPropOp(
  _ builder: inout FlatBufferBuilder, node: UInt32, prop: ewe_ui_PropId, value: String
) -> Offset {
  let str = builder.create(string: value)
  let textVal = ewe_ui_TextValue.createTextValue(&builder, vOffset: str)
  let setProp = ewe_ui_SetProp.createSetProp(
    &builder, nodeId: node, prop: prop, valueType: .text, valueOffset: textVal)
  return ewe_ui_Operation.createOperation(&builder, uiType: .setprop, uiOffset: setProp)
}

private func setBoolPropOp(
  _ builder: inout FlatBufferBuilder, node: UInt32, prop: ewe_ui_PropId, value: Bool
) -> Offset {
  let boolVal = ewe_ui_BoolValue.createBoolValue(&builder, v: value)
  let setProp = ewe_ui_SetProp.createSetProp(
    &builder, nodeId: node, prop: prop, valueType: .bool, valueOffset: boolVal)
  return ewe_ui_Operation.createOperation(&builder, uiType: .setprop, uiOffset: setProp)
}

final class ControlParityTests: XCTestCase {
  func testNodeKindDiscriminantsMatchCanonicalWireValues() {
    XCTAssertEqual(NodeKind.radio.rawValue, 28)
    XCTAssertEqual(NodeKind.toggleButton.rawValue, 29)
    XCTAssertEqual(NodeKind.textarea.rawValue, 30)
    XCTAssertEqual(NodeKind.toolbar.rawValue, 31)
    XCTAssertEqual(NodeKind.slider.rawValue, 32)
    XCTAssertEqual(NodeKind.select.rawValue, 33)
    XCTAssertEqual(NodeKind.combobox.rawValue, 34)
    XCTAssertEqual(NodeKind.command.rawValue, 35)
    XCTAssertEqual(NodeKind.rangeSlider.rawValue, 36)

    XCTAssertEqual(PropId.rangeMin.rawValue, 23)
    XCTAssertEqual(PropId.rangeMax.rawValue, 24)
    XCTAssertEqual(PropId.rangeStep.rawValue, 25)
    XCTAssertEqual(PropId.expanded.rawValue, 26)
    XCTAssertEqual(PropId.sliderScale.rawValue, 27)
  }

  @MainActor func testWireFrameDecodesAllParityNodeKindsAndProperties() {
    let store = NodeStore()
    let data = frameWithOperations { b in
      var ops: [Offset] = []
      let pairs: [(UInt32, ewe_ui_NodeKind)] = [
        (28, .radio),
        (29, .toggleButton),
        (30, .textarea),
        (31, .toolbar),
        (32, .slider),
        (33, .select),
        (34, .combobox),
        (35, .command),
        (36, .rangeSlider),
      ]
      for (id, kind) in pairs {
        ops.append(createNodeOp(&b, id: id, kind: kind))
        ops.append(appendChildOp(&b, parent: 1, child: id))
      }
      ops.append(setTextPropOp(&b, node: 32, prop: .rangeMin, value: "10"))
      ops.append(setTextPropOp(&b, node: 32, prop: .rangeMax, value: "1000"))
      ops.append(setTextPropOp(&b, node: 32, prop: .rangeStep, value: "5"))
      ops.append(setTextPropOp(&b, node: 32, prop: .sliderScale, value: "logarithmic"))
      ops.append(setBoolPropOp(&b, node: 33, prop: .expanded, value: true))
      return ops
    }

    XCTAssertTrue(store.receive(data))
    XCTAssertTrue(store.reports.isEmpty)
    XCTAssertEqual(store.record(28)?.kind, .radio)
    XCTAssertEqual(store.record(29)?.kind, .toggleButton)
    XCTAssertEqual(store.record(30)?.kind, .textarea)
    XCTAssertEqual(store.record(31)?.kind, .toolbar)
    XCTAssertEqual(store.record(32)?.kind, .slider)
    XCTAssertEqual(store.record(33)?.kind, .select)
    XCTAssertEqual(store.record(34)?.kind, .combobox)
    XCTAssertEqual(store.record(35)?.kind, .command)
    XCTAssertEqual(store.record(36)?.kind, .rangeSlider)

    XCTAssertEqual(store.record(32)?.props[.rangeMin], .text("10"))
    XCTAssertEqual(store.record(32)?.props[.rangeMax], .text("1000"))
    XCTAssertEqual(store.record(32)?.props[.rangeStep], .text("5"))
    XCTAssertEqual(store.record(32)?.props[.sliderScale], .text("logarithmic"))
    XCTAssertEqual(store.record(33)?.props[.expanded], .bool(true))
  }

  @MainActor func testNamedParityControlsPreserveRenderIdentity() throws {
    let store = NodeStore()
    let kinds: [NodeKind] = [
      .radio, .toggleButton, .textarea, .toolbar, .slider,
      .select, .combobox, .command, .rangeSlider,
    ]
    for (offset, kind) in kinds.enumerated() {
      let base = UInt32(100 + offset * 2)
      let first = try XCTUnwrap(store.make(base, kind, 0))
      first.props[.id] = .text("control-\(offset)")
      let replacement = try XCTUnwrap(store.make(base + 1, kind, 0))
      replacement.props[.id] = .text("control-\(offset)")
      XCTAssertEqual(first.renderIdentity, replacement.renderIdentity)
    }
  }

  func testSliderSpecLinearAndLogarithmicMapping() {
    let linear = SliderSpec(min: 0, max: 100, step: 5, logarithmic: false)
    XCTAssertEqual(linear.snap(23), 25)
    XCTAssertEqual(linear.snap(-10), 0)
    XCTAssertEqual(linear.snap(150), 100)
    XCTAssertEqual(linear.fraction(for: 50), 0.5, accuracy: 0.0001)
    XCTAssertEqual(linear.value(for: 0.5), 50)
    XCTAssertEqual(linear.format(25), "25")

    let logSpec = SliderSpec(min: 10, max: 1000, step: 1, logarithmic: true)
    XCTAssertEqual(logSpec.fraction(for: 100), 0.5, accuracy: 0.0001)
    XCTAssertEqual(logSpec.value(for: 0.5), 100)
    XCTAssertEqual(logSpec.format(100), "100")

    let decimalSpec = SliderSpec(min: 0, max: 1, step: 0.25, logarithmic: false)
    XCTAssertEqual(decimalSpec.snap(0.4), 0.5)
    XCTAssertEqual(decimalSpec.format(0.5), "0.5")
  }

  @MainActor func testParityControlEventDispatchAndScreenConstruction() async throws {
    let store = NodeStore()
    let core = ParityActionCore()
    let bridge = EventBridge(store: store, core: core)

    let radio = try XCTUnwrap(store.make(28, .radio, 0))
    radio.text = "Option A"
    radio.props[.value] = .text("a")
    radio.actions[.tap] = "server:pick_radio"
    store.insert(28, 1, 0)

    let toggleButton = try XCTUnwrap(store.make(29, .toggleButton, 0))
    toggleButton.text = "Bold"
    toggleButton.props[.checked] = .bool(false)
    toggleButton.actions[.change] = "server:toggle_bold"
    store.insert(29, 1, 0)

    let textarea = try XCTUnwrap(store.make(30, .textarea, 0))
    textarea.props[.placeholder] = .text("Notes")
    textarea.props[.value] = .text("Initial")
    textarea.actions[.change] = "server:edit_notes"
    store.insert(30, 1, 0)

    let toolbar = try XCTUnwrap(store.make(31, .toolbar, 0))
    let toolbarBtn = try XCTUnwrap(store.make(310, .toolbarButton, 0))
    toolbarBtn.text = "Save"
    store.insert(310, 31, 0)
    store.insert(31, 1, 0)

    let slider = try XCTUnwrap(store.make(32, .slider, 0))
    slider.props[.rangeMin] = .text("0")
    slider.props[.rangeMax] = .text("100")
    slider.props[.rangeStep] = .text("5")
    slider.props[.value] = .text("25")
    slider.actions[.change] = "server:set_volume"
    store.insert(32, 1, 0)

    let select = try XCTUnwrap(store.make(33, .select, 0))
    select.props[.value] = .text("small")
    select.actions[.change] = "server:pick_size"
    let opt1 = try XCTUnwrap(store.make(330, .text, 0))
    opt1.text = "Small"
    opt1.props[.value] = .text("small")
    store.insert(330, 33, 0)
    store.insert(33, 1, 0)

    let combobox = try XCTUnwrap(store.make(34, .combobox, 0))
    combobox.props[.placeholder] = .text("Filter")
    combobox.actions[.change] = "server:filter_combo"
    store.insert(34, 1, 0)

    let command = try XCTUnwrap(store.make(35, .command, 0))
    let cmdItem = try XCTUnwrap(store.make(350, .button, 0))
    cmdItem.text = "Open File"
    store.insert(350, 35, 0)
    store.insert(35, 1, 0)

    let rangeSlider = try XCTUnwrap(store.make(36, .rangeSlider, 0))
    rangeSlider.props[.rangeMin] = .text("0")
    rangeSlider.props[.rangeMax] = .text("100")
    rangeSlider.props[.rangeStep] = .text("5")
    let lower = try XCTUnwrap(store.make(360, .slider, 0))
    lower.props[.value] = .text("20")
    lower.actions[.change] = "server:set_lower"
    let upper = try XCTUnwrap(store.make(361, .slider, 0))
    upper.props[.value] = .text("80")
    upper.actions[.change] = "server:set_upper"
    store.insert(360, 36, 0)
    store.insert(361, 36, 0)
    store.insert(36, 1, 0)

    let screen = EweScreen(store: store, bridge: bridge)
    _ = screen.body

    bridge.send(.tap, node: radio.id, value: "a", checked: true)
    bridge.send(.change, node: toggleButton.id, checked: true)
    bridge.send(.change, node: textarea.id, value: "Updated")
    bridge.send(.change, node: slider.id, value: "50")
    bridge.send(.change, node: select.id, value: "large")
    bridge.send(.change, node: combobox.id, value: "abc")
    bridge.send(.change, node: lower.id, value: "30")
    bridge.send(.change, node: upper.id, value: "70")

    try await Task.sleep(for: .milliseconds(50))

    let dispatched = Dictionary(uniqueKeysWithValues: core.events.map { ($0.0, $0.1) })
    XCTAssertEqual(dispatched["server:pick_radio"]?.value, "a")
    XCTAssertEqual(dispatched["server:toggle_bold"]?.value, "true")
    XCTAssertEqual(dispatched["server:toggle_bold"]?.checked, true)
    XCTAssertEqual(dispatched["server:edit_notes"]?.value, "Updated")
    XCTAssertEqual(dispatched["server:set_volume"]?.value, "50")
    XCTAssertEqual(dispatched["server:pick_size"]?.value, "large")
    XCTAssertEqual(dispatched["server:filter_combo"]?.value, "abc")
    XCTAssertEqual(dispatched["server:set_lower"]?.value, "30")
    XCTAssertEqual(dispatched["server:set_upper"]?.value, "70")
    _ = toolbar
    _ = command
  }
}
