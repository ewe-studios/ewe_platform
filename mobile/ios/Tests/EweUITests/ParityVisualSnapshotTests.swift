import CoreGraphics
import Foundation
import SwiftUI
import XCTest
@testable import EweUI

#if os(iOS)
  import UIKit
#endif

@MainActor private final class SnapshotActionCore: ActionCore {
  func applyCapsFrame(_ frame: Data) throws {}

  func trigger(reference: String, event: EventInput) async throws -> Data? {
    nil
  }
}

private struct PixelStats {
  let width: Int
  let height: Int
  let averageLuminance: Double
  let nonEdgePixelRatio: Double
  let distinctQuantizedColors: Int
}

private func analyzeImage(_ image: CGImage) throws -> PixelStats {
  let width = image.width
  let height = image.height
  XCTAssertGreaterThan(width, 0)
  XCTAssertGreaterThan(height, 0)

  let bytesPerRow = width * 4
  let context = try XCTUnwrap(
    CGContext(
      data: nil,
      width: width,
      height: height,
      bitsPerComponent: 8,
      bytesPerRow: bytesPerRow,
      space: CGColorSpaceCreateDeviceRGB(),
      bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
    )
  )
  context.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))

  return try withExtendedLifetime(context) {
    let data = try XCTUnwrap(context.data).assumingMemoryBound(to: UInt8.self)
    let bgR = Int(data[0])
    let bgG = Int(data[1])
    let bgB = Int(data[2])

    let totalPixels = width * height
    var luminanceSum = 0.0
    var nonEdgeCount = 0
    var quantized = Set<UInt32>()

    let step = max(1, totalPixels / 20_000)
    var sampled = 0
    var index = 0
    while index < totalPixels {
      let offset = index * 4
      let r = Int(data[offset])
      let g = Int(data[offset + 1])
      let b = Int(data[offset + 2])
      luminanceSum += (0.2126 * Double(r) + 0.7152 * Double(g) + 0.0722 * Double(b)) / 255.0

      if abs(r - bgR) > 12 || abs(g - bgG) > 12 || abs(b - bgB) > 12 {
        nonEdgeCount += 1
      }

      let bucket = UInt32((r >> 4) << 8 | (g >> 4) << 4 | (b >> 4))
      quantized.insert(bucket)

      sampled += 1
      index += step
    }

    return PixelStats(
      width: width,
      height: height,
      averageLuminance: luminanceSum / Double(max(1, sampled)),
      nonEdgePixelRatio: Double(nonEdgeCount) / Double(max(1, sampled)),
      distinctQuantizedColors: quantized.count
    )
  }
}

private let snapshotThemeManifest = """
{
  "page": {
    "background": ["#f5f7fb", "#0f141c"],
    "color": ["#111827", "#f3f4f6"],
    "padding": ["16", "16"],
    "gap": ["12", "12"],
    "fill-width": ["true", "true"],
    "fill-height": ["true", "true"]
  },
  "header": {
    "color": ["#0f172a", "#f8fafc"],
    "font-size": ["20", "20"],
    "font-weight": ["700", "700"],
    "letter-spacing": ["-0.4", "-0.4"],
    "padding-bottom": ["8", "8"],
    "border-color": ["#cbd5e1", "#334155"],
    "border-bottom-width": ["1", "1"],
    "fill-width": ["true", "true"]
  },
  "toolbar-bar": {
    "layout": ["horizontal", "horizontal"],
    "gap": ["10", "10"],
    "padding-horizontal": ["12", "12"],
    "padding-vertical": ["8", "8"],
    "background": ["#ffffff", "#1e293b"],
    "border-color": ["#cbd5e1", "#334155"],
    "border-width": ["1", "1"],
    "border-radius": ["10", "10"],
    "box-shadow": ["small", "small"],
    "fill-width": ["true", "true"]
  },
  "card": {
    "background": ["#ffffff", "#1e293b"],
    "color": ["#111827", "#f8fafc"],
    "accent-color": ["#2563eb", "#60a5fa"],
    "padding": ["12", "12"],
    "gap": ["8", "8"],
    "border-color": ["#cbd5e1", "#334155"],
    "border-width": ["1", "1"],
    "border-radius": ["12", "12"],
    "box-shadow": ["medium", "medium"],
    "fill-width": ["true", "true"]
  },
  "dashed-card": {
    "background": ["#eff6ff", "#172554"],
    "color": ["#1e3a8a", "#dbeafe"],
    "padding": ["12", "12"],
    "gap": ["6", "6"],
    "border-color": ["#2563eb", "#60a5fa"],
    "border-width": ["2", "2"],
    "border-style": ["dashed", "dashed"],
    "border-radius": ["14 4 14 4", "14 4 14 4"],
    "fill-width": ["true", "true"]
  },
  "dialog-card": {
    "background": ["#ffffff", "#1f2937"],
    "color": ["#111827", "#f9fafb"],
    "padding": ["14", "14"],
    "gap": ["8", "8"],
    "border-color": ["#94a3b8", "#475569"],
    "border-top-width": ["3", "3"],
    "border-radius-top": ["12", "12"],
    "box-shadow": ["dialog", "dialog"],
    "overflow": ["hidden", "hidden"],
    "fill-width": ["true", "true"]
  },
  "row": {
    "layout": ["horizontal", "horizontal"],
    "gap": ["10", "10"],
    "align-items": ["center", "center"],
    "fill-width": ["true", "true"]
  },
  "section-label": {
    "color": ["#475569", "#94a3b8"],
    "font-size": ["12", "12"],
    "font-weight": ["600", "600"],
    "letter-spacing": ["0.6", "0.6"]
  },
  "mono-metric": {
    "color": ["#0f172a", "#e2e8f0"],
    "font-family": ["Menlo", "Menlo"],
    "font-size": ["15", "15"],
    "font-weight": ["600", "600"],
    "font-variant-numeric": ["tabular-nums", "tabular-nums"],
    "underline": ["true", "true"]
  },
  "muted-note": {
    "color": ["#334155", "#cbd5e1"],
    "font-size": ["13", "13"],
    "opacity": ["0.75", "0.8"]
  }
}
"""

@MainActor private func buildParityControlsScreen() throws -> EweScreen {
  let store = NodeStore()
  let bridge = EventBridge(store: store, core: SnapshotActionCore())
  let theme = try EweTheme(manifest: Data(snapshotThemeManifest.utf8))

  let root = try XCTUnwrap(store.record(1))
  root.props[.utilityClasses] = .text("page")
  root.props[.align] = .alignment("Start")

  let header = try XCTUnwrap(store.make(10, .text, 0))
  header.text = "iOS Parity Controls (28-36)"
  header.props[.utilityClasses] = .text("header")
  store.insert(header.id, root.id, 0)

  // NodeKind 31: toolbar
  let toolbar = try XCTUnwrap(store.make(31, .toolbar, 0))
  toolbar.props[.id] = .text("main-toolbar")
  toolbar.props[.utilityClasses] = .text("toolbar-bar")
  for (offset, label) in ["Save", "Reset", "Share"].enumerated() {
    let btn = try XCTUnwrap(store.make(UInt32(310 + offset), .toolbarButton, 0))
    btn.text = label
    btn.actions[.tap] = "server:toolbar_\(label.lowercased())"
    store.insert(btn.id, toolbar.id, 0)
  }
  store.insert(toolbar.id, root.id, 0)

  // NodeKind 28 (radio) and NodeKind 29 (toggleButton)
  let choiceCard = try XCTUnwrap(store.make(40, .stack, 0))
  choiceCard.props[.utilityClasses] = .text("card")
  choiceCard.props[.align] = .alignment("Start")

  let radioRow = try XCTUnwrap(store.make(41, .stack, 0))
  radioRow.props[.utilityClasses] = .text("row")
  let radioA = try XCTUnwrap(store.make(28, .radio, 0))
  radioA.props[.id] = .text("delivery-standard")
  radioA.text = "Standard"
  radioA.props[.value] = .text("standard")
  radioA.props[.checked] = .bool(true)
  radioA.actions[.tap] = "server:pick_delivery"
  let radioB = try XCTUnwrap(store.make(281, .radio, 0))
  radioB.props[.id] = .text("delivery-express")
  radioB.text = "Express"
  radioB.props[.value] = .text("express")
  radioB.props[.checked] = .bool(false)
  radioB.actions[.tap] = "server:pick_delivery"
  store.insert(radioA.id, radioRow.id, 0)
  store.insert(radioB.id, radioRow.id, 0)
  store.insert(radioRow.id, choiceCard.id, 0)

  let toggleRow = try XCTUnwrap(store.make(42, .stack, 0))
  toggleRow.props[.utilityClasses] = .text("row")
  let toggleBold = try XCTUnwrap(store.make(29, .toggleButton, 0))
  toggleBold.props[.id] = .text("fmt-bold")
  toggleBold.text = "Bold"
  toggleBold.props[.checked] = .bool(true)
  toggleBold.actions[.change] = "server:toggle_bold"
  let toggleItalic = try XCTUnwrap(store.make(291, .toggleButton, 0))
  toggleItalic.props[.id] = .text("fmt-italic")
  toggleItalic.text = "Italic"
  toggleItalic.props[.checked] = .bool(false)
  toggleItalic.actions[.change] = "server:toggle_italic"
  store.insert(toggleBold.id, toggleRow.id, 0)
  store.insert(toggleItalic.id, toggleRow.id, 0)
  store.insert(toggleRow.id, choiceCard.id, 0)
  store.insert(choiceCard.id, root.id, 0)

  // NodeKind 30 (textarea)
  let inputCard = try XCTUnwrap(store.make(50, .stack, 0))
  inputCard.props[.utilityClasses] = .text("card")
  inputCard.props[.align] = .alignment("Start")
  let textarea = try XCTUnwrap(store.make(30, .textarea, 0))
  textarea.props[.id] = .text("release-notes")
  textarea.props[.placeholder] = .text("Enter notes")
  textarea.props[.value] = .text("Release notes for iOS parity verification.")
  textarea.actions[.change] = "server:edit_notes"
  store.insert(textarea.id, inputCard.id, 0)
  store.insert(inputCard.id, root.id, 0)

  // NodeKind 32 (slider) and NodeKind 36 (rangeSlider)
  let sliderCard = try XCTUnwrap(store.make(60, .stack, 0))
  sliderCard.props[.utilityClasses] = .text("card")
  sliderCard.props[.align] = .alignment("Start")

  let slider = try XCTUnwrap(store.make(32, .slider, 0))
  slider.props[.id] = .text("volume-slider")
  slider.text = "Volume"
  slider.props[.rangeMin] = .text("0")
  slider.props[.rangeMax] = .text("100")
  slider.props[.rangeStep] = .text("5")
  slider.props[.value] = .text("65")
  slider.actions[.change] = "server:set_volume"
  store.insert(slider.id, sliderCard.id, 0)

  let rangeSlider = try XCTUnwrap(store.make(36, .rangeSlider, 0))
  rangeSlider.props[.id] = .text("price-range")
  rangeSlider.props[.rangeMin] = .text("0")
  rangeSlider.props[.rangeMax] = .text("100")
  rangeSlider.props[.rangeStep] = .text("5")
  let lower = try XCTUnwrap(store.make(360, .slider, 0))
  lower.props[.value] = .text("20")
  lower.actions[.change] = "server:set_lower"
  let upper = try XCTUnwrap(store.make(361, .slider, 0))
  upper.props[.value] = .text("80")
  upper.actions[.change] = "server:set_upper"
  store.insert(lower.id, rangeSlider.id, 0)
  store.insert(upper.id, rangeSlider.id, 0)
  store.insert(rangeSlider.id, sliderCard.id, 0)
  store.insert(sliderCard.id, root.id, 0)

  // NodeKind 33 (select), NodeKind 34 (combobox), NodeKind 35 (command)
  let pickerCard = try XCTUnwrap(store.make(70, .stack, 0))
  pickerCard.props[.utilityClasses] = .text("card")
  pickerCard.props[.align] = .alignment("Start")

  let select = try XCTUnwrap(store.make(33, .select, 0))
  select.props[.id] = .text("size-select")
  select.props[.value] = .text("medium")
  select.actions[.change] = "server:pick_size"
  for (offset, item) in [("small", "Small"), ("medium", "Medium"), ("large", "Large")].enumerated() {
    let opt = try XCTUnwrap(store.make(UInt32(330 + offset), .text, 0))
    opt.text = item.1
    opt.props[.value] = .text(item.0)
    store.insert(opt.id, select.id, 0)
  }
  store.insert(select.id, pickerCard.id, 0)

  let combobox = try XCTUnwrap(store.make(34, .combobox, 0))
  combobox.props[.id] = .text("filter-combo")
  combobox.props[.placeholder] = .text("Filter components")
  combobox.props[.value] = .text("SwiftUI")
  combobox.actions[.change] = "server:filter_combo"
  store.insert(combobox.id, pickerCard.id, 0)

  let command = try XCTUnwrap(store.make(35, .command, 0))
  command.props[.id] = .text("command-palette")
  command.props[.axis] = .axis("Horizontal")
  command.props[.spacing] = .length(12, "pt")
  let cmdOpen = try XCTUnwrap(store.make(350, .button, 0))
  cmdOpen.text = "Open File"
  cmdOpen.actions[.tap] = "server:cmd_open"
  let cmdRun = try XCTUnwrap(store.make(351, .button, 0))
  cmdRun.text = "Run Tests"
  cmdRun.actions[.tap] = "server:cmd_run"
  store.insert(cmdOpen.id, command.id, 0)
  store.insert(cmdRun.id, command.id, 0)
  store.insert(command.id, pickerCard.id, 0)

  store.insert(pickerCard.id, root.id, 0)

  return EweScreen(store: store, bridge: bridge, theme: theme)
}

@MainActor private func buildThemeShowcaseScreen() throws -> EweScreen {
  let store = NodeStore()
  let bridge = EventBridge(store: store, core: SnapshotActionCore())
  let theme = try EweTheme(manifest: Data(snapshotThemeManifest.utf8))

  let root = try XCTUnwrap(store.record(1))
  root.props[.utilityClasses] = .text("page")
  root.props[.align] = .alignment("Start")

  let title = try XCTUnwrap(store.make(10, .text, 0))
  title.text = "Theme Token Showcase"
  title.props[.utilityClasses] = .text("header")
  store.insert(title.id, root.id, 0)

  let dashed = try XCTUnwrap(store.make(20, .stack, 0))
  dashed.props[.utilityClasses] = .text("dashed-card")
  dashed.props[.align] = .alignment("Start")
  let dashedTitle = try XCTUnwrap(store.make(21, .text, 0))
  dashedTitle.text = "DASHED ASYMMETRIC CARD"
  dashedTitle.props[.utilityClasses] = .text("section-label")
  let metric = try XCTUnwrap(store.make(22, .text, 0))
  metric.text = "98.4% PARITY 0123456789"
  metric.props[.utilityClasses] = .text("mono-metric")
  store.insert(dashedTitle.id, dashed.id, 0)
  store.insert(metric.id, dashed.id, 0)
  store.insert(dashed.id, root.id, 0)

  let dialog = try XCTUnwrap(store.make(30, .stack, 0))
  dialog.props[.utilityClasses] = .text("dialog-card")
  dialog.props[.align] = .alignment("Start")
  let dialogTitle = try XCTUnwrap(store.make(31, .text, 0))
  dialogTitle.text = "Top Border, Shadow, and Opacity"
  dialogTitle.props[.utilityClasses] = .text("section-label")
  let note = try XCTUnwrap(store.make(32, .text, 0))
  note.text = "Verifies side borders, top corner radius, dialog shadow, and opacity."
  note.props[.utilityClasses] = .text("muted-note")
  store.insert(dialogTitle.id, dialog.id, 0)
  store.insert(note.id, dialog.id, 0)
  store.insert(dialog.id, root.id, 0)

  return EweScreen(store: store, bridge: bridge, theme: theme)
}

final class ParityVisualSnapshotTests: XCTestCase {
  #if os(iOS)
    private static var capturesDirectory: URL {
      URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .appendingPathComponent(".workbenches/foundation_ui_platforms/captures/ios", isDirectory: true)
    }

    @MainActor private func renderAndSave(
      screen: EweScreen,
      dark: Bool,
      fileName: String
    ) async throws -> PixelStats {
      let frame = CGRect(x: 0, y: 0, width: 393, height: 852)
      let host = UIHostingController(rootView: screen)
      host.overrideUserInterfaceStyle = dark ? .dark : .light
      host.view.frame = frame

      let window = UIWindow(frame: frame)
      window.overrideUserInterfaceStyle = dark ? .dark : .light
      window.backgroundColor = dark ? .black : .white
      window.rootViewController = host
      window.makeKeyAndVisible()
      defer { window.isHidden = true }

      host.view.setNeedsLayout()
      host.view.layoutIfNeeded()
      try await Task.sleep(for: .milliseconds(150))
      host.view.layoutIfNeeded()

      let format = UIGraphicsImageRendererFormat()
      format.scale = 2
      format.opaque = true
      let renderer = UIGraphicsImageRenderer(bounds: frame, format: format)
      let image = renderer.image { context in
        window.layer.render(in: context.cgContext)
      }

      let png = try XCTUnwrap(image.pngData())
      XCTAssertGreaterThan(png.count, 1024)

      let directory = Self.capturesDirectory
      try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
      let destination = directory.appendingPathComponent(fileName)
      try png.write(to: destination, options: .atomic)

      let cgImage = try XCTUnwrap(image.cgImage)
      return try analyzeImage(cgImage)
    }

    @MainActor func testParityControlsRenderNonBlankInLightAndDarkModes() async throws {
      let light = try await renderAndSave(
        screen: try buildParityControlsScreen(),
        dark: false,
        fileName: "parity-controls-light.png"
      )
      let dark = try await renderAndSave(
        screen: try buildParityControlsScreen(),
        dark: true,
        fileName: "parity-controls-dark.png"
      )

      XCTAssertGreaterThan(light.nonEdgePixelRatio, 0.05)
      XCTAssertGreaterThan(dark.nonEdgePixelRatio, 0.05)
      XCTAssertGreaterThan(light.distinctQuantizedColors, 8)
      XCTAssertGreaterThan(dark.distinctQuantizedColors, 8)
      XCTAssertGreaterThan(light.averageLuminance - dark.averageLuminance, 0.35)
    }

    @MainActor func testThemeShowcaseRendersNonBlankInLightAndDarkModes() async throws {
      let light = try await renderAndSave(
        screen: try buildThemeShowcaseScreen(),
        dark: false,
        fileName: "theme-showcase-light.png"
      )
      let dark = try await renderAndSave(
        screen: try buildThemeShowcaseScreen(),
        dark: true,
        fileName: "theme-showcase-dark.png"
      )

      XCTAssertGreaterThan(light.nonEdgePixelRatio, 0.05)
      XCTAssertGreaterThan(dark.nonEdgePixelRatio, 0.05)
      XCTAssertGreaterThan(light.distinctQuantizedColors, 6)
      XCTAssertGreaterThan(dark.distinctQuantizedColors, 6)
      XCTAssertGreaterThan(light.averageLuminance - dark.averageLuminance, 0.35)
    }
  #else
    @MainActor private func renderMac(screen: EweScreen, dark: Bool) throws -> PixelStats {
      let view = screen
        .environment(\.colorScheme, dark ? .dark : .light)
        .frame(width: 393, height: 852)
      let renderer = ImageRenderer(content: view)
      renderer.scale = 1
      let cgImage = try XCTUnwrap(renderer.cgImage)
      return try analyzeImage(cgImage)
    }

    @MainActor func testParityControlsAndThemeRenderNonBlankOnMacOS() throws {
      let light = try renderMac(screen: try buildParityControlsScreen(), dark: false)
      let dark = try renderMac(screen: try buildParityControlsScreen(), dark: true)
      XCTAssertGreaterThan(light.nonEdgePixelRatio, 0.05)
      XCTAssertGreaterThan(dark.nonEdgePixelRatio, 0.05)
      XCTAssertGreaterThan(light.averageLuminance - dark.averageLuminance, 0.35)

      let themeLight = try renderMac(screen: try buildThemeShowcaseScreen(), dark: false)
      let themeDark = try renderMac(screen: try buildThemeShowcaseScreen(), dark: true)
      XCTAssertGreaterThan(themeLight.nonEdgePixelRatio, 0.05)
      XCTAssertGreaterThan(themeDark.nonEdgePixelRatio, 0.05)
      XCTAssertGreaterThan(themeLight.averageLuminance - themeDark.averageLuminance, 0.35)
    }
  #endif
}
