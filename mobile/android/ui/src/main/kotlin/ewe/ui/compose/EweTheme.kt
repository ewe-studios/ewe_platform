package ewe.ui.compose

import android.content.res.AssetManager
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import ewe.ui.PropId
import ewe.ui.runtime.NodeRecord
import ewe.ui.runtime.Property
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject

/** Selects the native Android design language for rendered Ewe surfaces and controls. */
enum class EweDesignStyle {
    MATERIAL,
    GPUIKIT,
}

/** Soft, low-glare off-white Material Design 3 light color scheme. */
fun eweMaterialLightColorScheme(): ColorScheme = lightColorScheme(
    primary = Color(0xFF6750A4),
    onPrimary = Color(0xFFFFFFFF),
    primaryContainer = Color(0xFFEADDFF),
    onPrimaryContainer = Color(0xFF21005D),
    secondary = Color(0xFF625B71),
    onSecondary = Color(0xFFFFFFFF),
    secondaryContainer = Color(0xFFE8DEF8),
    onSecondaryContainer = Color(0xFF1D192B),
    background = Color(0xFFF2EFF6),
    onBackground = Color(0xFF1D1B20),
    surface = Color(0xFFF9F7FB),
    onSurface = Color(0xFF1D1B20),
    surfaceVariant = Color(0xFFE8E3F0),
    onSurfaceVariant = Color(0xFF49454F),
    surfaceDim = Color(0xFFEBE7F1),
    surfaceBright = Color(0xFFFAF8FC),
    surfaceContainerLowest = Color(0xFFFAF8FC),
    surfaceContainerLow = Color(0xFFF2EFF6),
    surfaceContainer = Color(0xFFEEEAF4),
    surfaceContainerHigh = Color(0xFFE8E3F0),
    surfaceContainerHighest = Color(0xFFE2DCEB),
    outline = Color(0xFF79747E),
    outlineVariant = Color(0xFFCAC4D0),
)

/** Refined Material Design 3 dark color scheme with distinct tonal surfaces. */
fun eweMaterialDarkColorScheme(): ColorScheme = darkColorScheme(
    primary = Color(0xFFD0BCFF),
    onPrimary = Color(0xFF381E72),
    primaryContainer = Color(0xFF4F378B),
    onPrimaryContainer = Color(0xFFEADDFF),
    secondary = Color(0xFFCCC2DC),
    onSecondary = Color(0xFF332D41),
    secondaryContainer = Color(0xFF4A4458),
    onSecondaryContainer = Color(0xFFE8DEF8),
    background = Color(0xFF141218),
    onBackground = Color(0xFFE6E0E9),
    surface = Color(0xFF1D1B20),
    onSurface = Color(0xFFE6E0E9),
    surfaceVariant = Color(0xFF49454F),
    onSurfaceVariant = Color(0xFFCAC4D0),
    surfaceDim = Color(0xFF141218),
    surfaceBright = Color(0xFF3B383E),
    surfaceContainerLowest = Color(0xFF100E14),
    surfaceContainerLow = Color(0xFF1D1B20),
    surfaceContainer = Color(0xFF211F26),
    surfaceContainerHigh = Color(0xFF2B2930),
    surfaceContainerHighest = Color(0xFF36343B),
    outline = Color(0xFF938F99),
    outlineVariant = Color(0xFF49454F),
)

/** True when a color is neutral grayscale and can adapt to Material 3 surface or ink tokens. */
internal fun Color.isNeutral(): Boolean {
    if (alpha <= 0.01f) return true
    val maxChannel = maxOf(red, green, blue)
    val minChannel = minOf(red, green, blue)
    return (maxChannel - minChannel) < 0.08f
}

/** Named utilities from the Rust theme, with optional explicit wire token mappings. */
class EweTheme(
    val colors: Map<UInt, Color> = emptyMap(),
    val fonts: Map<UInt, TextStyle> = emptyMap(),
    private val utilities: Map<String, Map<String, Pair<String, String>>> = emptyMap(),
) {
    companion object {
        /** Read the output of GeneratedTheme.native_manifest. */
        fun fromManifest(json: String): EweTheme {
            val manifest = Json.parseToJsonElement(json).jsonObject
            return EweTheme(utilities = manifest.entries.associate { (name, element) ->
                val properties = element.jsonObject
                name to properties.entries.associate { (key, value) ->
                    val pair = value.jsonArray
                    require(pair.size == 2) { "Theme property $key must contain two values" }
                    val light = (pair[0] as? JsonPrimitive)?.takeIf { it.isString }?.content
                        ?: throw IllegalArgumentException("Theme property $key light value must be a string")
                    val dark = (pair[1] as? JsonPrimitive)?.takeIf { it.isString }?.content
                        ?: throw IllegalArgumentException("Theme property $key dark value must be a string")
                    key to (light to dark)
                }
            })
        }

        /** Read and parse a theme manifest from an application asset. */
        fun fromAsset(assets: AssetManager, path: String): EweTheme =
            assets.open(path).bufferedReader().use { fromManifest(it.readText()) }

        internal fun length(text: String): Float? =
            text.removeSuffix("px").removeSuffix("pt").toFloatOrNull()?.takeIf { it.isFinite() && it >= 0f }

        internal fun cornerRadii(text: String): List<Float>? {
            val parts = text.trim().split(Regex("\\s+")).filter { it.isNotEmpty() }
            if (parts.size != 4) return null
            val values = parts.map { length(it) ?: return null }
            return values
        }

        internal fun signedLength(text: String): Float? =
            text.removeSuffix("px").removeSuffix("pt").toFloatOrNull()?.takeIf { it.isFinite() }

        internal fun fraction(text: String): Float? =
            text.takeIf { it.endsWith('%') }?.dropLast(1)?.toFloatOrNull()
                ?.takeIf { it.isFinite() && it >= 0f }?.div(100f)?.coerceAtMost(1f)

        internal fun percentNumber(text: String): Float? =
            text.removeSuffix("%").toFloatOrNull()
                ?.takeIf { it.isFinite() && it >= 0f }?.div(100f)?.coerceAtMost(1f)

        internal fun opacity(text: String): Float? =
            text.toFloatOrNull()?.takeIf { it.isFinite() && it in 0f..1f }

        internal fun nonNegativeFloat(text: String): Float? =
            text.toFloatOrNull()?.takeIf { it.isFinite() && it >= 0f }

        internal fun bool(text: String): Boolean? = when (text) {
            "true" -> true
            "false" -> false
            else -> null
        }

        internal fun fontWeight(text: String): FontWeight? {
            val numeric = text.toIntOrNull()
            if (numeric != null && numeric in 1..1000) return FontWeight(numeric)
            return when (text.lowercase()) {
                "thin" -> FontWeight.Thin
                "extralight" -> FontWeight.ExtraLight
                "light" -> FontWeight.Light
                "normal", "regular" -> FontWeight.Normal
                "medium" -> FontWeight.Medium
                "semibold" -> FontWeight.SemiBold
                "bold" -> FontWeight.Bold
                "extrabold" -> FontWeight.ExtraBold
                "black" -> FontWeight.Black
                else -> null
            }
        }

        internal fun fontFamily(text: String): FontFamily? = when (text.lowercase()) {
            "monospace", "menlo", "monaco", "consolas" -> FontFamily.Monospace
            "serif" -> FontFamily.Serif
            "sans-serif", ".systemuifont", "avenir next" -> FontFamily.SansSerif
            "default" -> FontFamily.Default
            else -> null
        }

        internal fun textAlign(text: String): TextAlign? = when (text.lowercase()) {
            "left" -> TextAlign.Left
            "center" -> TextAlign.Center
            "right" -> TextAlign.Right
            "start" -> TextAlign.Start
            "end" -> TextAlign.End
            else -> null
        }

        internal fun textOverflow(text: String): TextOverflow? = when (text.lowercase()) {
            "ellipsis" -> TextOverflow.Ellipsis
            "clip" -> TextOverflow.Clip
            else -> null
        }

        internal fun color(text: String): Color? {
            if (!text.startsWith('#')) return null
            var hex = text.substring(1)
            if (hex.length == 3 || hex.length == 4) hex = hex.flatMap { listOf(it, it) }.joinToString("")
            if (hex.length == 6) hex += "ff"
            if (hex.length != 8) return null
            val rgba = hex.toLongOrNull(16) ?: return null
            return Color(((rgba ushr 8) or ((rgba and 255) shl 24)).toInt())
        }

        internal fun isSupportedProperty(key: String, value: String): Boolean = when (key) {
            "color", "background", "border-color", "accent-color", "placeholder-color", "drawing-color",
            "drawing-grid-color", "plot-grid-color", "plot-grid-axis-color", "bar-end-color",
            "flow-text-color", "flow-muted-color", "flow-growth-color", "flow-decline-color" ->
                color(value) != null
            "plot-grid-intervals", "plot-grid-top", "plot-grid-bottom", "plot-grid-axis",
            "plot-stroke-width", "plot-dot-radius",
            "plot-inset-left", "plot-inset-top", "plot-inset-bottom",
            "bar-radius", "ribbon-alpha", "ribbon-faded-alpha", "stack-band-limit" ->
                length(value) != null
            "plot-grid-dashed" -> bool(value) != null
            "plot-grid-direction" -> value in setOf("horizontal", "vertical")
            "bar-corners" -> value in setOf("top", "all")
            "bar-gradient" -> value in setOf("across", "down", "diagonal")
            "padding", "padding-narrow", "padding-top", "padding-bottom", "padding-left", "padding-right",
            "padding-horizontal", "padding-vertical", "padding-x", "padding-y",
            "gap", "grid-columns", "grid-columns-medium", "grid-columns-wide", "grid-columns-large",
            "font-size", "font-size-narrow", "line-height",
            "border-width", "border-top-width", "top-rule-width", "border-bottom-width", "border-left-width", "border-right-width",
            "border-radius-top",
            "min-width", "min-height", "flex-basis" ->
                length(value) != null
            "border-radius" ->
                length(value) != null || cornerRadii(value) != null
            "margin", "margin-top", "margin-bottom", "margin-left", "margin-right",
            "margin-horizontal", "margin-vertical", "margin-inline-start",
            "letter-spacing", "top", "right", "bottom", "left" ->
                signedLength(value) != null
            "carousel-arrow-offset" ->
                length(value) != null
            "width", "height", "max-width", "max-height" ->
                length(value) != null || fraction(value) != null
            "width-percent" ->
                percentNumber(value) != null
            "font-weight" ->
                fontWeight(value) != null
            "font-family" ->
                fontFamily(value) != null
            "text-align" ->
                textAlign(value) != null
            "text-overflow" ->
                textOverflow(value) != null
            "opacity" ->
                opacity(value) != null
            "flex-grow", "flex-shrink" ->
                nonNegativeFloat(value) != null
            "fill-width", "fill-height", "underline", "visually-hidden",
            "press-shadow", "keep-button-palette" ->
                bool(value) != null
            "layout", "layout-narrow", "scroll-direction" ->
                value == "horizontal" || value == "vertical"
            "position" ->
                value in setOf(
                    "absolute-fill",
                    "absolute-bottom",
                    "absolute-end",
                    "absolute-start",
                    "absolute-top-start",
                    "absolute-bottom-end",
                    "toast",
                )
            "object-fit" ->
                value in setOf("contain", "cover", "fill", "none", "scale-down")
            "button-symbol" ->
                true
            "menu-checked-symbol", "radio-checked-symbol" ->
                value.isNotEmpty()
            "justify-content" ->
                value in setOf("start", "center", "end", "space-between", "space-around", "space-evenly")
            "align-items", "align-self" ->
                value in setOf("start", "center", "end", "stretch")
            "flex-direction" ->
                value in setOf("row", "column", "row-reverse", "column-reverse")
            "flex-wrap" ->
                value == "wrap" || value == "nowrap"
            "border-style" ->
                value == "solid" || value == "dashed"
            "overflow", "overflow-x" ->
                value in setOf("hidden", "visible", "scroll", "auto")
            else -> false
        }
    }

    internal fun values(classes: String, dark: Boolean, narrow: Boolean = false): Map<String, String> = buildMap {
        val words = classes.split(Regex("\\s+"))
        for (specific in listOf(false, true)) {
            for (word in words) {
                if (word.isEmpty() || word.startsWith("android-") != specific) continue
                val base = word.removePrefix("android-")
                if (base.startsWith("color-fill-")) {
                    val spec = base.removePrefix("color-fill-")
                    val parts = spec.split('-')
                    val hex = when {
                        parts.size == 2 -> if (dark) parts[1] else parts[0]
                        parts.size == 1 -> parts[0]
                        else -> ""
                    }
                    if (hex.length in setOf(3, 4, 6, 8) && color("#$hex") != null) {
                        put("background", "#$hex")
                    }
                }
                for ((key, pair) in utilities[base].orEmpty()) {
                    val value = if (dark) pair.second else pair.first
                    if (isSupportedProperty(key, value)) put(key, value)
                }
            }
            if (!specific && "kit-form-prefix-trigger" in words) {
                for ((key, pair) in utilities["kit-form-prefix-trigger"].orEmpty()) {
                    val value = if (dark) pair.second else pair.first
                    if (isSupportedProperty(key, value)) put(key, value)
                }
            }
        }
        if (narrow) {
            get("padding-narrow")?.let { put("padding", it) }
            get("font-size-narrow")?.let { put("font-size", it) }
            get("layout-narrow")?.let { put("layout", it) }
        }
    }
}

/** Edge spacing resolved from utility classes and explicit node properties. */
internal data class EdgeInsets(
    val start: Float = 0f,
    val top: Float = 0f,
    val end: Float = 0f,
    val bottom: Float = 0f,
) {
    val isNonZero: Boolean
        get() = start != 0f || top != 0f || end != 0f || bottom != 0f

    fun toPaddingValues(): PaddingValues = PaddingValues(
        start = start.coerceAtLeast(0f).dp,
        top = top.coerceAtLeast(0f).dp,
        end = end.coerceAtLeast(0f).dp,
        bottom = bottom.coerceAtLeast(0f).dp,
    )
}

/** Resolve explicit properties and class values before the native control applies its defaults. */
internal class NodeAppearance(
    node: NodeRecord,
    style: ScreenStyle,
    dark: Boolean,
    narrow: Boolean = false,
) {
    internal val values = style.theme.values(node.props[PropId.UTILITY_CLASSES]?.label.orEmpty(), dark, narrow)

    // Colors
    val foreground: Color?
    val background: Color?
    val border: Color?
    val accent: Color? = values["accent-color"]?.let(EweTheme::color)
    val placeholderColor: Color? = values["placeholder-color"]?.let(EweTheme::color)
    val drawingColor: Color? = values["drawing-color"]?.let(EweTheme::color)
    val drawingGridColor: Color? = values["drawing-grid-color"]?.let(EweTheme::color)
    val plotGridIntervals: Int = values["plot-grid-intervals"]?.let(EweTheme::length)?.toInt() ?: 0
    val plotGridDashed: Boolean = values["plot-grid-dashed"]?.let(EweTheme::bool) ?: false
    val plotGridTop: Float = values["plot-grid-top"]?.let(EweTheme::length) ?: 0f
    val plotGridBottom: Float = values["plot-grid-bottom"]?.let(EweTheme::length) ?: 0f
    val plotGridVertical: Boolean = values["plot-grid-direction"] == "vertical"
    val plotGridAxis: Int? = values["plot-grid-axis"]?.let(EweTheme::length)?.toInt()
    val plotGridColor: Color? = values["plot-grid-color"]?.let(EweTheme::color)
    val plotGridAxisColor: Color? = values["plot-grid-axis-color"]?.let(EweTheme::color) ?: plotGridColor
    val plotStrokeWidth: Float? = values["plot-stroke-width"]?.let(EweTheme::length)
    val plotDotRadius: Float? = values["plot-dot-radius"]?.let(EweTheme::length)
    val plotInsetLeft: Float = values["plot-inset-left"]?.let(EweTheme::length) ?: 0f
    val plotInsetTop: Float = values["plot-inset-top"]?.let(EweTheme::length) ?: 0f
    val plotInsetBottom: Float = values["plot-inset-bottom"]?.let(EweTheme::length) ?: 0f
    val barCorners: String? = values["bar-corners"]
    val barRadius: Float = values["bar-radius"]?.let(EweTheme::length) ?: 0f
    val barGradient: String? = values["bar-gradient"]
    val barEndColor: Color? = values["bar-end-color"]?.let(EweTheme::color)
    val ribbonAlpha: Int? = values["ribbon-alpha"]?.let(EweTheme::length)?.toInt()
    val ribbonFadedAlpha: Int? = values["ribbon-faded-alpha"]?.let(EweTheme::length)?.toInt()
    val stackBandLimit: Float? = values["stack-band-limit"]?.let(EweTheme::length)
    val flowTextColor: Color? = values["flow-text-color"]?.let(EweTheme::color)
    val flowMutedColor: Color? = values["flow-muted-color"]?.let(EweTheme::color)
    val flowGrowthColor: Color? = values["flow-growth-color"]?.let(EweTheme::color)
    val flowDeclineColor: Color? = values["flow-decline-color"]?.let(EweTheme::color)

    // Typography
    val font: TextStyle?
    val fontSize: Float?
    val fontWeight: FontWeight? = values["font-weight"]?.let(EweTheme::fontWeight)
    val fontFamily: FontFamily? = values["font-family"]?.let(EweTheme::fontFamily)
    val lineHeight: Float? = values["line-height"]?.let(EweTheme::length)
    val letterSpacing: Float? = values["letter-spacing"]?.let(EweTheme::signedLength)
    val textAlign: TextAlign? = values["text-align"]?.let(EweTheme::textAlign)
    val textOverflow: TextOverflow? = values["text-overflow"]?.let(EweTheme::textOverflow)
    val underline: Boolean? = values["underline"]?.let(EweTheme::bool)

    // Padding and margin
    val padding: Float
    val paddingInsets: EdgeInsets
    val marginInsets: EdgeInsets

    // Sizing and layout
    val width: String? = values["width"]
    val height: String? = values["height"]
    val minWidth: Float? = values["min-width"]?.let(EweTheme::length)
    val minHeight: Float? = values["min-height"]?.let(EweTheme::length)
    val maxWidth: String? = values["max-width"]
    val maxHeight: String? = values["max-height"]
    val widthPercent: Float? = values["width-percent"]?.let(EweTheme::percentNumber)
    val fillWidth: Boolean = values["fill-width"]?.let(EweTheme::bool) == true
    val fillHeight: Boolean = values["fill-height"]?.let(EweTheme::bool) == true
    val layout: String? = values["layout"]
    val gap: Float? = values["gap"]?.let(EweTheme::length)
    val gridColumns: Int? = values["grid-columns"]?.let(EweTheme::length)?.toInt()?.takeIf { it > 0 }
    val clipOverflow: Boolean = values["overflow"] == "hidden"
    val scrollDirection: String? = values["scroll-direction"]
    val scrollHorizontal: Boolean = scrollDirection == "horizontal" ||
        values["overflow-x"] in setOf("scroll", "auto") ||
        values["overflow"] in setOf("scroll", "auto")

    // Positioning, media, and component hints
    val position: String? = values["position"]
    val top: Float? = values["top"]?.let(EweTheme::signedLength)
    val right: Float? = values["right"]?.let(EweTheme::signedLength)
    val bottom: Float? = values["bottom"]?.let(EweTheme::signedLength)
    val left: Float? = values["left"]?.let(EweTheme::signedLength)
    val pressShadow: Boolean = values["press-shadow"]?.let(EweTheme::bool) == true
    val keepButtonPalette: Boolean = values["keep-button-palette"]?.let(EweTheme::bool) == true
    val carouselArrowOffset: Float? = values["carousel-arrow-offset"]?.let(EweTheme::length)
    val objectFit: String? = values["object-fit"]
    val buttonSymbol: String? = values["button-symbol"]
    val menuCheckedSymbol: String? = values["menu-checked-symbol"] ?: values["radio-checked-symbol"]

    // Border and radius
    val borderWidth: Float? = values["border-width"]?.let(EweTheme::length)
    val borderTopWidth: Float? = (values["border-top-width"] ?: values["top-rule-width"])?.let(EweTheme::length)
    val borderBottomWidth: Float? = values["border-bottom-width"]?.let(EweTheme::length)
    val borderLeftWidth: Float? = values["border-left-width"]?.let(EweTheme::length)
    val borderRightWidth: Float? = values["border-right-width"]?.let(EweTheme::length)
    val borderStyle: String? = values["border-style"]
    val radius: Float? = values["border-radius"]?.let(EweTheme::length)
    val cornerRadii: List<Float>? = values["border-radius"]?.let(EweTheme::cornerRadii)
    val radiusTop: Float? = values["border-radius-top"]?.let(EweTheme::length)

    // Opacity and visibility
    val opacity: Float? = values["opacity"]?.let(EweTheme::opacity)
    val visuallyHidden: Boolean = values["visually-hidden"]?.let(EweTheme::bool) == true

    // Alignment and flex
    val justifyContent: String? = values["justify-content"]
    val centered: Boolean = justifyContent == "center"
    val alignItems: String? = values["align-items"]
    val alignSelf: String? = values["align-self"]
    val flexGrow: Float? = values["flex-grow"]?.let(EweTheme::nonNegativeFloat)
    val flexShrink: Float? = values["flex-shrink"]?.let(EweTheme::nonNegativeFloat)
    val flexBasis: Float? = values["flex-basis"]?.let(EweTheme::length)
    val flexDirection: String? = values["flex-direction"]
    val flexWrap: Boolean = values["flex-wrap"] == "wrap"

    val shape: Shape
        get() = when {
            cornerRadii != null && cornerRadii.size == 4 -> RoundedCornerShape(
                topStart = cornerRadii[0].dp,
                topEnd = cornerRadii[1].dp,
                bottomEnd = cornerRadii[2].dp,
                bottomStart = cornerRadii[3].dp,
            )
            radius != null -> RoundedCornerShape(radius.dp)
            radiusTop != null -> RoundedCornerShape(topStart = radiusTop.dp, topEnd = radiusTop.dp)
            else -> RectangleShape
        }

    init {
        fun resolveColor(prop: UShort, key: String): Color? {
            val explicit = node.props[prop] as? Property.Color
            return if (explicit != null) style.colors(explicit.token) else values[key]?.let(EweTheme::color)
        }
        foreground = resolveColor(PropId.COLOR, "color")
        background = resolveColor(PropId.BACKGROUND, "background")
        border = values["border-color"]?.let(EweTheme::color)
        val token = node.props[PropId.FONT] as? Property.Font
        font = token?.let { style.fonts(it.token) }
        fontSize = if (token == null) values["font-size"]?.let(EweTheme::length) else null

        val basePadding = (node.props[PropId.PADDING] as? Property.Length)?.number
            ?: values["padding"]?.let(EweTheme::length) ?: 0f
        padding = basePadding
        val padH = values["padding-horizontal"]?.let(EweTheme::length)
            ?: values["padding-x"]?.let(EweTheme::length)
        val padV = values["padding-vertical"]?.let(EweTheme::length)
            ?: values["padding-y"]?.let(EweTheme::length)
        paddingInsets = EdgeInsets(
            start = values["padding-left"]?.let(EweTheme::length) ?: padH ?: basePadding,
            top = values["padding-top"]?.let(EweTheme::length) ?: padV ?: basePadding,
            end = values["padding-right"]?.let(EweTheme::length) ?: padH ?: basePadding,
            bottom = values["padding-bottom"]?.let(EweTheme::length) ?: padV ?: basePadding,
        )

        val baseMargin = values["margin"]?.let(EweTheme::signedLength) ?: 0f
        val marginH = values["margin-horizontal"]?.let(EweTheme::signedLength)
        val marginV = values["margin-vertical"]?.let(EweTheme::signedLength)
        marginInsets = EdgeInsets(
            start = values["margin-inline-start"]?.let(EweTheme::signedLength)
                ?: values["margin-left"]?.let(EweTheme::signedLength) ?: marginH ?: baseMargin,
            top = values["margin-top"]?.let(EweTheme::signedLength) ?: marginV ?: baseMargin,
            end = values["margin-right"]?.let(EweTheme::signedLength) ?: marginH ?: baseMargin,
            bottom = values["margin-bottom"]?.let(EweTheme::signedLength) ?: marginV ?: baseMargin,
        )
    }
}
