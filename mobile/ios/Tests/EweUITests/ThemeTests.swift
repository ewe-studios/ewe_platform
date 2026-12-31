import Foundation
import SwiftUI
import XCTest
@testable import EweUI

final class ThemeTests: XCTestCase {
  func testThemeLoadsNamedBundleResourceAndReportsMissingOrInvalidData() throws {
    let theme = try EweTheme(
      resource: "valid-theme", bundle: .module, subdirectory: "ThemeFixtures")
    XCTAssertEqual(theme.values("text-primary", dark: false), ["color": "#112233"])
    XCTAssertThrowsError(try EweTheme(
      resource: "missing-theme", bundle: .module, subdirectory: "ThemeFixtures")) { error in
      guard case ThemeResourceError.missing("missing-theme") = error else {
        return XCTFail("Unexpected missing resource error: \(error)")
      }
    }
    XCTAssertThrowsError(try EweTheme(
      resource: "invalid-theme", bundle: .module, subdirectory: "ThemeFixtures")) { error in
      XCTAssertTrue(error is DecodingError)
    }
  }

  func testPlatformClassesOverrideSharedValuesInBothAppearances() throws {
    let json = """
      {"text-primary":{"color":["#112233","#aabbcc"]},"p-md":{"padding":["16px","16px"]},
       "p-lg":{"padding":["24px","24px"]},"p-relative":{"padding":["20%","20%"]}}
      """
    let theme = try EweTheme(manifest: Data(json.utf8))
    let classes = "ios-p-lg web-only p-md ios-p-relative text-primary android-p-sm"
    XCTAssertEqual(theme.values(classes, dark: false), ["color":"#112233", "padding":"24px"])
    XCTAssertEqual(theme.values(classes, dark: true), ["color":"#aabbcc", "padding":"24px"])
  }

  func testResolveLayoutPaddingMarginGapAndSizingTokens() throws {
    let json = """
      {
        "row-card": {
          "layout": ["horizontal", "horizontal"],
          "gap": ["12", "12"],
          "padding": ["8", "8"],
          "padding-horizontal": ["16", "16"],
          "padding-top": ["4", "4"],
          "margin-vertical": ["6", "6"],
          "margin-inline-start": ["-4", "-4"],
          "width": ["240", "240"],
          "min-width": ["120", "120"],
          "max-width": ["100%", "100%"],
          "min-height": ["44", "44"],
          "max-height": ["224", "224"],
          "fill-width": ["true", "true"],
          "fill-height": ["false", "false"],
          "overflow": ["hidden", "hidden"]
        },
        "half-width": {
          "width-percent": ["50", "50"]
        }
      }
      """
    let theme = try EweTheme(manifest: Data(json.utf8))
    let style = theme.resolve("row-card", dark: false)

    XCTAssertEqual(style.layout, .horizontal)
    XCTAssertEqual(style.gap, 12)
    XCTAssertTrue(style.hasPadding)
    XCTAssertEqual(style.padding, ThemeEdgeInsets(top: 4, leading: 16, bottom: 8, trailing: 16))
    XCTAssertTrue(style.hasMargin)
    XCTAssertEqual(style.margin, ThemeEdgeInsets(top: 6, leading: -4, bottom: 6, trailing: 0))
    XCTAssertEqual(style.width, .points(240))
    XCTAssertEqual(style.minWidth, 120)
    XCTAssertEqual(style.maxWidth, .percent(100))
    XCTAssertEqual(style.minHeight, 44)
    XCTAssertEqual(style.maxHeight, .points(224))
    XCTAssertTrue(style.fillWidth)
    XCTAssertFalse(style.fillHeight)
    XCTAssertTrue(style.overflowHidden)

    let percentStyle = theme.resolve("half-width", dark: false)
    XCTAssertEqual(percentStyle.width, .percent(50))
  }

  func testResolveBorderTypographyOpacityAlignmentAndFlexTokens() throws {
    let json = """
      {
        "styled-box": {
          "color": ["#111111", "#fafafa"],
          "background": ["#ffffff", "#171717"],
          "accent-color": ["#2457c5", "#9ab6ff"],
          "border-color": ["#e5e5e5", "#27272a"],
          "border-width": ["1", "1"],
          "border-style": ["dashed", "dashed"],
          "border-radius": ["0 6 6 0", "0 6 6 0"],
          "font-size": ["15", "15"],
          "font-weight": ["600", "600"],
          "font-family": ["Menlo", "Menlo"],
          "font-variant-numeric": ["tabular-nums", "tabular-nums"],
          "line-height": ["20", "20"],
          "letter-spacing": ["-1.2", "-1.2"],
          "text-align": ["right", "right"],
          "text-overflow": ["ellipsis", "ellipsis"],
          "underline": ["true", "true"],
          "opacity": ["0.75", "0.5"],
          "box-shadow": ["medium", "medium"],
          "justify-content": ["space-between", "space-between"],
          "align-items": ["stretch", "stretch"],
          "align-self": ["end", "end"],
          "flex-grow": ["1", "1"],
          "flex-shrink": ["0", "0"],
          "flex-basis": ["120", "120"],
          "flex-direction": ["row-reverse", "row-reverse"],
          "flex-wrap": ["wrap", "wrap"]
        },
        "top-rounded": {
          "border-radius-top": ["8", "8"],
          "border-bottom-width": ["2", "2"]
        }
      }
      """
    let theme = try EweTheme(manifest: Data(json.utf8))
    let light = theme.resolve("styled-box", dark: false)
    let dark = theme.resolve("styled-box", dark: true)

    XCTAssertEqual(light.borderWidth, 1)
    XCTAssertEqual(light.borderStyle, .dashed)
    XCTAssertEqual(
      light.borderRadius,
      ThemeCornerRadii(topLeading: 0, topTrailing: 6, bottomTrailing: 6, bottomLeading: 0)
    )
    XCTAssertEqual(light.fontSize, 15)
    XCTAssertEqual(light.fontWeight, .semibold)
    XCTAssertEqual(light.fontFamily, "Menlo")
    XCTAssertEqual(EweTheme.fontDesign(light.fontFamily), .monospaced)
    XCTAssertTrue(light.tabularNums)
    XCTAssertEqual(light.lineHeight, 20)
    XCTAssertEqual(light.letterSpacing, -1.2)
    XCTAssertEqual(light.textAlign, .trailing)
    XCTAssertTrue(light.textEllipsis)
    XCTAssertTrue(light.underline)
    XCTAssertEqual(light.opacity, 0.75)
    XCTAssertEqual(dark.opacity, 0.5)
    XCTAssertEqual(light.shadow, .medium)
    XCTAssertEqual(light.justifyContent, .spaceBetween)
    XCTAssertEqual(light.alignItems, .stretch)
    XCTAssertEqual(light.alignSelf, .end)
    XCTAssertEqual(light.flexGrow, 1)
    XCTAssertEqual(light.flexShrink, 0)
    XCTAssertEqual(light.flexBasis, 120)
    XCTAssertEqual(light.flexDirection, .rowReverse)
    XCTAssertTrue(light.flexWrap)
    XCTAssertNotNil(light.color)
    XCTAssertNotNil(light.background)
    XCTAssertNotNil(light.accentColor)
    XCTAssertNotNil(light.borderColor)

    let topRounded = theme.resolve("top-rounded", dark: false)
    XCTAssertEqual(
      topRounded.borderRadius,
      ThemeCornerRadii(topLeading: 8, topTrailing: 8, bottomTrailing: 0, bottomLeading: 0)
    )
    XCTAssertTrue(topRounded.hasSideBorder)
    XCTAssertEqual(topRounded.borderBottomWidth, 2)
  }

  func testInvalidThemeTokenValuesAreRejected() throws {
    let json = """
      {
        "bad": {
          "padding": ["-4", "-4"],
          "opacity": ["1.5", "-0.1"],
          "flex-grow": ["-1", "-1"],
          "border-radius": ["1 2", "1 2"],
          "justify-content": ["invalid", "invalid"],
          "font-weight": ["999", "999"],
          "unknown-prop": ["42", "42"]
        }
      }
      """
    let theme = try EweTheme(manifest: Data(json.utf8))
    XCTAssertTrue(theme.values("bad", dark: false).isEmpty)
    XCTAssertTrue(theme.values("bad", dark: true).isEmpty)
  }

  func testResolveWaveM1PositionObjectFitJoinedAndBadgeTokens() throws {
    let json = """
      {
        "abs-corner": {
          "position": ["absolute-bottom-end", "absolute-bottom-end"],
          "right": ["12", "12"],
          "bottom": ["-20", "-20"]
        },
        "cover-img": {
          "object-fit": ["cover", "cover"]
        },
        "shadow-btn": {
          "press-shadow": ["true", "true"],
          "border-radius": ["8", "8"],
          "border-width": ["1", "1"]
        },
        "carousel-ctrl": {
          "carousel-arrow-offset": ["16", "16"]
        },
        "bubble-button": {
          "background": ["#00000000", "#00000000"],
          "keep-button-palette": ["true", "true"]
        }
      }
      """
    let theme = try EweTheme(manifest: Data(json.utf8))

    let abs = theme.resolve("abs-corner", dark: false)
    XCTAssertEqual(abs.position, .absoluteBottomEnd)
    XCTAssertEqual(abs.right, 12)
    XCTAssertEqual(abs.bottom, -20)

    let cover = theme.resolve("cover-img", dark: false)
    XCTAssertTrue(cover.objectFitCover)

    let joinedLeft = theme.resolve("shadow-btn joined-left", dark: false)
    XCTAssertTrue(joinedLeft.pressShadow)
    XCTAssertEqual(
      joinedLeft.borderRadius,
      ThemeCornerRadii(topLeading: 8, topTrailing: 0, bottomTrailing: 0, bottomLeading: 8))

    let joinedRight = theme.resolve("shadow-btn joined-right", dark: false)
    XCTAssertEqual(
      joinedRight.borderRadius,
      ThemeCornerRadii(topLeading: 0, topTrailing: 8, bottomTrailing: 8, bottomLeading: 0))
    XCTAssertEqual(joinedRight.margin.leading, -1)

    let ctrl = theme.resolve("carousel-ctrl", dark: false)
    XCTAssertEqual(ctrl.carouselArrowOffset, 16)

    let bubbleBtn = theme.resolve("bubble-button", dark: false)
    XCTAssertTrue(bubbleBtn.backgroundIsTransparent)
    XCTAssertTrue(bubbleBtn.keepButtonPalette)

    let badge = theme.resolve("badge-count badge-blue badge-large", dark: false)
    XCTAssertNotNil(badge.background)
    XCTAssertEqual(badge.minHeight, 22)
    XCTAssertEqual(badge.fontSize, 12)

    let dot = theme.resolve("badge-dot badge-green badge-small", dark: false)
    XCTAssertEqual(dot.width, .points(8))
    XCTAssertEqual(dot.height, .points(8))
  }

  func testDynamicColorFillClassesResolveBackgroundAndKeepPalette() throws {
    let theme = EweTheme()
    let solid = theme.resolve("color-swatch color-fill-3b82f6", dark: false)
    XCTAssertEqual(solid.background, EweTheme.color("#3b82f6"))
    XCTAssertFalse(solid.backgroundIsTransparent)
    XCTAssertTrue(solid.keepButtonPalette)

    let alpha = theme.resolve("color-fill-10b98180", dark: true)
    XCTAssertEqual(alpha.background, EweTheme.color("#10b98180"))
    XCTAssertFalse(alpha.backgroundIsTransparent)
    XCTAssertTrue(alpha.keepButtonPalette)

    let clear = theme.resolve("color-fill-00000000", dark: false)
    XCTAssertEqual(clear.background, EweTheme.color("#00000000"))
    XCTAssertTrue(clear.backgroundIsTransparent)

    let dualLight = theme.resolve("picker-tile color-fill-171717ff-fafafaff", dark: false)
    XCTAssertEqual(dualLight.background, EweTheme.color("#171717ff"))
    XCTAssertTrue(dualLight.keepButtonPalette)

    let dualDark = theme.resolve("picker-tile color-fill-171717ff-fafafaff", dark: true)
    XCTAssertEqual(dualDark.background, EweTheme.color("#fafafaff"))
    XCTAssertTrue(dualDark.keepButtonPalette)
  }

  @MainActor func testWaveM3TokensMenuCheckmarkDrawingColorEmptyAndFormOverrides() throws {
    let json = """
      {
        "kit-menu-checkable": {
          "menu-checked-symbol": ["✓", "✓"],
          "font-size": ["13", "13"]
        },
        "kit-empty-tile-glyph-inline": {
          "drawing-color": ["#171717", "#fafafa"]
        },
        "kit-empty-header": {
          "width": ["384", "384"],
          "max-width": ["384", "384"]
        },
        "select-size-md": {
          "padding-horizontal": ["10", "10"],
          "min-height": ["24", "24"]
        },
        "kit-form-prefix-trigger": {
          "padding-horizontal": ["0", "0"]
        },
        "kit-form-h-xs": {
          "height": ["20", "20"],
          "min-height": ["20", "20"]
        }
      }
      """
    let theme = try EweTheme(manifest: Data(json.utf8))

    let checkable = theme.resolve("kit-menu-checkable", dark: false)
    XCTAssertEqual(checkable.menuCheckedSymbol, "✓")

    let glyphLight = theme.resolve("kit-empty-tile-glyph-inline", dark: false)
    let glyphDark = theme.resolve("kit-empty-tile-glyph-inline", dark: true)
    XCTAssertEqual(glyphLight.drawingColor, EweTheme.color("#171717"))
    XCTAssertEqual(glyphDark.drawingColor, EweTheme.color("#fafafa"))

    let emptyNode = NodeRecord(10, .stack)
    emptyNode.props[.utilityClasses] = .text("kit-empty-header")
    let (emptyStyle, _) = EweNodeStyle.resolvedCompactStyle(
      theme: theme, node: emptyNode, dark: false, compact: true)
    XCTAssertEqual(emptyStyle.maxWidth, .percent(100))

    let prefixNode = NodeRecord(11, .button)
    prefixNode.props[.utilityClasses] = .text("kit-form-prefix-trigger select-size-md kit-form-h-xs")
    let (prefixStyle, prefixPadding) = EweNodeStyle.resolvedCompactStyle(
      theme: theme, node: prefixNode, dark: false, compact: true)
    XCTAssertEqual(prefixPadding.leading, 0)
    XCTAssertEqual(prefixPadding.trailing, 0)
    XCTAssertEqual(prefixStyle.height, .points(20))
    XCTAssertEqual(prefixStyle.minHeight, 20)
  }

  #if os(iOS)
  @MainActor func testAppleIOSButtonsUseCapsuleAndJoinedButtonsKeepRoundedEdges() throws {
    let theme = EweTheme()
    let primary = NodeRecord(20, .button)
    primary.props[.utilityClasses] = .text("button-primary")
    let (primaryStyle, _) = EweNodeStyle.resolvedCompactStyle(
      theme: theme, node: primary, dark: false, compact: true, designStyle: .appleIOS)
    XCTAssertEqual(primaryStyle.borderRadius.uniform, 999)

    let joinedLeft = NodeRecord(21, .button)
    joinedLeft.props[.utilityClasses] = .text("button-primary joined-left")
    let (joinedStyle, _) = EweNodeStyle.resolvedCompactStyle(
      theme: theme, node: joinedLeft, dark: false, compact: true, designStyle: .appleIOS)
    XCTAssertEqual(joinedStyle.borderRadius.topLeading, 10)
    XCTAssertEqual(joinedStyle.borderRadius.topTrailing, 0)

    let textField = NodeRecord(22, .textInput)
    textField.props[.utilityClasses] = .text("input-field")
    let (fieldStyle, _) = EweNodeStyle.resolvedCompactStyle(
      theme: theme, node: textField, dark: false, compact: true, designStyle: .appleIOS)
    XCTAssertEqual(fieldStyle.borderRadius.uniform, 10)
    XCTAssertEqual(fieldStyle.minHeight, 36)

    let inputGroup = NodeRecord(23, .stack)
    inputGroup.props[.utilityClasses] = .text("input-group")
    let (groupStyle, _) = EweNodeStyle.resolvedCompactStyle(
      theme: theme, node: inputGroup, dark: false, compact: true, designStyle: .appleIOS)
    XCTAssertEqual(groupStyle.borderRadius.uniform, 10)

    let selectedDay = NodeRecord(24, .button)
    selectedDay.props[.utilityClasses] = .text("calendar-month-day selected-face")
    selectedDay.props[.checked] = .bool(true)
    let (dayStyle, _) = EweNodeStyle.resolvedCompactStyle(
      theme: theme, node: selectedDay, dark: false, compact: true, designStyle: .appleIOS)
    XCTAssertEqual(dayStyle.borderRadius.uniform, 999)

    let sheetModal = NodeRecord(25, .modal)
    sheetModal.props[.utilityClasses] = .text("sheet-overlay-locked sheet-no-overlay")
    XCTAssertTrue(EweModal<EmptyView>.hasClassToken("sheet-overlay-locked", in: sheetModal, children: []))
    XCTAssertTrue(EweModal<EmptyView>.hasClassToken("sheet-no-overlay", in: sheetModal, children: []))
  }

  @MainActor func testSearchInputKeepsNoOuterBoxAndLightSurfacesUseTonedPalette() throws {
    let manifestJson = """
      {
        "explorer-search": {
          "background": ["#ffffff", "#18181B"],
          "border-color": ["#d9e0eb", "#27272A"],
          "border-width": ["1", "1"],
          "border-radius": ["12", "12"],
          "height": ["48", "48"],
          "min-height": ["48", "48"],
          "padding-horizontal": ["16", "16"]
        },
        "explorer-shell": { "background": ["#F4F4F5", "#09090B"] },
        "explorer-card": {
          "background": ["#FFFFFF", "#18181B"],
          "border-color": ["#D4D4D8", "#3F3F46"],
          "border-width": ["1", "1"]
        },
        "example-frame": {
          "background": ["#F4F4F5", "#242429"],
          "border-color": ["#D4D4D8", "#3F3F46"],
          "border-width": ["1", "1"]
        }
      }
      """
    let manifest = try XCTUnwrap(manifestJson.data(using: .utf8))
    let theme = try EweTheme(manifest: manifest)

    for designStyle in [EweDesignStyle.appleIOS, EweDesignStyle.gpuiKit] {
      for dark in [false, true] {
        let search = NodeRecord(30, .searchInput)
        search.props[.utilityClasses] = .text("explorer-search explorer-controls-search")
        let (searchStyle, searchPadding) = EweNodeStyle.resolvedCompactStyle(
          theme: theme, node: search, dark: dark, compact: true, designStyle: designStyle)
        XCTAssertNil(searchStyle.background)
        XCTAssertNil(searchStyle.borderColor)
        XCTAssertNil(searchStyle.borderWidth)
        XCTAssertTrue(searchStyle.borderRadius.isZero)
        XCTAssertTrue(searchPadding.isZero)
        XCTAssertNil(searchStyle.height)
        XCTAssertNil(searchStyle.minHeight)
      }
    }

    let page = NodeRecord(31, .stack)
    page.props[.utilityClasses] = .text("explorer-shell")
    let (iosPage, _) = EweNodeStyle.resolvedCompactStyle(
      theme: theme, node: page, dark: false, compact: true, designStyle: .appleIOS)
    XCTAssertEqual(iosPage.background, EweTheme.color("#E5E5EA"))

    let (gpuiPage, _) = EweNodeStyle.resolvedCompactStyle(
      theme: theme, node: page, dark: false, compact: true, designStyle: .gpuiKit)
    XCTAssertEqual(gpuiPage.background, EweTheme.color("#E4E5EA"))

    let card = NodeRecord(32, .stack)
    card.props[.utilityClasses] = .text("explorer-card")
    let (iosCard, _) = EweNodeStyle.resolvedCompactStyle(
      theme: theme, node: card, dark: false, compact: true, designStyle: .appleIOS)
    XCTAssertEqual(iosCard.background, EweTheme.color("#F7F7FA"))

    let (gpuiCard, _) = EweNodeStyle.resolvedCompactStyle(
      theme: theme, node: card, dark: false, compact: true, designStyle: .gpuiKit)
    XCTAssertEqual(gpuiCard.background, EweTheme.color("#F7F7FA"))
    XCTAssertEqual(gpuiCard.borderColor, EweTheme.color("#C4C6CE"))

    let nested = NodeRecord(33, .stack)
    nested.props[.utilityClasses] = .text("example-frame")
    let (iosNested, _) = EweNodeStyle.resolvedCompactStyle(
      theme: theme, node: nested, dark: false, compact: true, designStyle: .appleIOS)
    XCTAssertEqual(iosNested.background, EweTheme.color("#EBEBF0"))

    let (gpuiNested, _) = EweNodeStyle.resolvedCompactStyle(
      theme: theme, node: nested, dark: false, compact: true, designStyle: .gpuiKit)
    XCTAssertEqual(gpuiNested.background, EweTheme.color("#EAEBF0"))
    XCTAssertEqual(gpuiNested.borderColor, EweTheme.color("#C4C6CE"))
  }
  #endif
}
