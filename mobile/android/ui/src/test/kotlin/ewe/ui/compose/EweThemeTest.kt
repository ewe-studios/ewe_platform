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
}
