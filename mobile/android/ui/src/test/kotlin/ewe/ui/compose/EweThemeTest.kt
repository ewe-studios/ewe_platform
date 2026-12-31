package ewe.ui.compose

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import ewe.ui.NodeKind
import ewe.ui.PropId
import ewe.ui.compose.behaviours.BehaviourRegistry
import ewe.ui.runtime.NodeRecord
import ewe.ui.runtime.Property
import org.junit.jupiter.api.Assertions.*
import org.junit.jupiter.api.Test

class EweThemeTest {
    private fun style(theme: EweTheme) = ScreenStyle(
        colors = theme.colors::get,
        fonts = theme.fonts::get,
        image = { _, _ -> },
        webView = { _, _ -> },
        behaviours = BehaviourRegistry.standard,
        theme = theme,
    )

    @Test
    fun parsesFullLayoutSpacingBorderTypographyAndFlexTokens() {
        val manifest = """
            {
              "card": {
                "layout": ["horizontal", "horizontal"],
                "padding": ["16", "16"],
                "padding-horizontal": ["12", "12"],
                "padding-top": ["8", "8"],
                "margin-top": ["24", "24"],
                "margin-inline-start": ["-14", "-14"],
                "gap": ["6", "6"],
                "grid-columns": ["3", "3"],
                "border-width": ["1", "1"],
                "border-color": ["#E5E5E5", "#262626"],
                "border-style": ["solid", "solid"],
                "border-radius": ["8", "8"],
                "background": ["#FFFFFF", "#171717"],
                "color": ["#0A0A0A", "#FAFAFA"],
                "font-size": ["14", "14"],
                "font-weight": ["600", "600"],
                "font-family": ["monospace", "monospace"],
                "line-height": ["20", "20"],
                "letter-spacing": ["-1.2", "-1.2"],
                "text-align": ["right", "right"],
                "text-overflow": ["ellipsis", "ellipsis"],
                "underline": ["true", "true"],
                "opacity": ["0.75", "0.5"],
                "justify-content": ["space-between", "space-between"],
                "align-items": ["center", "center"],
                "align-self": ["end", "end"],
                "flex-grow": ["1", "1"],
                "flex-shrink": ["0", "0"],
                "flex-basis": ["200", "200"],
                "flex-direction": ["row-reverse", "row-reverse"],
                "flex-wrap": ["wrap", "wrap"],
                "fill-width": ["true", "true"],
                "width-percent": ["50", "50"],
                "min-width": ["64", "64"],
                "min-height": ["32", "32"],
                "overflow": ["hidden", "hidden"]
              }
            }
        """.trimIndent()
        val theme = EweTheme.fromManifest(manifest)
        val node = NodeRecord(2u, NodeKind.STACK).apply {
            props[PropId.UTILITY_CLASSES] = Property.Text("card")
        }

        val light = NodeAppearance(node, style(theme), dark = false)
        assertEquals("horizontal", light.layout)
        assertEquals(EdgeInsets(start = 12f, top = 8f, end = 12f, bottom = 16f), light.paddingInsets)
        assertEquals(EdgeInsets(start = -14f, top = 24f, end = 0f, bottom = 0f), light.marginInsets)
        assertEquals(6f, light.gap)
        assertEquals(3, light.gridColumns)
        assertEquals(1f, light.borderWidth)
        assertEquals("solid", light.borderStyle)
        assertEquals(8f, light.radius)
        assertEquals(RoundedCornerShape(8.dp), light.shape)
        assertEquals(EweTheme.color("#FFFFFF"), light.background)
        assertEquals(EweTheme.color("#0A0A0A"), light.foreground)
        assertEquals(EweTheme.color("#E5E5E5"), light.border)
        assertEquals(14f, light.fontSize)
        assertEquals(FontWeight(600), light.fontWeight)
        assertEquals(FontFamily.Monospace, light.fontFamily)
        assertEquals(20f, light.lineHeight)
        assertEquals(-1.2f, light.letterSpacing)
        assertEquals(TextAlign.Right, light.textAlign)
        assertEquals(TextOverflow.Ellipsis, light.textOverflow)
        assertEquals(true, light.underline)
        assertEquals(0.75f, light.opacity)
        assertEquals("space-between", light.justifyContent)
        assertFalse(light.centered)
        assertEquals("center", light.alignItems)
        assertEquals("end", light.alignSelf)
        assertEquals(1f, light.flexGrow)
        assertEquals(0f, light.flexShrink)
        assertEquals(200f, light.flexBasis)
        assertEquals("row-reverse", light.flexDirection)
        assertTrue(light.flexWrap)
        assertTrue(light.fillWidth)
        assertEquals(0.5f, light.widthPercent)
        assertEquals(64f, light.minWidth)
        assertEquals(32f, light.minHeight)
        assertTrue(light.clipOverflow)

        val dark = NodeAppearance(node, style(theme), dark = true)
        assertEquals(EweTheme.color("#171717"), dark.background)
        assertEquals(EweTheme.color("#FAFAFA"), dark.foreground)
        assertEquals(EweTheme.color("#262626"), dark.border)
        assertEquals(0.5f, dark.opacity)
    }

    @Test
    fun androidOverrideTakesPrecedenceAndInvalidValuesAreRejected() {
        val theme = EweTheme.fromManifest(
            """
            {
              "p-md": {"padding": ["16px", "16px"]},
              "p-sm": {"padding": ["8px", "8px"]},
              "bad": {
                "padding": ["20%", "20%"],
                "opacity": ["1.5", "1.5"],
                "border-style": ["dotted", "dotted"],
                "unknown-prop": ["value", "value"]
              }
            }
            """.trimIndent(),
        )
        val resolved = theme.values("android-p-sm p-md bad ios-p-lg", dark = false)
        assertEquals(mapOf("padding" to "8px"), resolved)
    }

    @Test
    fun explicitNodePropertiesOverrideThemeUtilityValues() {
        val theme = EweTheme(
            colors = mapOf(1u to Color.Red, 2u to Color.Blue),
            utilities = mapOf(
                "box" to mapOf(
                    "color" to ("#000000" to "#FFFFFF"),
                    "background" to ("#EEEEEE" to "#111111"),
                    "padding" to ("12" to "12"),
                    "border-radius-top" to ("10" to "10"),
                ),
            ),
        )
        val node = NodeRecord(3u, NodeKind.STACK).apply {
            props[PropId.UTILITY_CLASSES] = Property.Text("box")
            props[PropId.COLOR] = Property.Color(1u)
            props[PropId.BACKGROUND] = Property.Color(2u)
            props[PropId.PADDING] = Property.Length(20f, 0u)
        }
        val appearance = NodeAppearance(node, style(theme), dark = false)
        assertEquals(Color.Red, appearance.foreground)
        assertEquals(Color.Blue, appearance.background)
        assertEquals(20f, appearance.padding)
        assertEquals(EdgeInsets(20f, 20f, 20f, 20f), appearance.paddingInsets)
        assertEquals(RoundedCornerShape(topStart = 10.dp, topEnd = 10.dp), appearance.shape)
    }

    @Test
    fun borderSpecResolvesUniformPerEdgeAndDashedStrokes() {
        val manifest = """
            {
              "divider": {
                "border-color": ["#D4D4D4", "#404040"],
                "border-bottom-width": ["1", "1"]
              },
              "dashed-card": {
                "border-color": ["#737373", "#A3A3A3"],
                "border-width": ["2", "2"],
                "border-style": ["dashed", "dashed"]
              },
              "mixed-edges": {
                "border-color": ["#171717", "#FAFAFA"],
                "border-width": ["1", "1"],
                "border-top-width": ["3", "3"],
                "border-left-width": ["0", "0"],
                "border-right-width": ["2", "2"],
                "border-style": ["dashed", "dashed"]
              },
              "default-width": {
                "border-color": ["#0A0A0A", "#FFFFFF"]
              },
              "zero-width": {
                "border-color": ["#0A0A0A", "#FFFFFF"],
                "border-width": ["0", "0"]
              }
            }
        """.trimIndent()
        val theme = EweTheme.fromManifest(manifest)

        val divider = NodeRecord(10u, NodeKind.STACK).apply {
            props[PropId.UTILITY_CLASSES] = Property.Text("divider")
        }
        val dividerSpec = BorderSpec.fromAppearance(NodeAppearance(divider, style(theme), dark = false))
        assertNotNull(dividerSpec)
        assertEquals(0f, dividerSpec!!.top)
        assertEquals(1f, dividerSpec.bottom)
        assertEquals(0f, dividerSpec.left)
        assertEquals(0f, dividerSpec.right)
        assertFalse(dividerSpec.isUniform)
        assertFalse(dividerSpec.dashed)

        val dashed = NodeRecord(11u, NodeKind.STACK).apply {
            props[PropId.UTILITY_CLASSES] = Property.Text("dashed-card")
        }
        val dashedSpec = BorderSpec.fromAppearance(NodeAppearance(dashed, style(theme), dark = false))
        assertNotNull(dashedSpec)
        assertEquals(2f, dashedSpec!!.top)
        assertTrue(dashedSpec.isUniform)
        assertTrue(dashedSpec.dashed)

        val mixed = NodeRecord(12u, NodeKind.STACK).apply {
            props[PropId.UTILITY_CLASSES] = Property.Text("mixed-edges")
        }
        val mixedSpec = BorderSpec.fromAppearance(NodeAppearance(mixed, style(theme), dark = false))
        assertNotNull(mixedSpec)
        assertEquals(3f, mixedSpec!!.top)
        assertEquals(1f, mixedSpec.bottom)
        assertEquals(0f, mixedSpec.left)
        assertEquals(2f, mixedSpec.right)
        assertFalse(mixedSpec.isUniform)
        assertTrue(mixedSpec.dashed)

        val defaultWidth = NodeRecord(13u, NodeKind.STACK).apply {
            props[PropId.UTILITY_CLASSES] = Property.Text("default-width")
        }
        val defaultSpec = BorderSpec.fromAppearance(NodeAppearance(defaultWidth, style(theme), dark = false))
        assertNotNull(defaultSpec)
        assertEquals(2f, defaultSpec!!.top)
        assertTrue(defaultSpec.isUniform)
        assertFalse(defaultSpec.dashed)

        val zeroWidth = NodeRecord(14u, NodeKind.STACK).apply {
            props[PropId.UTILITY_CLASSES] = Property.Text("zero-width")
        }
        assertNull(BorderSpec.fromAppearance(NodeAppearance(zeroWidth, style(theme), dark = false)))
    }

    @Test
    fun parsesScrollPositionOffsetShadowCarouselObjectFitAndSkipsTransparentBorders() {
        val manifest = """
            {
              "overlay-box": {
                "scroll-direction": ["horizontal", "horizontal"],
                "position": ["absolute-bottom-end", "absolute-bottom-end"],
                "top": ["-4", "-4"],
                "right": ["12", "12"],
                "bottom": ["-20", "-20"],
                "left": ["6", "6"],
                "press-shadow": ["true", "true"],
                "keep-button-palette": ["true", "true"],
                "carousel-arrow-offset": ["16", "16"],
                "object-fit": ["cover", "cover"],
                "border-color": ["#00000000", "#00000000"],
                "border-width": ["1", "1"]
              }
            }
        """.trimIndent()
        val theme = EweTheme.fromManifest(manifest)
        val node = NodeRecord(20u, NodeKind.STACK).apply {
            props[PropId.UTILITY_CLASSES] = Property.Text("overlay-box")
        }
        val appearance = NodeAppearance(node, style(theme), dark = false)
        assertTrue(appearance.scrollHorizontal)
        assertEquals("horizontal", appearance.scrollDirection)
        assertEquals("absolute-bottom-end", appearance.position)
        assertEquals(-4f, appearance.top)
        assertEquals(12f, appearance.right)
        assertEquals(-20f, appearance.bottom)
        assertEquals(6f, appearance.left)
        assertTrue(appearance.pressShadow)
        assertTrue(appearance.keepButtonPalette)
        assertEquals(16f, appearance.carouselArrowOffset)
        assertEquals("cover", appearance.objectFit)
        assertNull(BorderSpec.fromAppearance(appearance))
    }

    @Test
    fun parsesDynamicColorFillAndAllowsEmptyButtonSymbol() {
        val manifest = """
            {
              "swatch": {
                "button-symbol": ["", ""],
                "width": ["24", "24"],
                "height": ["24", "24"]
              }
            }
        """.trimIndent()
        val theme = EweTheme.fromManifest(manifest)
        val node = NodeRecord(21u, NodeKind.BUTTON).apply {
            text = "#3B82F6"
            props[PropId.UTILITY_CLASSES] = Property.Text("swatch color-fill-3b82f6")
        }
        val appearance = NodeAppearance(node, style(theme), dark = false)
        assertEquals(EweTheme.color("#3b82f6"), appearance.background)
        assertEquals("", appearance.buttonSymbol)

        val alphaNode = NodeRecord(22u, NodeKind.BUTTON).apply {
            props[PropId.UTILITY_CLASSES] = Property.Text("color-fill-ef444480")
        }
        assertEquals(EweTheme.color("#ef444480"), NodeAppearance(alphaNode, style(theme), dark = true).background)

        val themedSwatch = NodeRecord(24u, NodeKind.BUTTON).apply {
            props[PropId.UTILITY_CLASSES] = Property.Text("color-fill-171717ff-fafafaff")
        }
        assertEquals(EweTheme.color("#171717ff"), NodeAppearance(themedSwatch, style(theme), dark = false).background)
        assertEquals(EweTheme.color("#fafafaff"), NodeAppearance(themedSwatch, style(theme), dark = true).background)

        val invalidNode = NodeRecord(23u, NodeKind.BUTTON).apply {
            props[PropId.UTILITY_CLASSES] = Property.Text("color-fill-zzzzzz")
        }
        assertNull(NodeAppearance(invalidNode, style(theme), dark = false).background)
    }

    @Test
    fun parsesDrawingColorMenuCheckedSymbolAndPrefixTriggerPrecedence() {
        val manifest = """
            {
              "empty-icon": {
                "drawing-color": ["#171717", "#FAFAFA"]
              },
              "kit-menu-checkable": {
                "menu-checked-symbol": ["✓", "✓"]
              },
              "select-option": {
                "radio-checked-symbol": ["✓", "✓"]
              },
              "kit-form-prefix-trigger": {
                "padding-horizontal": ["0", "0"]
              },
              "select-size-md": {
                "padding-horizontal": ["10", "10"]
              }
            }
        """.trimIndent()
        val theme = EweTheme.fromManifest(manifest)

        val iconNode = NodeRecord(30u, NodeKind.DRAWING_SURFACE).apply {
            props[PropId.UTILITY_CLASSES] = Property.Text("empty-icon")
        }
        assertEquals(EweTheme.color("#171717"), NodeAppearance(iconNode, style(theme), dark = false).drawingColor)
        assertEquals(EweTheme.color("#FAFAFA"), NodeAppearance(iconNode, style(theme), dark = true).drawingColor)

        val menuItem = NodeRecord(31u, NodeKind.BUTTON).apply {
            props[PropId.UTILITY_CLASSES] = Property.Text("kit-menu-checkable")
        }
        assertEquals("✓", NodeAppearance(menuItem, style(theme), dark = false).menuCheckedSymbol)

        val selectOption = NodeRecord(33u, NodeKind.BUTTON).apply {
            props[PropId.UTILITY_CLASSES] = Property.Text("select-option")
        }
        assertEquals("✓", NodeAppearance(selectOption, style(theme), dark = false).menuCheckedSymbol)

        val prefixTrigger = NodeRecord(32u, NodeKind.BUTTON).apply {
            props[PropId.UTILITY_CLASSES] = Property.Text("kit-form-prefix-trigger select-size-md")
        }
        val prefixApp = NodeAppearance(prefixTrigger, style(theme), dark = false)
        assertEquals(0f, prefixApp.paddingInsets.start)
        assertEquals(0f, prefixApp.paddingInsets.end)
    }

    @Test
    fun parsesFourValueAsymmetricBorderRadius() {
        val manifest = """
            {
              "sent-bubble": {
                "border-radius": ["18 18 4 18", "18 18 4 18"]
              },
              "received-bubble": {
                "border-radius": ["18px 18px 18px 4px", "18px 18px 18px 4px"]
              }
            }
        """.trimIndent()
        val theme = EweTheme.fromManifest(manifest)

        val sent = NodeRecord(40u, NodeKind.STACK).apply {
            props[PropId.UTILITY_CLASSES] = Property.Text("sent-bubble")
        }
        val sentApp = NodeAppearance(sent, style(theme), dark = false)
        assertEquals(listOf(18f, 18f, 4f, 18f), sentApp.cornerRadii)
        assertEquals(
            RoundedCornerShape(topStart = 18.dp, topEnd = 18.dp, bottomEnd = 4.dp, bottomStart = 18.dp),
            sentApp.shape,
        )

        val received = NodeRecord(41u, NodeKind.STACK).apply {
            props[PropId.UTILITY_CLASSES] = Property.Text("received-bubble")
        }
        val receivedApp = NodeAppearance(received, style(theme), dark = true)
        assertEquals(listOf(18f, 18f, 18f, 4f), receivedApp.cornerRadii)
        assertEquals(
            RoundedCornerShape(topStart = 18.dp, topEnd = 18.dp, bottomEnd = 18.dp, bottomStart = 4.dp),
            receivedApp.shape,
        )
    }

    @Test
    fun liftsNearInvisibleRadarAndPlotGridColors() {
        val lowLightRadar = EweTheme.color("#E5E5E599")!!
        val lowDarkRadar = EweTheme.color("#26262699")!!
        val strongLightRadar = EweTheme.color("#4755695C")!!
        val strongDarkRadar = EweTheme.color("#F4F4F75C")!!

        assertEquals(strongLightRadar, ensureGridContrast(lowLightRadar, dark = false, isRadar = true))
        assertEquals(strongDarkRadar, ensureGridContrast(lowDarkRadar, dark = true, isRadar = true))
        assertEquals(strongLightRadar, ensureGridContrast(strongLightRadar, dark = false, isRadar = true))
        assertEquals(strongDarkRadar, ensureGridContrast(strongDarkRadar, dark = true, isRadar = true))

        val lowLightPlot = EweTheme.color("#EDEDED")!!
        val lowDarkPlot = EweTheme.color("#222222")!!
        val strongLightPlot = EweTheme.color("#4755692E")!!
        val strongDarkPlot = EweTheme.color("#F4F4F72E")!!

        assertEquals(strongLightPlot, ensureGridContrast(lowLightPlot, dark = false, isRadar = false))
        assertEquals(strongDarkPlot, ensureGridContrast(lowDarkPlot, dark = true, isRadar = false))
        assertEquals(strongLightPlot, ensureGridContrast(strongLightPlot, dark = false, isRadar = false))
        assertEquals(strongDarkPlot, ensureGridContrast(strongDarkPlot, dark = true, isRadar = false))
    }
}
