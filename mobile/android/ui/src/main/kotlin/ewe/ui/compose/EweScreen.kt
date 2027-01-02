package ewe.ui.compose

import android.animation.ValueAnimator
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.graphics.BitmapFactory
import android.os.Build
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawOutline
import androidx.compose.ui.graphics.drawscope.Fill
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.selection.triStateToggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.LocalViewConfiguration
import androidx.compose.ui.platform.ViewConfiguration
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.*
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.intl.LocaleList
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.sp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupPositionProvider
import androidx.compose.ui.window.PopupProperties
import ewe.ui.android.AndroidDeviceNotifier
import io.github.ewe_studios.ewe.core.NativeGraphics
import ewe.ui.DrawingFit
import ewe.ui.EventId
import ewe.ui.NodeKind
import ewe.ui.PropId
import ewe.ui.compose.behaviours.BehaviourRegistry
import ewe.ui.runtime.*
import kotlin.math.roundToInt

/** Overrides system dark mode for EweTheme token resolution when non-null. */
val LocalDarkTheme = compositionLocalOf<Boolean?> { null }

/** Selects between native Android Material 3 styling and desktop GPUIKit token styling. */
val LocalDesignStyle = compositionLocalOf { EweDesignStyle.MATERIAL }

/** Skips rendering specific node IDs when a host provides native chrome for them. */
val LocalHiddenNodeIds = compositionLocalOf<Set<UInt>> { emptySet() }

/** Tracks whether composition is inside an unbounded vertical scroll container. */
val LocalInsideVerticalScroll = compositionLocalOf { false }

/** Tracks whether composition is inside an unbounded horizontal scroll container. */
val LocalInsideHorizontalScroll = compositionLocalOf { false }

private val LocalImageContentScale = compositionLocalOf { ContentScale.Crop }

private val ABSOLUTE_POSITIONS = setOf(
    "absolute-fill",
    "absolute-bottom",
    "absolute-end",
    "absolute-start",
    "absolute-top-start",
    "absolute-bottom-end",
)

private val LocalSuppressNegativeStartOffset = compositionLocalOf { false }
private val LocalInsidePickerDialog = compositionLocalOf { false }
private val LocalInsideMenuPopup = compositionLocalOf { false }
private val LocalTextChangeSettledTick = compositionLocalOf { 0 }

data class ScreenStyle(
    val colors: (UInt) -> Color?,
    val fonts: (UInt) -> TextStyle?,
    val image: @Composable (String, Modifier) -> Unit,
    val webView: @Composable (WebViewSpec, Modifier) -> Unit,
    val behaviours: BehaviourRegistry,
    val theme: EweTheme = EweTheme(),
    val graphics: (() -> NativeGraphics)? = null,
)

@Composable
fun EweScreen(
    store: NodeStore,
    bridge: EventBridge,
    modifier: Modifier = Modifier,
    behaviours: BehaviourRegistry = remember { BehaviourRegistry.standard },
    imageLoader: @Composable (String, Modifier) -> Unit = { source, m -> DefaultEweIcon(source, m) },
    webView: @Composable (WebViewSpec, Modifier) -> Unit = { _, m -> Spacer(m) },
    colors: ((UInt) -> Color)? = null,
    fonts: ((UInt) -> TextStyle)? = null,
    theme: EweTheme = EweTheme(),
    graphics: (() -> NativeGraphics)? = null,
    rootId: UInt = 1u,
) {
    val style =
        ScreenStyle(
            colors ?: theme.colors::get,
            fonts ?: theme.fonts::get,
            imageLoader,
            webView,
            behaviours,
            theme,
            graphics,
        )
    val screenModifier = if (LocalInsideVerticalScroll.current) modifier.fillMaxWidth() else modifier.fillMaxSize()
    var textSettledTick by remember { mutableIntStateOf(0) }
    DisposableEffect(bridge) {
        bridge.onTextChangeSettled = { textSettledTick += 1 }
        onDispose {
            bridge.onTextChangeSettled = null
        }
    }
    CompositionLocalProvider(LocalTextChangeSettledTick provides textSettledTick) {
        NodeView(store, bridge, rootId, style, screenModifier)
    }
}

internal fun NodeRecord.flag(key: UShort, fallback: Boolean = false) =
    (props[key] as? Property.Flag)?.value ?: fallback

/** Keep a named control mounted when a swap changes its properties. */
internal val NodeRecord.renderIdentity: Any
    get() {
        val name = props[PropId.ID]?.label
        return if (name != null &&
            (kind == NodeKind.TEXT_INPUT || kind == NodeKind.SEARCH_INPUT || kind == NodeKind.TEXTAREA ||
                kind == NodeKind.TOGGLE || kind == NodeKind.CHECKBOX || kind == NodeKind.RADIO ||
                kind == NodeKind.TOGGLE_BUTTON || kind == NodeKind.SLIDER || kind == NodeKind.RANGE_SLIDER ||
                kind == NodeKind.SELECT || kind == NodeKind.COMBOBOX || kind == NodeKind.COMMAND ||
                kind == NodeKind.TOOLBAR || kind == NodeKind.DRAWING_SURFACE ||
                kind == NodeKind.BUTTON || kind == NodeKind.STACK || kind == NodeKind.SCROLL ||
                kind == NodeKind.MODAL)
        ) {
            kind to name
        } else id
    }

internal val NodeRecord.checkboxState: ToggleableState
    get() = when {
        flag(PropId.INDETERMINATE) -> ToggleableState.Indeterminate
        flag(PropId.CHECKED) -> ToggleableState.On
        else -> ToggleableState.Off
    }

internal val NodeRecord.renderDirection: LayoutDirection?
    get() = when (props[PropId.DIR]?.label) {
        "rtl" -> LayoutDirection.Rtl
        "ltr" -> LayoutDirection.Ltr
        else -> null
    }

private fun NodeRecord.length(key: UShort) = (props[key] as? Property.Length)?.number ?: 0f

private fun Modifier.sizeProp(value: Property?, width: Boolean): Modifier {
    val size = value as? Property.Length ?: return this
    lengthToDp(size)?.let {
        return if (width) width(it) else height(it)
    }
    fractionOf(size)?.let {
        return if (width) fillMaxWidth(it) else fillMaxHeight(it)
    }
    return this
}

private fun Modifier.limitSize(maxWidth: String?, maxHeight: String?): Modifier {
    if (maxWidth == null && maxHeight == null) return this
    return layout { measurable, constraints ->
        fun limit(css: String?, min: Int, max: Int, bounded: Boolean): Int {
            if (css == null) return max
            val pixels = EweTheme.length(css)?.dp?.roundToPx()
                ?: EweTheme.fraction(css)?.takeIf { bounded }?.let { (max * it).roundToInt() }
                ?: return max
            return pixels.coerceIn(min, max)
        }
        val item = measurable.measure(
            constraints.copy(
                maxWidth = limit(maxWidth, constraints.minWidth, constraints.maxWidth, constraints.hasBoundedWidth),
                maxHeight = limit(maxHeight, constraints.minHeight, constraints.maxHeight, constraints.hasBoundedHeight),
            ),
        )
        layout(item.width, item.height) { item.placeRelative(0, 0) }
    }
}

@Composable
fun NodeView(
    store: NodeStore,
    bridge: EventBridge,
    id: UInt,
    style: ScreenStyle,
    modifier: Modifier = Modifier,
) {
    val focus = remember(store, id) { CommandFocus() }
    CompositionLocalProvider(LocalCommandFocus provides focus) {
        LayerHost(modifier) {
            RenderNode(store, bridge, id, style)
        }
    }
}

/** Remember a keyboard command when touch input temporarily clears keyboard focus. */
internal class CommandFocus {
    private var command: String? = null
    private var language: String? = null

    fun remember(name: String?, locale: String?) {
        command = name
        language = locale
    }

    fun forget(name: String) {
        if (command == name) remember(null, null)
    }

    fun changed(name: String, locale: String?): Boolean {
        if (command != name || locale == null || language == locale) return false
        language = locale
        return true
    }
}

private val LocalCommandFocus = staticCompositionLocalOf<CommandFocus> { error("Missing screen focus") }
private val LocalRenderLanguage = compositionLocalOf<String?> { null }

private class SpokenCommand(var language: String?, var label: String?)

// Android tracks screen reader focus separately from keyboard focus.
private fun View.hasSpokenFocus(name: String): Boolean {
    val node = accessibilityNodeProvider?.findFocus(AccessibilityNodeInfo.FOCUS_ACCESSIBILITY) ?: return false
    try {
        return node.isAccessibilityFocused && node.viewIdResourceName == name
    } finally {
        // Android stops pooling these nodes in Android 13.
        @Suppress("DEPRECATION")
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) node.recycle()
    }
}

@Composable
private fun Modifier.commandSpeech(name: String, language: String?, label: String?): Modifier {
    val view = LocalView.current
    val previous = remember(name) { SpokenCommand(language, label) }
    // Read the focused node before Compose applies the translated command.
    val announce = remember(name, language, label) {
        language != null && previous.language != null && language != previous.language &&
            !label.isNullOrEmpty() && label != previous.label && view.hasSpokenFocus(name)
    }
    SideEffect {
        previous.language = language
        previous.label = label
    }
    return if (announce) semantics { liveRegion = LiveRegionMode.Polite } else this
}

@Composable
internal fun Modifier.commandFocus(record: NodeRecord, name: String?, enabled: Boolean): Modifier {
    val owner = LocalCommandFocus.current
    if (record.kind != NodeKind.BUTTON || name == null || !enabled) {
        return onFocusChanged { if (it.isFocused) owner.remember(null, null) }
    }
    val language = LocalRenderLanguage.current
    val input = LocalInputModeManager.current
    val requester = remember(name) { FocusRequester() }
    DisposableEffect(owner, name) { onDispose { owner.forget(name) } }
    LaunchedEffect(owner, name, language) {
        if (owner.changed(name, language)) {
            if (!input.requestInputMode(InputMode.Keyboard) || !requester.requestFocus()) owner.forget(name)
        }
    }
    return commandSpeech(name, language, record.props[PropId.A11Y_LABEL]?.label ?: record.text)
        .focusRequester(requester)
        .onFocusChanged { if (it.isFocused) owner.remember(name, language) }
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalComposeUiApi::class)
@Composable
private fun RenderNode(
    store: NodeStore,
    bridge: EventBridge,
    id: UInt,
    style: ScreenStyle,
    modifier: Modifier = Modifier,
) {
    val record = store.record(id) ?: return
    val language = record.props[PropId.LANG]?.label?.takeIf { it.isNotBlank() }
    val direction = record.renderDirection ?: LocalLayoutDirection.current
    val locales = remember(language) { language?.let { LocaleList(it) } }
    CompositionLocalProvider(
        LocalLayoutDirection provides direction,
        LocalRenderLanguage provides (language ?: LocalRenderLanguage.current),
    ) {
        ProvideTextStyle(TextStyle(localeList = locales)) {
            RenderContent(store, bridge, record, style, modifier)
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalComposeUiApi::class, ExperimentalLayoutApi::class)
@Composable
private fun RenderContent(
    store: NodeStore,
    bridge: EventBridge,
    record: NodeRecord,
    style: ScreenStyle,
    modifier: Modifier,
) {
    val id = record.id
    if (id in LocalHiddenNodeIds.current) return
    val classes = record.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
    if ("system-notification-request" in classes) {
        val context = LocalContext.current
        val childRecords = record.children.mapNotNull(store::record)
        val title = childRecords.firstOrNull { child ->
            child.props[PropId.UTILITY_CLASSES]?.label?.split(' ')?.contains("system-notification-title") == true
        }?.text.orEmpty()
        val body = childRecords.firstOrNull { child ->
            child.props[PropId.UTILITY_CLASSES]?.label?.split(' ')?.contains("system-notification-body") == true
        }?.text.orEmpty()
        val deliveryKey = record.props[PropId.ID]?.label ?: "${record.id}:$title:$body"
        LaunchedEffect(deliveryKey, title, body) {
            AndroidDeviceNotifier.post(context, deliveryKey, title, body)
        }
        return
    }
    if (shouldHideTouchClass(classes)) return
    val bindings = record.behaviours.sorted().mapNotNull(style.behaviours::get)
    val hidden = record.flag(PropId.HIDDEN)
    if (hidden && bindings.none { it.transition }) return
    val enabled = record.flag(PropId.ENABLED, true)
    val scroll = bindings.all { it.scrollEnabled }
    val parent = record.parent?.let(store::record)
    val formInputs = FormInputs.current
    val dark = LocalDarkTheme.current ?: isSystemInDarkTheme()
    val designStyle = LocalDesignStyle.current
    val isMaterial = designStyle == EweDesignStyle.MATERIAL
    val narrow = LocalConfiguration.current.screenWidthDp < 600
    val appearance = NodeAppearance(record, style, dark, narrow)
    val isButtonKind = record.kind == NodeKind.BUTTON ||
        record.kind == NodeKind.TOOLBAR_BUTTON ||
        record.kind == NodeKind.SUBMIT_BUTTON ||
        record.kind == NodeKind.CANCEL_BUTTON ||
        record.kind == NodeKind.DESTRUCTIVE_BUTTON ||
        record.kind == NodeKind.TOGGLE_BUTTON
    val isButtonWithContentStack = record.kind == NodeKind.STACK && "button-with-content" in classes
    val nodeIdName = record.props[PropId.ID]?.label
    val inMaterialAlertDialog = isMaterial && LocalInsideMaterialAlertDialog.current
    val isMaterialAlertCross = inMaterialAlertDialog && isButtonKind &&
        ("kit-confirm-cross" in classes || nodeIdName == "alert-dialog-cross")
    val isMaterialAlertAction = inMaterialAlertDialog && isButtonKind && !isMaterialAlertCross
    val isMaterialAlertFooter = inMaterialAlertDialog && record.kind == NodeKind.STACK &&
        "alert-dialog-footer" in classes
    val isMaterialAlertContainer = inMaterialAlertDialog && (
        isMaterialAlertFooter ||
            "alert-dialog-content" in classes ||
            "alert-dialog-body" in classes ||
            "alert-dialog-header" in classes ||
            "kit-confirm-copy" in classes
        )
    val isMaterialAlertIcon = inMaterialAlertDialog && record.kind == NodeKind.IMAGE &&
        (nodeIdName == "alert-dialog-icon" || "kit-confirm-info" in classes || "kit-confirm-warning" in classes)
    val isMaterialAlertCrossIcon = inMaterialAlertDialog && record.kind == NodeKind.IMAGE &&
        (nodeIdName == "alert-dialog-cross-icon" || "kit-confirm-cross-icon" in classes)
    val insideMenuPopup = LocalInsideMenuPopup.current
    val popupParentClasses = parent?.props?.get(PropId.UTILITY_CLASSES)?.label?.split(' ').orEmpty()
    val isTabsInlineMenu = "tabs" in popupParentClasses && "menu-entries" in classes
    val isMenuPopup = record.kind == NodeKind.STACK && !insideMenuPopup && !isTabsInlineMenu && (
        "menu-entries" in classes ||
            "accordion-menu" in classes ||
            "button-demo-menu" in classes ||
            ("kit-menu-popup" in classes && "diff-frame-surface" !in classes)
        )
    val isComboboxPopup = record.kind == NodeKind.STACK && !insideMenuPopup && "kit-combo-popup" in classes
    val isFloatingPopup = record.kind == NodeKind.STACK && !insideMenuPopup && !isComboboxPopup && !isTabsInlineMenu && (
        isMenuPopup ||
            "popover" in classes ||
            "picker-popover" in classes ||
            "kit-dp-popup" in classes ||
            classes.any { it.startsWith("popup-anchor-") }
        )
    val isPopupSurface = false
    val isModal = record.kind == NodeKind.MODAL
    val insideHorizontalScroll = LocalInsideHorizontalScroll.current
    val keepPalette = appearance.keepButtonPalette ||
        "keep-button-palette" in classes ||
        "calendar-month-day" in classes ||
        "badge-icon" in classes ||
        "avatar" in classes ||
        "avatar-fallback" in classes ||
        "bubble-pill" in classes ||
        classes.any {
            it.startsWith("kit-carousel-") ||
                (it.startsWith("bubble-") && it != "bubble-muted" && it != "bubble-outline") ||
                it.startsWith("color-fill-")
        }
    val fixedSizeButton = "calendar-month-day" in classes ||
        classes.any { it.startsWith("kit-carousel-") } ||
        (keepPalette && appearance.height != null && !("picker-tab" in classes) && !("picker-tile" in classes))
    val visibleButtonText = appearance.buttonSymbol ?: record.text.orEmpty()
    val isDismissButton = isButtonKind && ("kit-dismiss" in classes || appearance.buttonSymbol == "×")
    val compactGlyphButton = isButtonKind &&
        visibleButtonText.trim() in setOf("×", "✕", "✖", "x", "X", "+", "-", "←", "→", "‹", "›")
    val hasVisibleButtonText = isButtonKind && visibleButtonText.isNotBlank() && !compactGlyphButton
    var m = modifier
    if (appearance.marginInsets.isNonZero && !isModal) {
        m = m.padding(
            start = appearance.marginInsets.start.coerceAtLeast(0f).dp,
            top = appearance.marginInsets.top.coerceAtLeast(0f).dp,
            end = appearance.marginInsets.end.coerceAtLeast(0f).dp,
            bottom = appearance.marginInsets.bottom.coerceAtLeast(0f).dp,
        )
        val offsetX = if (LocalSuppressNegativeStartOffset.current) 0f else appearance.marginInsets.start.coerceAtMost(0f)
        val offsetY = appearance.marginInsets.top.coerceAtMost(0f)
        if (offsetX != 0f || offsetY != 0f) {
            m = m.offset(x = offsetX.dp, y = offsetY.dp)
        }
    }
    if (!isModal) {
        val effectiveMaxWidth = if (narrow && record.kind == NodeKind.STACK && appearance.fillWidth &&
            appearance.maxWidth?.endsWith('%') == true
        ) {
            null
        } else {
            appearance.maxWidth
        }
        val ignoreFixedPickerStackWidth = (LocalInsidePickerDialog.current || insideMenuPopup) &&
            record.kind == NodeKind.STACK &&
            record.props[PropId.WIDTH] is Property.Length &&
            (record.props[PropId.WIDTH] as Property.Length).number >= 200f
        val isMaterialTabIcon = isMaterial && record.kind == NodeKind.IMAGE &&
            ("kit-tabs-glyph-icon" in classes || "kit-tabs-strip-icon" in classes)
        m = m
            .limitSize(effectiveMaxWidth, appearance.maxHeight)
            .let {
                if (isMaterialTabIcon) it.size(18.dp)
                else if (isMaterialAlertIcon) it.size(24.dp)
                else if (isMaterialAlertCrossIcon) it.size(18.dp)
                else if (ignoreFixedPickerStackWidth) it.fillMaxWidth()
                else it.sizeProp(record.props[PropId.WIDTH], true)
            }
            .let { mod ->
                if (isMaterialTabIcon || isMaterialAlertIcon || isMaterialAlertCrossIcon || isMaterialAlertAction) {
                    mod
                } else {
                    val heightProp = record.props[PropId.HEIGHT]
                    val isListRow = "kit-sheet-list-row" in classes || "kit-sheet-food-row" in classes
                    if (heightProp != null && (isListRow || (!fixedSizeButton && (hasVisibleButtonText || isButtonWithContentStack)))) {
                        val hDp = lengthToDp(heightProp as? Property.Length)
                        if (hDp != null) mod.heightIn(min = if (isListRow) maxOf(hDp, 36.dp) else hDp) else mod.sizeProp(heightProp, false)
                    } else {
                        mod.sizeProp(heightProp, false)
                    }
                }
            }
        val isMaterialCalendarExpand = isMaterial && (
            ("kit-calendar" in classes && "kit-calendar-wide" !in classes) ||
                ("kit-dp-cal" in classes && "kit-dp-cal-2" !in classes) ||
                ("kit-calendar-grids" in classes && "kit-dp-grids-2" !in classes && (!narrow || "kit-calendar-wide" !in classes)) ||
                ("kit-calendar-nav" in classes && "kit-dp-nav-2" !in classes && (!narrow || "kit-calendar-wide-nav" !in classes)) ||
                "kit-calendar-month" in classes ||
                "calendar-day-grid" in classes ||
                "calendar-day-row" in classes ||
                "kit-calendar-picker" in classes ||
                "calendar-picker-months" in classes ||
                "calendar-picker-years" in classes ||
                (LocalInsidePickerDialog.current && (
                    "kit-dp-cal-col" in classes ||
                        "kit-dp-popup-body" in classes ||
                        "kit-dp-popup-row" in classes ||
                        "kit-dp-presets" in classes
                    ))
            )
        val isCalendarSingleLineTitle = "kit-calendar-title" in classes || "kit-calendar-title-slot" in classes
        val isNarrowWideCalendar = narrow && (
            "kit-calendar-wide" in classes ||
                "kit-calendar-scroll" in classes ||
                "kit-calendar-wide-nav" in classes ||
                "kit-calendar-picker" in classes ||
                "calendar-picker-months" in classes ||
                "calendar-picker-years" in classes
            )
        val isMaterialCalendarDaySize = isMaterial && "calendar-month-day" in classes
        val isMaterialCalendarOutsideSize = isMaterial &&
            ("kit-calendar-weekday" in classes || "calendar-adjacent" in classes || "calendar-outside" in classes)
        if (isMaterialCalendarExpand || isNarrowWideCalendar) {
            m = m.fillMaxWidth()
        } else if (isMaterialCalendarDaySize) {
            m = m.requiredSize(40.dp)
        } else if (isCalendarSingleLineTitle) {
            m = m.wrapContentWidth(unbounded = false)
        } else if (record.props[PropId.WIDTH] == null && !("picker-tile" in classes) && !isMaterialCalendarOutsideSize) {
            val isMultiActionAlertButton = isMaterialAlertAction &&
                "alert-dialog-footer" in popupParentClasses &&
                (parent?.children?.size ?: 0) > 1
            when {
                appearance.fillWidth && !isMultiActionAlertButton -> m = m.fillMaxWidth()
                appearance.widthPercent != null -> m = m.fillMaxWidth(appearance.widthPercent)
                appearance.width != null -> {
                    EweTheme.length(appearance.width)?.let { w ->
                        m = when {
                            fixedSizeButton ->
                                m.width(w.dp)
                            narrow && w > 300f && !insideHorizontalScroll ->
                                m.fillMaxWidth().widthIn(max = w.dp)
                            hasVisibleButtonText || isButtonWithContentStack || isPopupSurface ->
                                m.widthIn(min = w.dp)
                            else ->
                                m.width(w.dp)
                        }
                    } ?: EweTheme.fraction(appearance.width)?.let { m = m.fillMaxWidth(it) }
                }
            }
        }
        val isStandaloneSearch = record.kind == NodeKind.SEARCH_INPUT &&
            "kit-combo-search" !in classes &&
            "select-search-input" !in classes
        if (record.props[PropId.HEIGHT] == null && !("picker-tile" in classes) && !isStandaloneSearch && !isMaterialAlertAction && !isMaterialAlertCross) {
            when {
                appearance.fillHeight -> if (!LocalInsideVerticalScroll.current) m = m.fillMaxHeight()
                appearance.height != null -> {
                    EweTheme.length(appearance.height)?.let { h ->
                        val isListRow = "kit-sheet-list-row" in classes || "kit-sheet-food-row" in classes
                        val isFlexibleCombo = record.kind == NodeKind.COMBOBOX ||
                            "kit-combo-search-bar" in classes ||
                            "kit-combo-search" in classes ||
                            "kit-combo-row" in classes
                        val isFlexibleEditorBar = narrow && (
                            "editor-tabs" in classes ||
                                "editor-toolbar" in classes
                            )
                        val isFlexibleTabsTrack = "kit-tabs-segmented-track" in classes
                        val isMaterialStatusBarTarget = isMaterial && (
                            "status-bar" in classes ||
                                "kit-status-bar" in classes ||
                                "kit-status-cmd" in classes
                            )
                        m = if (isMaterialStatusBarTarget) {
                            m.heightIn(min = maxOf(h.dp, 48.dp))
                        } else if (isListRow) {
                            m.heightIn(min = maxOf(h.dp, 36.dp))
                        } else if (isFlexibleCombo) {
                            val minH = if ("kit-combo-search-bar" in classes || "kit-combo-search" in classes) {
                                maxOf(h.dp, 42.dp)
                            } else {
                                h.dp
                            }
                            m.heightIn(min = minH)
                        } else if (isFlexibleEditorBar || isFlexibleTabsTrack || (!fixedSizeButton && (hasVisibleButtonText || isButtonWithContentStack))) {
                            m.heightIn(min = if (insideMenuPopup && isButtonWithContentStack) maxOf(h.dp, 44.dp) else h.dp)
                        } else if (record.kind == NodeKind.TEXT_INPUT &&
                            ("text-input-large" in classes || "kit-form-h-lg" in classes)
                        ) {
                            m.height(maxOf(h, 54f).dp)
                        } else if ("att-file-xsmall" in classes) {
                            m.height(maxOf(h, 48f).dp)
                        } else if ("att-bar" in classes) {
                            m.height(maxOf(h, 3f).dp)
                        } else if ("att-row" in classes) {
                            m.height(maxOf(h, 74f).dp)
                        } else {
                            m.height(h.dp)
                        }
                    } ?: EweTheme.fraction(appearance.height)?.let { m = m.fillMaxHeight(it) }
                }
            }
        }
        appearance.minWidth?.let {
            if (it > 0f && !(narrow && it > 300f && !insideHorizontalScroll)) m = m.widthIn(min = it.dp)
        }
        appearance.minHeight?.let { if (it > 0f) m = m.heightIn(min = it.dp) }
    }
    val name = record.props[PropId.ID]?.label
    if (record.kind == NodeKind.BUTTON || record.kind == NodeKind.TEXT_INPUT ||
        record.kind == NodeKind.SEARCH_INPUT || record.kind == NodeKind.TEXTAREA ||
        record.kind == NodeKind.TOGGLE || record.kind == NodeKind.TOGGLE_BUTTON ||
        record.kind == NodeKind.SLIDER
    ) {
        m = m.commandFocus(record, name, enabled)
    }
    val buttonFallbackLabel = when {
        isButtonKind && !appearance.buttonSymbol.isNullOrEmpty() ->
            record.text?.takeIf { it.isNotBlank() }
                ?: record.children.mapNotNull { store.record(it)?.text?.takeIf { t -> t.isNotBlank() } }.firstOrNull()
        isButtonKind && "select-trigger" in classes ->
            record.text?.takeIf { it.isNotBlank() }
        else -> null
    }
    val label = record.props[PropId.A11Y_LABEL]?.label?.takeIf { it.isNotBlank() }
        ?: buttonFallbackLabel
    if (record.kind != NodeKind.TOGGLE && record.kind != NodeKind.CHECKBOX && record.kind != NodeKind.RADIO) {
        // A duplicate plain description hides the language span on the spoken button text.
        val localizedTextNamesButton = record.kind == NodeKind.BUTTON && record.children.isEmpty() &&
            appearance.buttonSymbol.isNullOrEmpty() &&
            "select-trigger" !in classes &&
            LocalRenderLanguage.current != null && !label.isNullOrEmpty() && label == record.text
        val applyContentDesc = label != null && record.kind != NodeKind.DRAWING_SURFACE && !localizedTextNamesButton
        if (name != null) {
            m = m.testTag(name).semantics {
                testTagsAsResourceId = true
                if (applyContentDesc) contentDescription = label
                if (!enabled) disabled()
            }
        } else if (applyContentDesc || !enabled) {
            m = m.semantics {
                if (applyContentDesc) contentDescription = label
                if (!enabled) disabled()
            }
        }
    }
    if (appearance.visuallyHidden) {
        m = m.size(1.dp).alpha(0.01f)
    } else if (record.props[PropId.UTILITY_CLASSES]?.label?.split(' ')?.contains("animate-pulse") == true) {
        val opacity = if (ValueAnimator.areAnimatorsEnabled()) {
            val transition = rememberInfiniteTransition(label = "Pulse")
            transition.animateFloat(0.7f, 0.5f, infiniteRepeatable(tween(2000), RepeatMode.Reverse), label = "Opacity").value
        } else 0.7f
        m = m.alpha(opacity)
    } else {
        appearance.opacity?.let { m = m.alpha(it) }
    }
    val isPrimaryStyledButton = isButtonKind && (
        record.kind == NodeKind.SUBMIT_BUTTON ||
            classes.any {
                it.contains("primary", ignoreCase = true) && !it.contains("outline", ignoreCase = true)
            }
        )
    val isDangerStyledButton = isButtonKind && (
        record.kind == NodeKind.DESTRUCTIVE_BUTTON ||
            classes.any { it.contains("danger", ignoreCase = true) }
        )
    val isTextLinkButton = isButtonKind && ("breadcrumb-route" in classes || "external-link" in classes)
    val styledButton = (record.kind == NodeKind.BUTTON ||
        record.kind == NodeKind.CANCEL_BUTTON ||
        record.kind == NodeKind.SUBMIT_BUTTON ||
        record.kind == NodeKind.DESTRUCTIVE_BUTTON ||
        record.kind == NodeKind.TOOLBAR_BUTTON) &&
        parent?.kind != NodeKind.SEGMENTED_CONTROL &&
        !isTextLinkButton &&
        (appearance.background != null || appearance.border != null || isDismissButton || appearance.menuCheckedSymbol != null)
    val hasVisibleSurface = (appearance.background != null && appearance.background.alpha > 0f) ||
        (BorderSpec.fromAppearance(appearance)?.hasVisibleEdge == true)
    val isSecondaryStyledButton = isButtonKind && (
        classes.any { it.contains("secondary", ignoreCase = true) && !it.contains("outline", ignoreCase = true) } ||
            ("button-demo-default" in classes && ("joined-left" in classes || "joined-right" in classes))
        )
    val isCompactPaletteControl = "picker-tile" in classes ||
        "calendar-month-day" in classes ||
        "badge-icon" in classes ||
        "picker-tab" in classes ||
        "picker-size" in classes ||
        "picker-field" in classes ||
        "picker-accent" in classes ||
        "kit-form-prefix-trigger" in classes ||
        "kit-dismiss" in classes ||
        classes.any {
            it.startsWith("kit-carousel-") ||
                it.startsWith("bubble-") ||
                it.startsWith("color-fill-")
        }
    val stackChildNodes = if (record.kind == NodeKind.STACK) record.children.mapNotNull(store::record) else emptyList()
    val isInputWrapperStack = record.kind == NodeKind.STACK && (
        "input-shell" in classes ||
            "input-group" in classes ||
            "input-group-row" in classes ||
            "input-wrap" in classes ||
            stackChildNodes.any { child ->
                child.kind == NodeKind.TEXT_INPUT ||
                    child.kind == NodeKind.SEARCH_INPUT ||
                    child.children.mapNotNull(store::record).any {
                        it.kind == NodeKind.TEXT_INPUT || it.kind == NodeKind.SEARCH_INPUT
                    }
            }
        )
    val preserveExplicitRadius = "kit-empty-icon-tile" in classes ||
        "kit-empty-outline-panel" in classes ||
        "kit-empty-constrained-panel" in classes ||
        "form-name-group" in classes
    val parentClasses = parent?.props?.get(PropId.UTILITY_CLASSES)?.label?.split(' ').orEmpty()
    val isCalendarPickerOption = "kit-calendar-trigger" in classes &&
        "calendar-month-day" !in classes &&
        ("calendar-picker-months" in parentClasses || "calendar-picker-years" in parentClasses)
    val isCalendarTriggerSelected = "kit-calendar-trigger" in classes &&
        "kit-calendar-arrow" !in classes &&
        "calendar-month-day" !in classes &&
        "selected-face" in classes &&
        record.flag(PropId.CHECKED)
    val isMaterialCalendarDay = isMaterial && "calendar-month-day" in classes
    val isMaterialCalendarSelected = isMaterialCalendarDay &&
        ("calendar-selected" in classes || record.flag(PropId.CHECKED))
    val isMaterialCalendarInRange = isMaterialCalendarDay &&
        !isMaterialCalendarSelected &&
        "calendar-in-range" in classes
    val isMaterialCalendarToday = isMaterialCalendarDay &&
        !isMaterialCalendarSelected &&
        "calendar-today" in classes
    val isMaterialCalendarCard = isMaterial && "kit-calendar" in classes && "kit-dp-cal" !in classes
    val isMaterialDatePreset = isMaterial && "kit-dp-preset" in classes
    val isMaterialTimeSegments = isMaterial && record.kind == NodeKind.STACK && "time-segments" in classes
    val isMaterialTimeSegment = isMaterial && "time-segment" in classes
    val isMaterialTimePeriod = isMaterialTimeSegment && "time-period-segment" in classes
    val isMaterialTimeHour = isMaterialTimeSegment && !isMaterialTimePeriod &&
        record.props[PropId.VALUE]?.label == "hour"
    val joinedShape = joinedButtonShape(classes, appearance.radius ?: 6f, isMaterial)
    val shape = when {
        isMaterialCalendarDay -> CircleShape
        isCalendarTriggerSelected -> RoundedCornerShape(if (isMaterial) 20.dp else 6.dp)
        isCalendarPickerOption -> RoundedCornerShape(if (isMaterial) 20.dp else 6.dp)
        isMaterialCalendarCard -> RoundedCornerShape(16.dp)
        isMaterialTimeSegment -> RoundedCornerShape(8.dp)
        isMaterialDatePreset -> RoundedCornerShape(20.dp)
        insideMenuPopup && styledButton -> RoundedCornerShape(if (isMaterial) 12.dp else 6.dp)
        isMaterial && "kit-tabs-tool-btn" in classes -> RoundedCornerShape(20.dp)
        joinedShape != null -> joinedShape
        !isMaterial || preserveExplicitRadius -> appearance.shape
        isInputWrapperStack -> RoundedCornerShape(4.dp)
        styledButton && hasVisibleButtonText && hasVisibleSurface && !isCompactPaletteControl -> RoundedCornerShape(20.dp)
        keepPalette -> appearance.shape
        isPopupSurface -> RoundedCornerShape(12.dp)
        record.kind == NodeKind.STACK && hasVisibleSurface && !isButtonWithContentStack ->
            RoundedCornerShape(12.dp)
        else -> appearance.shape
    }
    val resolvedBackground: Color? = when {
        isMaterialAlertAction || isMaterialAlertCross || isMaterialAlertContainer -> Color.Transparent
        isMaterialCalendarSelected -> MaterialTheme.colorScheme.primary
        isMaterialCalendarInRange -> MaterialTheme.colorScheme.secondaryContainer
        isMaterialCalendarDay -> Color.Transparent
        isCalendarTriggerSelected -> when {
            isMaterial && isCalendarPickerOption -> MaterialTheme.colorScheme.primary
            isMaterial -> MaterialTheme.colorScheme.secondaryContainer
            isCalendarPickerOption -> if (dark) Color(0xFFFAFAFA) else Color(0xFF171717)
            else -> if (dark) Color(0xFF222222) else Color(0xFFF5F5F5)
        }
        isMaterialCalendarCard -> if (dark) MaterialTheme.colorScheme.surfaceContainerHigh else MaterialTheme.colorScheme.surfaceContainerLow
        isMaterialTimeSegments -> Color.Transparent
        isMaterialTimePeriod -> MaterialTheme.colorScheme.tertiaryContainer
        isMaterialTimeHour -> MaterialTheme.colorScheme.primaryContainer
        isMaterialTimeSegment -> MaterialTheme.colorScheme.surfaceContainerHighest
        insideMenuPopup && styledButton -> when {
            record.flag(PropId.CHECKED) && isMaterial -> MaterialTheme.colorScheme.secondaryContainer
            "kit-combo-highlight" in classes && isMaterial -> MaterialTheme.colorScheme.surfaceContainerHighest.copy(alpha = 0.65f)
            record.flag(PropId.CHECKED) || "kit-combo-highlight" in classes -> MaterialTheme.colorScheme.surfaceContainerHighest
            else -> Color.Transparent
        }
        insideMenuPopup && record.kind == NodeKind.STACK && !isButtonWithContentStack -> Color.Transparent
        !isMaterial -> appearance.background
        isMaterial && "kit-tabs-tool-btn" in classes && record.props[PropId.ID]?.label == "tabs-dynamic-add" ->
            MaterialTheme.colorScheme.secondaryContainer
        isMaterial && "kit-tabs-tool-btn" in classes && record.props[PropId.ID]?.label == "tabs-dynamic-remove" ->
            MaterialTheme.colorScheme.surface
        styledButton && isPrimaryStyledButton && !isCompactPaletteControl -> MaterialTheme.colorScheme.primary
        styledButton && isSecondaryStyledButton && !isCompactPaletteControl -> MaterialTheme.colorScheme.secondaryContainer
        "att-remove" in classes -> if (dark) Color(0xFF3A3842) else Color.White
        keepPalette -> appearance.background
        styledButton && isDangerStyledButton && appearance.border == null ->
            MaterialTheme.colorScheme.errorContainer
        styledButton && appearance.background != null && appearance.background.alpha > 0f &&
            appearance.background.isNeutral() ->
            if (record.flag(PropId.CHECKED)) MaterialTheme.colorScheme.secondaryContainer
            else MaterialTheme.colorScheme.surfaceContainerLow
        record.kind == NodeKind.STACK && !isButtonWithContentStack &&
            "att-layer" !in classes && "att-upload" !in classes && "att-failure" !in classes &&
            appearance.background != null && appearance.background.alpha > 0f &&
            appearance.background.isNeutral() -> when {
                "explorer-shell" in classes || "gallery-shell" in classes || "explorer-detail-body" in classes ->
                    if (dark) MaterialTheme.colorScheme.surface else MaterialTheme.colorScheme.surfaceDim
                "explorer-detail-sample" in classes || "explorer-card" in classes || "gallery-card" in classes ||
                    "gallery-control-sample" in classes ->
                    MaterialTheme.colorScheme.surfaceContainerLow
                "bubble-muted" in classes || "msg-custom-surface" in classes ->
                    if (dark) MaterialTheme.colorScheme.surfaceContainerHighest else MaterialTheme.colorScheme.surfaceContainer
                "kit-tabs-frame" in classes || "kit-tabs-row-wrap" in classes ||
                    "kit-tabs-underline-wrap" in classes || "kit-tabs-segmented-track" in classes ||
                    "kit-tabs-dynamic-col" in classes ->
                    Color.Transparent
                "kit-tabs-standard-bar" in classes ||
                    "kit-tabs-folder-box" in classes || "kit-tabs-folder-body" in classes ->
                    MaterialTheme.colorScheme.surface
                "kit-tabs-folder-bar" in classes ->
                    MaterialTheme.colorScheme.surfaceContainerHigh
                "att-frame" in classes ->
                    if (dark) Color(0xFF16151B) else MaterialTheme.colorScheme.surfaceContainerHighest
                "att-bar" in classes ->
                    MaterialTheme.colorScheme.primary
                "att-custom" in classes ->
                    if (dark) Color(0xFF34323D) else Color(0xFFFAF9FB)
                "att-file" in classes || "att-preview" in classes ->
                    if (dark) MaterialTheme.colorScheme.surfaceContainerHigh else MaterialTheme.colorScheme.surface
                "att-subtle" in classes ->
                    if (dark) MaterialTheme.colorScheme.surfaceContainerHighest else MaterialTheme.colorScheme.surfaceContainerLow
                "example-frame" in classes || "kit-alert-frame" in classes ||
                    "ms-chat-card" in classes || "ms-preview-box" in classes ||
                    "explorer-chart-case" in classes || "gallery-preview" in classes ||
                    appearance.border != null ->
                    if (dark) MaterialTheme.colorScheme.surfaceContainerHigh else MaterialTheme.colorScheme.surfaceContainerHighest
                else -> MaterialTheme.colorScheme.surfaceContainerLow
            }
        else -> appearance.background
    }
    val resolvedBorderSpec: BorderSpec? = when {
        isMaterialAlertAction || isMaterialAlertCross || isMaterialAlertContainer -> null
        isMaterialCalendarToday -> BorderSpec(
            color = if (!enabled || "calendar-disabled" in classes) {
                MaterialTheme.colorScheme.primary.copy(alpha = 0.38f)
            } else {
                MaterialTheme.colorScheme.primary
            },
            top = 1f,
            bottom = 1f,
            left = 1f,
            right = 1f,
            dashed = false,
        )
        isMaterialCalendarDay -> null
        isMaterialTimeSegments -> null
        isMaterialTimePeriod -> BorderSpec(
            color = MaterialTheme.colorScheme.outline,
            top = 1f,
            bottom = 1f,
            left = 1f,
            right = 1f,
            dashed = false,
        )
        isMaterialTimeSegment -> null
        else -> BorderSpec.fromAppearance(appearance)?.let { spec ->
            if (insideMenuPopup && (styledButton || (record.kind == NodeKind.STACK && "menu-separator" !in classes && "kit-combo-search-bar" !in classes && "kit-combo-footer" !in classes))) null
            else if (!isMaterial) spec
            else if ("kit-tabs-frame" in classes || "kit-tabs-standard-bar" in classes ||
                "kit-tabs-segmented-track" in classes || "kit-tabs-folder-bar" in classes ||
                "kit-tabs-row-wrap" in classes || "kit-tabs-underline-wrap" in classes) null
            else if ("kit-tabs-tool-btn" in classes && record.props[PropId.ID]?.label == "tabs-dynamic-add") null
            else if ("kit-tabs-tool-btn" in classes && record.props[PropId.ID]?.label == "tabs-dynamic-remove")
                spec.copy(color = MaterialTheme.colorScheme.outline)
            else if (styledButton && (isPrimaryStyledButton || isSecondaryStyledButton) && !isCompactPaletteControl) null
            else if ("att-remove" in classes)
                spec.copy(color = if (dark) Color(0xFF6B6675) else MaterialTheme.colorScheme.outlineVariant)
            else if (keepPalette) spec
            else if (spec.color.isNeutral()) spec.copy(color = MaterialTheme.colorScheme.outlineVariant)
            else spec
        }
    }
    val resolvedButtonForeground: Color? = when {
        isMaterialCalendarSelected -> MaterialTheme.colorScheme.onPrimary
        isMaterialCalendarInRange -> MaterialTheme.colorScheme.onSecondaryContainer
        isMaterialCalendarDay && (!enabled || "calendar-disabled" in classes) ->
            MaterialTheme.colorScheme.onSurface.copy(alpha = 0.38f)
        isMaterialCalendarToday -> MaterialTheme.colorScheme.primary
        isMaterialCalendarDay -> MaterialTheme.colorScheme.onSurface
        isCalendarTriggerSelected -> when {
            isMaterial && isCalendarPickerOption -> MaterialTheme.colorScheme.onPrimary
            isMaterial -> MaterialTheme.colorScheme.onSecondaryContainer
            isCalendarPickerOption -> if (dark) Color(0xFF171717) else Color(0xFFFAFAFA)
            else -> if (dark) Color(0xFFFAFAFA) else Color(0xFF171717)
        }
        isMaterial && "kit-calendar-trigger" in classes ->
            if (!enabled) MaterialTheme.colorScheme.onSurface.copy(alpha = 0.38f)
            else MaterialTheme.colorScheme.onSurface
        isMaterialTimePeriod -> MaterialTheme.colorScheme.onTertiaryContainer
        isMaterialTimeHour -> MaterialTheme.colorScheme.onPrimaryContainer
        isMaterialTimeSegment -> MaterialTheme.colorScheme.onSurface
        isMaterialDatePreset -> MaterialTheme.colorScheme.primary
        insideMenuPopup && styledButton -> when {
            !enabled -> MaterialTheme.colorScheme.onSurface.copy(alpha = 0.38f)
            isDangerStyledButton -> MaterialTheme.colorScheme.error
            record.flag(PropId.CHECKED) && isMaterial -> MaterialTheme.colorScheme.onSecondaryContainer
            else -> MaterialTheme.colorScheme.onSurface
        }
        !isMaterial -> appearance.foreground
        styledButton && isPrimaryStyledButton && !isCompactPaletteControl -> MaterialTheme.colorScheme.onPrimary
        styledButton && isSecondaryStyledButton && !isCompactPaletteControl -> MaterialTheme.colorScheme.onSecondaryContainer
        keepPalette -> appearance.foreground
        styledButton && isDangerStyledButton && appearance.border == null ->
            MaterialTheme.colorScheme.onErrorContainer
        styledButton && appearance.foreground != null && appearance.foreground.isNeutral() ->
            if (record.flag(PropId.CHECKED)) MaterialTheme.colorScheme.onSecondaryContainer
            else MaterialTheme.colorScheme.onSurface
        else -> appearance.foreground
    }
    val hidePickerTabsChrome = isMaterial && LocalInsidePickerDialog.current && "picker-tabs" in classes
    val isStandaloneSearchNode = record.kind == NodeKind.SEARCH_INPUT &&
        "kit-combo-search" !in classes &&
        "select-search-input" !in classes
    if (!isModal && !isTextLinkButton && !hidePickerTabsChrome && !isStandaloneSearchNode) {
        if (appearance.pressShadow || "notification-card" in classes) {
            m = m.shadow(if ("notification-card" in classes) 8.dp else 2.dp, shape)
        }
        val shouldClipShape = appearance.clipOverflow ||
            (record.kind == NodeKind.IMAGE && (appearance.radius != null || appearance.cornerRadii != null || appearance.radiusTop != null)) ||
            (record.kind == NodeKind.TEXT && ("avatar" in classes || "avatar-fallback" in classes || appearance.radius != null || appearance.cornerRadii != null))
        if (shouldClipShape) {
            m = m.clip(shape)
        }
        resolvedBackground?.let { color -> m = m.background(color, shape) }
        resolvedBorderSpec?.let { borderSpec ->
            m = m.eweBorder(borderSpec, shape)
        }
    }
    m = when (record.kind) {
        NodeKind.INSET_LIST -> m.fillMaxWidth()
        NodeKind.SEGMENTED_CONTROL -> m.selectableGroup()
        NodeKind.CHECKLIST_ROW -> m.fillMaxWidth().padding(vertical = 4.dp)
        else -> m
    }
    val hasAbsoluteOverlays = record.kind == NodeKind.STACK &&
        !isButtonWithContentStack &&
        !isPopupSurface &&
        stackChildNodes.any { forwardedChildLayout(it, store, style, dark, narrow).position in ABSOLUTE_POSITIONS }
    if (isMaterialAlertFooter) {
        m = m.padding(top = 24.dp)
    } else if (appearance.paddingInsets.isNonZero && !styledButton && !isModal && !hasAbsoluteOverlays &&
        !isMaterialAlertContainer && !isMaterialAlertAction && !isMaterialAlertCross &&
        record.kind != NodeKind.TEXT_INPUT && record.kind != NodeKind.TEXTAREA &&
        !isStandaloneSearchNode && !hidePickerTabsChrome &&
        !(isMaterial && ("kit-tabs-frame" in classes || "kit-tabs-segmented-track" in classes ||
            "kit-tabs-standard-bar" in classes || "kit-tabs-folder-bar" in classes))
    ) {
        m = m.padding(appearance.paddingInsets.toPaddingValues())
    }
    bindings.forEach { m = m.then(it.modifier(record)) }
    val content: @Composable () -> Unit = {
        val web = record.webView
        val children: @Composable () -> Unit = {
            record.children.forEach { child ->
                key(store.record(child)?.renderIdentity ?: child) {
                    RenderNode(store, bridge, child, style)
                }
            }
        }
        val rawGap = ((record.props[PropId.SPACING] as? Property.Length)?.number ?: appearance.gap ?: 0f)
            .coerceAtLeast(0f)
        val gap = (if (rawGap == 0f && "accordion-end" in classes) 8f else rawGap).dp
        val spacing = Arrangement.spacedBy(gap)
        val horizontalArrangement: Arrangement.Horizontal = when (appearance.justifyContent) {
            "center" -> Arrangement.spacedBy(gap, Alignment.CenterHorizontally)
            "end" -> Arrangement.spacedBy(gap, Alignment.End)
            "space-between" -> Arrangement.SpaceBetween
            "space-around" -> Arrangement.SpaceAround
            "space-evenly" -> Arrangement.SpaceEvenly
            else -> spacing
        }
        val verticalArrangement: Arrangement.Vertical = when (appearance.justifyContent) {
            "center" -> Arrangement.spacedBy(gap, Alignment.CenterVertically)
            "end" -> Arrangement.spacedBy(gap, Alignment.Bottom)
            "space-between" -> Arrangement.SpaceBetween
            "space-around" -> Arrangement.SpaceAround
            "space-evenly" -> Arrangement.SpaceEvenly
            else -> spacing
        }
        if (web != null) style.webView(web, m)
        else
            when (record.kind) {
                NodeKind.DRAWING_SURFACE -> {
                    val drawing = record.props[PropId.DRAWING] as? Property.Drawing
                    if (drawing != null && "color-sheet-wheel" in classes) {
                        ColorWheelCanvas(
                            drawing = drawing.spec,
                            valueText = record.props[PropId.VALUE]?.label,
                            contentDescription = label,
                            modifier = m,
                            onSelect = { payload -> bridge.send(EventId.CHANGE, record.id, payload) },
                        )
                    } else if (drawing != null) {
                        val readings = remember(record.id, store.nodes.size) {
                            collectChartReadings(store, record)
                        }
                        DrawingCanvas(
                            drawing = drawing.spec,
                            contentDescription = label,
                            modifier = m,
                            overrideColor = appearance.drawingColor,
                            appearance = appearance,
                            classes = classes.toSet(),
                            readings = readings,
                            dark = dark,
                        )
                    } else {
                        EweDrawingSurface(
                            record.props[PropId.ID]?.label ?: record.id.toString(),
                            { requireNotNull(style.graphics) { "This screen has no graphics provider" }.invoke() },
                            { store.onError?.invoke("Graphics", it.message ?: it.toString()) },
                            contentDescription = label,
                            modifier = m,
                        )
                    }
                }
                NodeKind.STACK, NodeKind.SEGMENTED_CONTROL, NodeKind.CHECKLIST_ROW -> {
                    val stackContentColor = appearance.foreground ?: LocalContentColor.current
                    val baseStackTextStyle = appearance.font ?: LocalTextStyle.current
                    val stackTextStyle = if (appearance.font != null || appearance.fontSize != null ||
                        appearance.lineHeight != null || appearance.fontWeight != null
                    ) {
                        baseStackTextStyle.copy(
                            fontSize = appearance.fontSize?.sp ?: baseStackTextStyle.fontSize,
                            lineHeight = appearance.lineHeight?.sp ?: baseStackTextStyle.lineHeight,
                            fontWeight = appearance.fontWeight ?: baseStackTextStyle.fontWeight,
                        )
                    } else {
                        baseStackTextStyle
                    }
                    CompositionLocalProvider(
                        LocalContentColor provides stackContentColor,
                        LocalTextStyle provides stackTextStyle,
                    ) {
                        val align = record.props[PropId.ALIGN]?.label
                        val nodes = record.children.mapNotNull(store::record)
                        val isProgressRing = record.kind == NodeKind.STACK && "progress-ring" in classes
                        val isSeparator = record.kind == NodeKind.STACK && "separator" in classes
                        val isHighlightedInline = record.kind == NodeKind.STACK && "label-highlighted" in classes &&
                            nodes.isNotEmpty() && nodes.all { it.kind == NodeKind.TEXT }
                        val isBadgeStack = record.kind == NodeKind.STACK && "badge" in classes && nodes.size >= 2 &&
                            nodes.last().props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty().any {
                                it == "badge-count" || it == "badge-dot" || it == "badge-icon"
                            }
                        val isCarouselViewport = record.kind == NodeKind.STACK && "carousel-viewport" in classes
                        val isButtonWithContent = record.props[PropId.UTILITY_CLASSES]?.label
                            ?.split(' ')?.contains("button-with-content") == true
                        val buttonTrigger = if (isButtonWithContent) {
                            nodes.firstOrNull { child ->
                                (child.kind == NodeKind.BUTTON || child.kind == NodeKind.CANCEL_BUTTON) &&
                                    child.props[PropId.UTILITY_CLASSES]?.label
                                        ?.split(' ')?.contains("button-with-content-trigger") == true
                            } ?: nodes.firstOrNull { it.kind == NodeKind.BUTTON || it.kind == NodeKind.CANCEL_BUTTON }
                        } else null
                        val title = nodes.firstOrNull { it.kind == NodeKind.NAVIGATION_TITLE }
                        val isFloatingNotification = record.kind == NodeKind.STACK &&
                            isFloatingNotificationContainer(classes, appearance.position)
                        if (isFloatingNotification) {
                            if (record.children.isEmpty()) return@CompositionLocalProvider
                            val siblingModalActive = parent?.children?.any { siblingId ->
                                store.record(siblingId)?.kind == NodeKind.MODAL
                            } == true
                            if (siblingModalActive) return@CompositionLocalProvider
                            val isBottomToast = classes.any { it.startsWith("toast-bottom-") }
                            val hasCardChildren = nodes.any { child ->
                                val childClasses = child.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
                                "notification-card" in childClasses || "toast-card" in childClasses
                            }
                            val config = LocalFloatingNotificationConfig.current
                            val autoDismissMs = parseToastAutoDismissMs(classes, config.autoDismissMs)
                            val contentSignature = buildString {
                                append(record.id)
                                append('|')
                                append(record.text.orEmpty())
                                for (child in nodes) {
                                    append('|')
                                    append(child.id)
                                    append(':')
                                    append(child.text.orEmpty())
                                }
                            }
                            var dismissed by remember(contentSignature) { mutableStateOf(false) }
                            if (!hasCardChildren && autoDismissMs > 0L) {
                                LaunchedEffect(contentSignature, autoDismissMs) {
                                    kotlinx.coroutines.delay(autoDismissMs)
                                    dismissed = true
                                }
                            }
                            val notificationLayers = LocalNotificationLayers.current
                            if (!dismissed && notificationLayers != null) {
                                val context = currentCompositionLocalContext
                                val latest by rememberUpdatedState<@Composable () -> Unit> {
                                    CompositionLocalProvider(context) {
                                        val alignment = if (isBottomToast) Alignment.BottomCenter else Alignment.TopCenter
                                        val edgePad = if (isBottomToast) {
                                            Modifier.padding(bottom = config.bottomPaddingDp.dp)
                                        } else {
                                            Modifier.padding(top = config.topPaddingDp.dp)
                                        }
                                        Box(
                                            modifier = Modifier.fillMaxSize(),
                                            contentAlignment = alignment,
                                        ) {
                                            Column(
                                                modifier = edgePad
                                                    .wrapContentSize()
                                                    .testTag("ewe-notification-overlay")
                                                    .semantics { testTagsAsResourceId = true },
                                                verticalArrangement = Arrangement.spacedBy(8.dp),
                                                horizontalAlignment = Alignment.CenterHorizontally,
                                            ) {
                                                val notificationIdMod = name?.let {
                                                    Modifier
                                                        .testTag(it)
                                                        .semantics { testTagsAsResourceId = true }
                                                } ?: Modifier
                                                if (hasCardChildren) {
                                                    Column(
                                                        modifier = notificationIdMod
                                                            .padding(horizontal = config.horizontalMarginDp.dp)
                                                            .widthIn(max = config.maxWidthDp.dp),
                                                        verticalArrangement = Arrangement.spacedBy(8.dp),
                                                        horizontalAlignment = Alignment.CenterHorizontally,
                                                    ) {
                                                        NamedForm(record) { children() }
                                                    }
                                                } else {
                                                    Box(modifier = notificationIdMod) {
                                                        Surface(
                                                            modifier = Modifier
                                                                .padding(horizontal = config.horizontalMarginDp.dp)
                                                                .widthIn(max = config.maxWidthDp.dp)
                                                                .testTag("ewe-notification-card")
                                                                .semantics { testTagsAsResourceId = true },
                                                            shape = RoundedCornerShape(12.dp),
                                                            color = MaterialTheme.colorScheme.surfaceContainerHigh,
                                                            contentColor = MaterialTheme.colorScheme.onSurface,
                                                            tonalElevation = 6.dp,
                                                            shadowElevation = 6.dp,
                                                            border = BorderStroke(
                                                                1.dp,
                                                                MaterialTheme.colorScheme.outlineVariant,
                                                            ),
                                                        ) {
                                                            Row(
                                                                modifier = Modifier.padding(
                                                                    start = 16.dp,
                                                                    top = 12.dp,
                                                                    bottom = 12.dp,
                                                                    end = 8.dp,
                                                                ),
                                                                verticalAlignment = Alignment.CenterVertically,
                                                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                                                            ) {
                                                                Box(modifier = Modifier.weight(1f, fill = false)) {
                                                                    NamedForm(record) { children() }
                                                                }
                                                                IconButton(
                                                                    onClick = { dismissed = true },
                                                                    modifier = Modifier
                                                                        .size(32.dp)
                                                                        .testTag("ewe-notification-dismiss")
                                                                        .semantics {
                                                                            testTagsAsResourceId = true
                                                                            contentDescription = "Dismiss notification"
                                                                        },
                                                                ) {
                                                                    Text(
                                                                        text = "×",
                                                                        style = MaterialTheme.typography.titleMedium,
                                                                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                                                                    )
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                val entry = remember { @Composable { latest() } }
                                DisposableEffect(notificationLayers, entry) {
                                    notificationLayers.add(entry)
                                    onDispose { notificationLayers.remove(entry) }
                                }
                            }
                        } else if (isProgressRing) {
                            ProgressRingView(record, appearance, m, children)
                        } else if (isSeparator) {
                            SeparatorView(
                                record = record,
                                classes = classes,
                                appearance = appearance,
                                isMaterial = isMaterial,
                                dark = dark,
                                modifier = m,
                                hasLabel = record.children.isNotEmpty(),
                                children = children,
                            )
                        } else if (isHighlightedInline) {
                            val defaultColor = appearance.foreground ?: LocalContentColor.current
                            val annotated = buildAnnotatedString {
                                nodes.forEach { spanNode ->
                                    val spanClasses = spanNode.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
                                    val spanApp = NodeAppearance(spanNode, style, dark, narrow)
                                    val isStrong = "label-strong" in spanClasses
                                    val spanStyle = SpanStyle(
                                        color = spanApp.foreground ?: defaultColor,
                                        background = spanApp.background?.takeIf { it.alpha > 0f } ?: Color.Unspecified,
                                        fontWeight = spanApp.fontWeight ?: if (isStrong) FontWeight.SemiBold else null,
                                        fontFamily = spanApp.fontFamily,
                                        textDecoration = if (spanApp.underline == true) TextDecoration.Underline else null,
                                    )
                                    withStyle(spanStyle) {
                                        append(spanNode.text.orEmpty())
                                    }
                                }
                            }
                            Text(
                                text = annotated,
                                modifier = m,
                                style = appearance.font ?: MaterialTheme.typography.bodyMedium,
                                fontSize = appearance.fontSize?.sp ?: androidx.compose.ui.unit.TextUnit.Unspecified,
                                lineHeight = appearance.lineHeight?.sp ?: androidx.compose.ui.unit.TextUnit.Unspecified,
                            )
                        } else if (isBadgeStack) {
                            val badgeTarget = nodes.first()
                            val badgeIndicator = nodes.last()
                            BadgeContainerView(
                                target = badgeTarget,
                                indicator = badgeIndicator,
                                style = style,
                                dark = dark,
                                narrow = narrow,
                                modifier = m,
                                renderNode = { childId, childMod ->
                                    key(store.record(childId)?.renderIdentity ?: childId) {
                                        RenderNode(store, bridge, childId, style, childMod)
                                    }
                                },
                            )
                        } else if (isCarouselViewport) {
                            CarouselViewportView(
                                record = record,
                                store = store,
                                bridge = bridge,
                                classes = classes,
                                nodes = nodes,
                                shape = shape,
                                modifier = m,
                                renderNode = { childId, childMod ->
                                    key(store.record(childId)?.renderIdentity ?: childId) {
                                        RenderNode(store, bridge, childId, style, childMod)
                                    }
                                },
                            )
                        } else if (buttonTrigger != null) {
                            val androidContext = LocalContext.current
                            val faceNodes = nodes.filter { it !== buttonTrigger }
                            val triggerClasses = buttonTrigger.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
                            val triggerAppearance = NodeAppearance(buttonTrigger, style, dark, narrow)
                            val triggerJoinedShape = joinedButtonShape(triggerClasses, triggerAppearance.radius ?: 6f, isMaterial)
                            val triggerShape = if (insideMenuPopup) {
                                RoundedCornerShape(if (isMaterial) 12.dp else 6.dp)
                            } else {
                                triggerJoinedShape ?: triggerAppearance.shape
                            }
                            val triggerEnabled = buttonTrigger.flag(PropId.ENABLED, true) && enabled
                            val triggerLabel = buttonTrigger.props[PropId.A11Y_LABEL]?.label
                                ?: buttonTrigger.text.orEmpty()
                            val triggerName = buttonTrigger.props[PropId.ID]?.label
                            val onTriggerTap: () -> Unit = {
                                val value = buttonTrigger.props[PropId.VALUE]?.label.orEmpty()
                                val onAccepted: (() -> Unit)? = if ("clipboard-copy-value" in triggerClasses) {
                                    { writeAndroidClipboard(androidContext, value) }
                                } else null
                                bridge.send(
                                    EventId.TAP,
                                    buttonTrigger.id,
                                    value,
                                    onAccepted = onAccepted,
                                )
                            }
                            val triggerHasFaceText = faceNodes.any { face ->
                                face.kind == NodeKind.TEXT || face.children.any { cid ->
                                    store.record(cid)?.kind == NodeKind.TEXT
                                }
                            }
                            var boxModifier = m
                                .sizeProp(buttonTrigger.props[PropId.WIDTH], true)
                                .let { mod ->
                                    val heightProp = buttonTrigger.props[PropId.HEIGHT]
                                    if (heightProp != null && triggerHasFaceText) {
                                        val hDp = lengthToDp(heightProp as? Property.Length)
                                        if (hDp != null) mod.heightIn(min = hDp) else mod.sizeProp(heightProp, false)
                                    } else {
                                        mod.sizeProp(heightProp, false)
                                    }
                                }
                            if (buttonTrigger.props[PropId.WIDTH] == null) {
                                if (triggerAppearance.fillWidth) boxModifier = boxModifier.fillMaxWidth()
                                triggerAppearance.width?.let { wStr ->
                                    EweTheme.length(wStr)?.let { w ->
                                        boxModifier = when {
                                            narrow && w > 300f && !insideHorizontalScroll ->
                                                boxModifier.fillMaxWidth().widthIn(max = w.dp)
                                            triggerHasFaceText && w < 200f ->
                                                boxModifier.widthIn(min = w.dp)
                                            else ->
                                                boxModifier.width(w.dp)
                                        }
                                    } ?: EweTheme.fraction(wStr)?.let { boxModifier = boxModifier.fillMaxWidth(it) }
                                }
                            }
                            if (buttonTrigger.props[PropId.HEIGHT] == null) {
                                triggerAppearance.height?.let { hStr ->
                                    EweTheme.length(hStr)?.let { h ->
                                        boxModifier = if (triggerHasFaceText) {
                                            boxModifier.heightIn(min = h.dp)
                                        } else {
                                            boxModifier.height(h.dp)
                                        }
                                    } ?: EweTheme.fraction(hStr)?.let { boxModifier = boxModifier.fillMaxHeight(it) }
                                }
                            }
                            triggerAppearance.minWidth?.let {
                                if (it > 0f && !(narrow && it > 300f && !insideHorizontalScroll)) {
                                    boxModifier = boxModifier.widthIn(min = it.dp)
                                }
                            }
                            triggerAppearance.minHeight?.let { if (it > 0f) boxModifier = boxModifier.heightIn(min = it.dp) }
                            triggerAppearance.opacity?.let { boxModifier = boxModifier.alpha(it) }
                            val combinedTriggerClasses = triggerClasses + classes
                            val isSplitTrigger = "split-trigger" in combinedTriggerClasses
                            val isTriggerPrimary = combinedTriggerClasses.any {
                                it.contains("primary", ignoreCase = true) && !it.contains("outline", ignoreCase = true)
                            }
                            val isTriggerSecondary = combinedTriggerClasses.any {
                                it.contains("secondary", ignoreCase = true) && !it.contains("outline", ignoreCase = true)
                            } || ("button-demo-default" in combinedTriggerClasses && isSplitTrigger)
                            val isTriggerDanger = combinedTriggerClasses.any { it.contains("danger", ignoreCase = true) }
                            val keepTriggerPalette = triggerAppearance.keepButtonPalette ||
                                "keep-button-palette" in combinedTriggerClasses ||
                                combinedTriggerClasses.any { it.startsWith("color-fill-") }
                            if (isSplitTrigger && isMaterial) {
                                boxModifier = boxModifier.defaultMinSize(minWidth = 40.dp, minHeight = 38.dp)
                            }
                            if (insideMenuPopup) {
                                boxModifier = boxModifier.fillMaxWidth().defaultMinSize(minHeight = if (isMaterial) 46.dp else 34.dp)
                            }
                            val resolvedTriggerBg: Color? = when {
                                insideMenuPopup -> if (buttonTrigger.flag(PropId.CHECKED)) {
                                    if (isMaterial) MaterialTheme.colorScheme.secondaryContainer
                                    else MaterialTheme.colorScheme.surfaceContainerHighest
                                } else Color.Transparent
                                !isMaterial -> triggerAppearance.background
                                isTriggerPrimary -> MaterialTheme.colorScheme.primary
                                isTriggerSecondary -> MaterialTheme.colorScheme.secondaryContainer
                                keepTriggerPalette -> triggerAppearance.background
                                isTriggerDanger && triggerAppearance.border == null -> MaterialTheme.colorScheme.errorContainer
                                triggerAppearance.background != null && triggerAppearance.background.alpha > 0f &&
                                    triggerAppearance.background.isNeutral() -> MaterialTheme.colorScheme.surfaceContainerLow
                                else -> triggerAppearance.background
                            }
                            val resolvedTriggerBorder = BorderSpec.fromAppearance(triggerAppearance)?.let { spec ->
                                if (insideMenuPopup) null
                                else if (!isMaterial) spec
                                else if (isTriggerPrimary || isTriggerSecondary) null
                                else if (keepTriggerPalette) spec
                                else if (spec.color.isNeutral()) spec.copy(color = MaterialTheme.colorScheme.outlineVariant)
                                else spec
                            }
                            if (triggerAppearance.pressShadow) boxModifier = boxModifier.shadow(2.dp, triggerShape)
                            resolvedTriggerBg?.let { bg -> boxModifier = boxModifier.background(bg, triggerShape) }
                            resolvedTriggerBorder?.let { spec ->
                                boxModifier = boxModifier.eweBorder(spec, triggerShape)
                            }
                            fun hasDescendantId(node: NodeRecord, targetId: String): Boolean {
                                if (node.props[PropId.ID]?.label == targetId) return true
                                return node.children.any { cid ->
                                    store.record(cid)?.let { hasDescendantId(it, targetId) } == true
                                }
                            }
                            val hasRichCheckChild = triggerName != null && hasDescendantId(record, "$triggerName-check")
                            val isMenuCheckbox = "menu-checkbox" in combinedTriggerClasses ||
                                "kit-menu-checkable" in combinedTriggerClasses ||
                                triggerAppearance.menuCheckedSymbol != null ||
                                hasRichCheckChild
                            val isCheckedFlag = buttonTrigger.flag(PropId.CHECKED) || hasRichCheckChild
                            val hasCheckedProp = buttonTrigger.props.containsKey(PropId.CHECKED) || hasRichCheckChild
                            val triggerRole = if (isMenuCheckbox) Role.Checkbox else Role.Button
                            if (triggerName != null) {
                                boxModifier = boxModifier.testTag(triggerName).semantics { testTagsAsResourceId = true }
                            }
                            val isTriggerDismiss = "kit-dismiss" in triggerClasses ||
                                "kit-dismiss" in classes ||
                                triggerAppearance.buttonSymbol == "×"
                            val triggerClipShape = if (isTriggerDismiss) CircleShape else triggerShape
                            boxModifier = boxModifier
                                .clip(triggerClipShape)
                                .clickable(enabled = triggerEnabled, role = triggerRole, onClick = onTriggerTap)
                                .semantics(mergeDescendants = true) {
                                    if (triggerLabel.isNotBlank()) contentDescription = triggerLabel
                                    role = triggerRole
                                    if (!triggerEnabled) disabled()
                                    if (isMenuCheckbox || (insideMenuPopup && hasCheckedProp)) {
                                        role = Role.Checkbox
                                        toggleableState = if (isCheckedFlag) ToggleableState.On else ToggleableState.Off
                                    } else if (hasCheckedProp) {
                                        selected = isCheckedFlag
                                    }
                                }
                            if (triggerAppearance.paddingInsets.isNonZero) {
                                val padValues = if (!triggerHasFaceText) {
                                    PaddingValues(4.dp)
                                } else {
                                    triggerAppearance.paddingInsets.toPaddingValues()
                                }
                                boxModifier = boxModifier.padding(padValues)
                            }
                            val isFixedIconTrigger = "att-remove" in triggerClasses ||
                                "att-retry-image" in triggerClasses ||
                                "att-retry-file" in triggerClasses ||
                                "att-remove" in classes ||
                                "att-retry-image" in classes ||
                                triggerClasses.any {
                                    it.startsWith("kit-calendar-") ||
                                        it.startsWith("calendar-") ||
                                        it.startsWith("kit-carousel-") ||
                                        it.startsWith("carousel-")
                                }
                            val centerFace = "center-face" in classes ||
                                "center-face" in triggerClasses ||
                                !triggerHasFaceText ||
                                triggerAppearance.centered ||
                                triggerAppearance.alignItems == "center" ||
                                (triggerAppearance.width != null && triggerAppearance.height != null) ||
                                isFixedIconTrigger
                            val baseTriggerColor = when {
                                !isMaterial -> triggerAppearance.foreground ?: LocalContentColor.current
                                isTriggerPrimary -> MaterialTheme.colorScheme.onPrimary
                                isTriggerSecondary -> MaterialTheme.colorScheme.onSecondaryContainer
                                keepTriggerPalette -> triggerAppearance.foreground ?: LocalContentColor.current
                                isTriggerDanger && triggerAppearance.border == null -> MaterialTheme.colorScheme.onErrorContainer
                                else -> triggerAppearance.foreground ?: LocalContentColor.current
                            }
                            val triggerContentColor = if (!triggerEnabled && "kit-calendar-arrow" in combinedTriggerClasses) {
                                baseTriggerColor.copy(alpha = 0.38f)
                            } else {
                                baseTriggerColor
                            }
                            val exactTriggerTouch = "kit-number-suffix-btn" in combinedTriggerClasses ||
                                "kit-ig-compact-btn" in combinedTriggerClasses ||
                                "kit-ig-icon-btn" in combinedTriggerClasses
                            val triggerBox: @Composable () -> Unit = {
                                Box(
                                    boxModifier,
                                    contentAlignment = if (centerFace && !insideMenuPopup) Alignment.Center else Alignment.CenterStart,
                                ) {
                                    CompositionLocalProvider(LocalContentColor provides triggerContentColor) {
                                        if (isSplitTrigger) {
                                            val caretIcon = if ("split-expanded" in combinedTriggerClasses) "chevron-up" else "chevron-down"
                                            DefaultEweIcon(caretIcon, Modifier.size(14.dp))
                                        } else if (faceNodes.size == 1) {
                                            val face = faceNodes[0]
                                            key(face.renderIdentity) {
                                                RenderNode(store, bridge, face.id, style)
                                            }
                                        } else {
                                            Column(
                                                verticalArrangement = verticalArrangement,
                                                horizontalAlignment = if (centerFace && !insideMenuPopup) Alignment.CenterHorizontally else Alignment.Start,
                                            ) {
                                                faceNodes.forEach { face ->
                                                    key(face.renderIdentity) {
                                                        RenderNode(store, bridge, face.id, style)
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            if (exactTriggerTouch) {
                                val baseViewConfig = LocalViewConfiguration.current
                                val exactTouchViewConfig = remember(baseViewConfig) {
                                    object : ViewConfiguration by baseViewConfig {
                                        override val minimumTouchTargetSize: DpSize = DpSize.Zero
                                    }
                                }
                                CompositionLocalProvider(LocalViewConfiguration provides exactTouchViewConfig) {
                                    triggerBox()
                                }
                            } else {
                                triggerBox()
                            }
                        } else if (title != null) {
                            val actions = nodes.filter { it.kind == NodeKind.TOOLBAR_BUTTON }
                            Column(m.fillMaxWidth()) {
                                TopAppBar(
                                    title = { RenderNode(store, bridge, title.id, style) },
                                    actions = { actions.forEach { RenderNode(store, bridge, it.id, style) } },
                                    colors = androidx.compose.material3.TopAppBarDefaults.topAppBarColors(
                                        containerColor = Color.Transparent,
                                        scrolledContainerColor = Color.Transparent,
                                    ),
                                )
                                nodes.filter { it !== title && it !in actions }.forEach { child ->
                                    key(child.renderIdentity) {
                                        RenderNode(store, bridge, child.id, style, Modifier.padding(horizontal = 16.dp))
                                    }
                                }
                            }
                        } else if (record.kind == NodeKind.STACK && "tabs" in classes && "tabs-responsive" in classes) {
                            ResponsiveTabsGroup(record, nodes, store, bridge, style, dark, m) { childId ->
                                RenderNode(store, bridge, childId, style)
                            }
                        } else if (record.kind == NodeKind.SEGMENTED_CONTROL && nodes.isNotEmpty() && nodes.all { child ->
                            child.kind == NodeKind.BUTTON || (
                                child.kind == NodeKind.STACK &&
                                    child.props[PropId.UTILITY_CLASSES]?.label
                                        ?.split(' ')?.contains("button-with-content") == true
                                )
                        }) {
                            SegmentedControl(record, nodes, store, bridge, style, dark, m) { childId ->
                                RenderNode(store, bridge, childId, style)
                            }
                        } else if (record.kind == NodeKind.CHECKLIST_ROW) {
                            ChecklistRow(record, nodes, bridge, m) { RenderNode(store, bridge, it.id, style) }
                        } else if (isFloatingPopup) {
                            val anchorId = classes.firstNotNullOfOrNull { cls ->
                                if (cls.startsWith("popup-anchor-")) cls.removePrefix("popup-anchor-") else null
                            }
                            val dismissPopup: () -> Unit = {
                                val target = resolvePopupDismissTarget(record, store, classes, anchorId)
                                target?.let { dismissTarget ->
                                    bridge.send(
                                        EventId.TAP,
                                        dismissTarget.id,
                                        dismissTarget.props[PropId.VALUE]?.label.orEmpty(),
                                    )
                                }
                            }
                            val popupDelayMs = classes
                                .firstNotNullOfOrNull { it.removePrefix("popup-delay-ms-").takeIf { rest -> rest != it }?.toLongOrNull() }
                            if (popupDelayMs != null && popupDelayMs > 0L) {
                                LaunchedEffect(record.id, popupDelayMs) {
                                    kotlinx.coroutines.delay(popupDelayMs)
                                    val queue = ArrayDeque<NodeRecord>()
                                    record.children.mapNotNull(store::record).forEach(queue::addLast)
                                    var loadTrigger: NodeRecord? = null
                                    while (queue.isNotEmpty() && loadTrigger == null) {
                                        val current = queue.removeFirst()
                                        val currentClasses = current.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
                                        if ("popup-load-trigger" in currentClasses) {
                                            loadTrigger = current
                                        } else {
                                            current.children.mapNotNull(store::record).forEach(queue::addLast)
                                        }
                                    }
                                    loadTrigger?.let { trigger ->
                                        val raw = trigger.props[PropId.VALUE]?.label.orEmpty()
                                        bridge.send(EventId.TAP, trigger.id, "loaded:$raw")
                                    }
                                }
                            }
                            val centerContent = "picker-popover" in classes || "kit-dp-popup" in classes
                            val showCloseAffordance = "picker-popover" in classes || "kit-dp-popup" in classes
                            val crossAlign = align ?: appearance.alignItems
                            val popupHorizontalAlignment = when {
                                centerContent -> Alignment.CenterHorizontally
                                crossAlign?.lowercase() == "center" -> Alignment.CenterHorizontally
                                crossAlign?.lowercase() == "end" -> Alignment.End
                                else -> Alignment.Start
                            }
                            val isSubpanel = "kit-menu-subpanel" in classes
                            val siblingMenuRoot = if (isSubpanel) {
                                parent?.children
                                    ?.mapNotNull(store::record)
                                    ?.any { sibling ->
                                        sibling.id != id &&
                                            sibling.props[PropId.UTILITY_CLASSES]?.label
                                                ?.split(' ')?.contains("menu-root") == true
                                    } == true
                            } else {
                                false
                            }
                            val siblingSubpanels = if ("menu-root" in classes) {
                                parent?.children
                                    ?.mapNotNull(store::record)
                                    ?.filter { sibling ->
                                        sibling.id != id &&
                                            sibling.props[PropId.UTILITY_CLASSES]?.label
                                                ?.split(' ')?.contains("kit-menu-subpanel") == true
                                    }
                                    .orEmpty()
                            } else {
                                emptyList()
                            }
                            val isInputGroupAncestor = generateSequence(parent) { node ->
                                store.nodes.firstOrNull { candidate -> node.id in candidate.children }
                            }.any { ancestor ->
                                val ancestorClasses = ancestor.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
                                "input-group" in ancestorClasses
                            }
                            val isNonModalAnchoredPopover = "popover" in classes &&
                                !isMenuPopup &&
                                "picker-popover" !in classes &&
                                "kit-dp-popup" !in classes &&
                                isInputGroupAncestor
                            if (isNonModalAnchoredPopover) {
                                val overlayHost = LocalNonModalOverlayHost.current
                                val commandFocus = LocalCommandFocus.current
                                val textSettledTick = LocalTextChangeSettledTick.current
                                val density = androidx.compose.ui.platform.LocalDensity.current
                                val configuration = LocalConfiguration.current
                                val maxWidthPx = with(density) { configuration.screenWidthDp.dp.roundToPx() }
                                val maxHeightPx = with(density) { configuration.screenHeightDp.dp.roundToPx() }
                                val popupWidthPx = with(density) { 320.dp.roundToPx() }
                                val verticalOffsetPx = with(density) { 44.dp.roundToPx() }
                                val topInsetPx = with(density) { 100.dp.roundToPx() }
                                val bottomReservePx = with(density) { 220.dp.roundToPx() }
                                val popoverContent: @Composable () -> Unit = {
                                    CompositionLocalProvider(
                                        LocalCommandFocus provides commandFocus,
                                        LocalTextChangeSettledTick provides textSettledTick,
                                    ) {
                                        val taggedPopupSurface = name?.let {
                                            Modifier
                                                .widthIn(min = 240.dp, max = 320.dp)
                                                .testTag(it)
                                                .semantics { testTagsAsResourceId = true }
                                        } ?: Modifier.widthIn(min = 240.dp, max = 320.dp)
                                        Surface(
                                            modifier = taggedPopupSurface,
                                            shape = if (isMaterial) RoundedCornerShape(12.dp) else RoundedCornerShape(8.dp),
                                            color = if (isMaterial) {
                                                MaterialTheme.colorScheme.surfaceContainerHigh
                                            } else {
                                                appearance.background?.takeIf { it.alpha > 0f }
                                                    ?: MaterialTheme.colorScheme.surface
                                            },
                                            tonalElevation = if (isMaterial) 6.dp else 0.dp,
                                            shadowElevation = if (isMaterial) 8.dp else 0.dp,
                                            border = if (isMaterial) null else BorderStroke(
                                                1.dp,
                                                appearance.border ?: MaterialTheme.colorScheme.outlineVariant,
                                            ),
                                        ) {
                                            Column(
                                                Modifier.padding(horizontal = 12.dp, vertical = 10.dp),
                                                verticalArrangement = verticalArrangement,
                                                horizontalAlignment = popupHorizontalAlignment,
                                            ) {
                                                for (childId in record.children) {
                                                    RenderNode(store, bridge, childId, style)
                                                }
                                            }
                                        }
                                    }
                                }
                                if (overlayHost != null) {
                                    var anchorOffset by remember(record.id) {
                                        mutableStateOf(IntOffset(16, topInsetPx))
                                    }
                                    Box(
                                        Modifier
                                            .size(0.dp)
                                            .onGloballyPositioned { coords ->
                                                val pos = coords.positionInRoot()
                                                val x = pos.x.roundToInt().coerceIn(
                                                    16,
                                                    (maxWidthPx - popupWidthPx - 16).coerceAtLeast(16),
                                                )
                                                val y = (pos.y.roundToInt() + verticalOffsetPx).coerceIn(
                                                    topInsetPx,
                                                    (maxHeightPx - bottomReservePx).coerceAtLeast(topInsetPx),
                                                )
                                                anchorOffset = IntOffset(x, y)
                                            },
                                    )
                                    SideEffect {
                                        overlayHost.entries[record.id] = NonModalOverlayEntry(
                                            anchorOffset = anchorOffset,
                                            content = popoverContent,
                                        )
                                    }
                                    DisposableEffect(record.id) {
                                        onDispose { overlayHost.entries.remove(record.id) }
                                    }
                                } else {
                                    Popup(
                                        onDismissRequest = dismissPopup,
                                        alignment = Alignment.TopStart,
                                        offset = IntOffset(0, verticalOffsetPx),
                                        properties = PopupProperties(
                                            focusable = false,
                                            dismissOnClickOutside = true,
                                            dismissOnBackPress = true,
                                        ),
                                    ) {
                                        popoverContent()
                                    }
                                }
                            } else if (!siblingMenuRoot) {
                            Dialog(
                                onDismissRequest = dismissPopup,
                                properties = androidx.compose.ui.window.DialogProperties(
                                    usePlatformDefaultWidth = false,
                                    decorFitsSystemWindows = false,
                                    dismissOnBackPress = true,
                                    dismissOnClickOutside = true,
                                ),
                            ) {
                                val scrimInteraction = remember { MutableInteractionSource() }
                                val cardInteraction = remember { MutableInteractionSource() }
                                Box(
                                    modifier = Modifier
                                        .fillMaxSize()
                                        .testTag("ewe-popover-backdrop")
                                        .semantics {
                                            testTagsAsResourceId = true
                                            contentDescription = "Dismiss popover"
                                        }
                                        .clickable(
                                            interactionSource = scrimInteraction,
                                            indication = null,
                                            onClick = dismissPopup,
                                        ),
                                    contentAlignment = Alignment.Center,
                                ) {
                                    val isCompactMenuPopup = isMenuPopup ||
                                        "button-demo-menu" in classes ||
                                        "kit-menu-popup" in classes ||
                                        "menu-root" in classes
                                    val popupSurfaceModifier = if (isCompactMenuPopup) {
                                        Modifier
                                            .padding(horizontal = 24.dp)
                                            .widthIn(min = 216.dp, max = 280.dp)
                                    } else {
                                        Modifier
                                            .fillMaxWidth()
                                            .padding(horizontal = 20.dp)
                                            .widthIn(max = 380.dp)
                                    }
                                    val taggedPopupSurface = name?.let {
                                        popupSurfaceModifier
                                            .testTag(it)
                                            .semantics { testTagsAsResourceId = true }
                                    } ?: popupSurfaceModifier
                                    Surface(
                                        modifier = taggedPopupSurface
                                            .clickable(
                                                interactionSource = cardInteraction,
                                                indication = null,
                                                onClick = {},
                                            ),
                                        shape = when {
                                            !isMaterial -> RoundedCornerShape(8.dp)
                                            centerContent -> RoundedCornerShape(28.dp)
                                            isCompactMenuPopup -> RoundedCornerShape(16.dp)
                                            else -> RoundedCornerShape(12.dp)
                                        },
                                        color = when {
                                            isMaterial && isCompactMenuPopup -> MaterialTheme.colorScheme.surfaceContainer
                                            isMaterial -> MaterialTheme.colorScheme.surfaceContainerHigh
                                            else -> appearance.background?.takeIf { it.alpha > 0f }
                                                ?: MaterialTheme.colorScheme.surface
                                        },
                                        tonalElevation = when {
                                            !isMaterial -> 0.dp
                                            isCompactMenuPopup -> 3.dp
                                            else -> 6.dp
                                        },
                                        shadowElevation = when {
                                            !isMaterial -> 0.dp
                                            isCompactMenuPopup -> 6.dp
                                            else -> 8.dp
                                        },
                                        border = if (isMaterial) null else BorderStroke(
                                            1.dp,
                                            appearance.border ?: MaterialTheme.colorScheme.outlineVariant,
                                        ),
                                    ) {
                                        CompositionLocalProvider(
                                            LocalInsideVerticalScroll provides true,
                                            LocalInsidePickerDialog provides ("picker-popover" in classes),
                                            LocalInsideMenuPopup provides (isCompactMenuPopup || insideMenuPopup),
                                        ) {
                                            Column(
                                                Modifier
                                                    .fillMaxWidth()
                                                    .verticalScroll(rememberScrollState())
                                                    .padding(
                                                        horizontal = if (isCompactMenuPopup) 6.dp else if (centerContent) 16.dp else 8.dp,
                                                        vertical = if (isCompactMenuPopup) 8.dp else if (centerContent) 16.dp else 8.dp,
                                                    ),
                                                verticalArrangement = verticalArrangement,
                                                horizontalAlignment = popupHorizontalAlignment,
                                            ) {
                                                if (showCloseAffordance) {
                                                    val isMaterialDatePopup = isMaterial && "kit-dp-popup" in classes
                                                    if (isMaterialDatePopup) {
                                                        val prefix = name?.removeSuffix("-popup").orEmpty()
                                                        val rawSelected = if (prefix.isNotEmpty()) {
                                                            store.nodes
                                                                .firstOrNull { it.props[PropId.ID]?.label == "$prefix-value" }
                                                                ?.text
                                                                ?.trim()
                                                                ?.takeIf { it.isNotEmpty() }
                                                        } else {
                                                            null
                                                        }
                                                        val selectedLabel = formatMaterialDateTitle(rawSelected) ?: "Selected date"
                                                        Row(
                                                            modifier = Modifier
                                                                .fillMaxWidth()
                                                                .padding(bottom = 4.dp),
                                                            horizontalArrangement = Arrangement.SpaceBetween,
                                                            verticalAlignment = Alignment.CenterVertically,
                                                        ) {
                                                            Text(
                                                                text = "Select date",
                                                                style = MaterialTheme.typography.labelLarge,
                                                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                                            )
                                                            Box(
                                                                modifier = Modifier
                                                                    .size(32.dp)
                                                                    .testTag("ewe-popover-close")
                                                                    .semantics {
                                                                        testTagsAsResourceId = true
                                                                        contentDescription = "Close"
                                                                        role = Role.Button
                                                                    }
                                                                    .clip(CircleShape)
                                                                    .clickable(role = Role.Button, onClick = dismissPopup),
                                                                contentAlignment = Alignment.Center,
                                                            ) {
                                                                CompositionLocalProvider(
                                                                    LocalContentColor provides MaterialTheme.colorScheme.onSurfaceVariant,
                                                                ) {
                                                                    DefaultEweIcon("close", Modifier.size(18.dp))
                                                                }
                                                            }
                                                        }
                                                        Text(
                                                            text = selectedLabel,
                                                            style = MaterialTheme.typography.headlineSmall,
                                                            color = MaterialTheme.colorScheme.onSurface,
                                                            modifier = Modifier
                                                                .fillMaxWidth()
                                                                .padding(bottom = if (rawSelected != null) 4.dp else 12.dp),
                                                        )
                                                        if (rawSelected != null && prefix.isNotEmpty()) {
                                                            Text(
                                                                text = rawSelected,
                                                                style = MaterialTheme.typography.labelSmall,
                                                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                                                modifier = Modifier
                                                                    .fillMaxWidth()
                                                                    .padding(bottom = 8.dp)
                                                                    .testTag("$prefix-value")
                                                                    .semantics { testTagsAsResourceId = true },
                                                            )
                                                        }
                                                        val timeReportText = if (prefix.startsWith("date-picker-")) {
                                                            store.nodes
                                                                .firstOrNull { it.props[PropId.ID]?.label == "date-picker-time-value" }
                                                                ?.text
                                                                ?.trim()
                                                                ?.takeIf { it.isNotEmpty() }
                                                        } else {
                                                            null
                                                        }
                                                        if (timeReportText != null && (prefix.endsWith("-minute") || prefix.endsWith("-seconds") || prefix.endsWith("-twelve"))) {
                                                            Text(
                                                                text = timeReportText,
                                                                style = MaterialTheme.typography.labelSmall,
                                                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                                                modifier = Modifier
                                                                    .fillMaxWidth()
                                                                    .padding(bottom = 8.dp)
                                                                    .testTag("date-picker-time-value")
                                                                    .semantics { testTagsAsResourceId = true },
                                                            )
                                                        }
                                                        HorizontalDivider(
                                                            modifier = Modifier.padding(bottom = 12.dp),
                                                            thickness = 1.dp,
                                                            color = MaterialTheme.colorScheme.outlineVariant,
                                                        )
                                                    } else {
                                                        Row(
                                                            modifier = Modifier
                                                                .fillMaxWidth()
                                                                .padding(bottom = 8.dp),
                                                            horizontalArrangement = Arrangement.End,
                                                            verticalAlignment = Alignment.CenterVertically,
                                                        ) {
                                                            Box(
                                                                modifier = Modifier
                                                                    .size(32.dp)
                                                                    .testTag("ewe-popover-close")
                                                                    .semantics {
                                                                        testTagsAsResourceId = true
                                                                        contentDescription = "Close"
                                                                        role = Role.Button
                                                                    }
                                                                    .clip(CircleShape)
                                                                    .clickable(role = Role.Button, onClick = dismissPopup),
                                                                contentAlignment = Alignment.Center,
                                                            ) {
                                                                CompositionLocalProvider(
                                                                    LocalContentColor provides MaterialTheme.colorScheme.onSurfaceVariant,
                                                                ) {
                                                                    DefaultEweIcon("close", Modifier.size(18.dp))
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                NamedForm(record) { children() }
                                                if (siblingSubpanels.isNotEmpty()) {
                                                    HorizontalDivider(
                                                        modifier = Modifier.padding(vertical = 6.dp),
                                                        thickness = 1.dp,
                                                        color = MaterialTheme.colorScheme.outlineVariant,
                                                    )
                                                    siblingSubpanels.forEach { subpanel ->
                                                        key(subpanel.renderIdentity) {
                                                            RenderNode(store, bridge, subpanel.id, style)
                                                        }
                                                    }
                                                }
                                                if (isMaterial && "kit-dp-popup" in classes) {
                                                    Row(
                                                        modifier = Modifier
                                                            .fillMaxWidth()
                                                            .padding(top = 8.dp),
                                                        horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End),
                                                        verticalAlignment = Alignment.CenterVertically,
                                                    ) {
                                                        TextButton(onClick = dismissPopup) {
                                                            Text(
                                                                text = "Cancel",
                                                                color = MaterialTheme.colorScheme.primary,
                                                            )
                                                        }
                                                        TextButton(onClick = dismissPopup) {
                                                            Text(
                                                                text = "OK",
                                                                color = MaterialTheme.colorScheme.primary,
                                                            )
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            }
                        } else if (isComboboxPopup) {
                            val popupShape = if (isMaterial) RoundedCornerShape(12.dp) else RoundedCornerShape(8.dp)
                            val popupBg = if (isMaterial) {
                                MaterialTheme.colorScheme.surfaceContainer
                            } else {
                                appearance.background?.takeIf { it.alpha > 0f }
                                    ?: MaterialTheme.colorScheme.surface
                            }
                            val popupBorder = if (isMaterial) {
                                null
                            } else {
                                BorderStroke(
                                    1.dp,
                                    appearance.border ?: MaterialTheme.colorScheme.outlineVariant,
                                )
                            }
                            Surface(
                                modifier = m
                                    .fillMaxWidth()
                                    .padding(top = if (isMaterial) 6.dp else 4.dp),
                                shape = popupShape,
                                color = popupBg,
                                tonalElevation = if (isMaterial) 3.dp else 0.dp,
                                shadowElevation = if (isMaterial) 6.dp else 2.dp,
                                border = popupBorder,
                            ) {
                                CompositionLocalProvider(LocalInsideMenuPopup provides true) {
                                    Column(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .padding(horizontal = 6.dp, vertical = 6.dp),
                                        verticalArrangement = verticalArrangement,
                                        horizontalAlignment = Alignment.Start,
                                    ) {
                                        NamedForm(record) { children() }
                                    }
                                }
                            }
                        } else if (isPopupSurface) {
                            val popupShape = if (isMaterial) {
                                RoundedCornerShape(12.dp)
                            } else if (appearance.radius != null || appearance.radiusTop != null) {
                                shape
                            } else {
                                RoundedCornerShape(8.dp)
                            }
                            val popupBg = if (isMaterial) {
                                MaterialTheme.colorScheme.surfaceContainerHigh
                            } else {
                                appearance.background?.takeIf { it.alpha > 0f }
                                    ?: MaterialTheme.colorScheme.surfaceContainerHigh
                            }
                            val popupBorder = if (isMaterial || appearance.border == null) {
                                BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)
                            } else {
                                null
                            }
                            Surface(
                                modifier = m.padding(top = 4.dp),
                                shape = popupShape,
                                color = popupBg,
                                border = popupBorder,
                                tonalElevation = if (isMaterial) 3.dp else 0.dp,
                                shadowElevation = 6.dp,
                            ) {
                                val crossAlign = align ?: appearance.alignItems
                                Column(
                                    Modifier.padding(vertical = 4.dp),
                                    verticalArrangement = verticalArrangement,
                                    horizontalAlignment =
                                        when (crossAlign?.lowercase()) {
                                            "center" -> Alignment.CenterHorizontally
                                            "end" -> Alignment.End
                                            else -> Alignment.Start
                                        },
                                ) {
                                    NamedForm(record) { children() }
                                }
                            }
                        } else if (record.children.lastOrNull()?.let(store::record)?.kind == NodeKind.BOTTOM_SHEET) {
                            val sheetId = record.children.last()
                            InlineSheetLayout(
                                m,
                                leading = {
                                    Column(verticalArrangement = verticalArrangement) {
                                        record.children.dropLast(1).forEach { child ->
                                            key(store.record(child)?.renderIdentity ?: child) {
                                                RenderNode(store, bridge, child, style)
                                            }
                                        }
                                    }
                                },
                                sheet = { key(sheetId) { RenderNode(store, bridge, sheetId, style) } },
                            )
                        } else {
                            val (overlayNodes, flowNodes) = if (hasAbsoluteOverlays) {
                                nodes.partition { forwardedChildLayout(it, store, style, dark, narrow).position in ABSOLUTE_POSITIONS }
                            } else {
                                emptyList<NodeRecord>() to nodes
                            }
                            val isMaterialDatePopupRow = isMaterial && LocalInsidePickerDialog.current && "kit-dp-popup-row" in classes
                            val isMaterialDateGridsTwo = isMaterial && LocalInsidePickerDialog.current && "kit-dp-grids-2" in classes
                            val isMaterialDatePresets = isMaterial && LocalInsidePickerDialog.current && "kit-dp-presets" in classes
                            val isMaterialAlertIconHeader = inMaterialAlertDialog && "alert-dialog-header" in classes &&
                                flowNodes.any { child ->
                                    val childId = child.props[PropId.ID]?.label
                                    val childCls = child.props[PropId.UTILITY_CLASSES]?.label.orEmpty()
                                    child.kind == NodeKind.IMAGE && (
                                        childId == "alert-dialog-icon" ||
                                            "kit-confirm-info" in childCls ||
                                            "kit-confirm-warning" in childCls
                                        )
                                }
                            val isHorizontalStack = if (isMaterialDatePopupRow || isMaterialDateGridsTwo || isMaterialAlertIconHeader) {
                                false
                            } else if (isMaterialDatePresets || isMaterialAlertFooter) {
                                true
                            } else {
                                record.props[PropId.AXIS]?.label == "Horizontal" ||
                                    appearance.layout == "horizontal" ||
                                    appearance.flexDirection == "row" ||
                                    appearance.flexDirection == "row-reverse"
                            }
                            val flowContainer: @Composable (Modifier) -> Unit = { flowMod ->
                                if (isHorizontalStack) {
                                    val crossAlign = align ?: appearance.alignItems
                                    val isInsideButtonWithContent = parent?.props[PropId.UTILITY_CLASSES]?.label
                                        ?.split(' ')?.contains("button-with-content") == true
                                    val verticalAlign = when (crossAlign?.lowercase()) {
                                        "start", "top" -> Alignment.Top
                                        "end", "bottom" -> Alignment.Bottom
                                        "center" -> Alignment.CenterVertically
                                        else -> if (isInsideButtonWithContent || flowNodes.any {
                                            it.kind == NodeKind.BUTTON || it.kind == NodeKind.TOGGLE ||
                                                it.kind == NodeKind.CHECKBOX || it.kind == NodeKind.RADIO ||
                                                it.kind == NodeKind.IMAGE
                                        }) Alignment.CenterVertically else Alignment.Top
                                    }
                                    val hasFlexGrow = flowNodes.any {
                                        (forwardedChildLayout(it, store, style, dark, narrow).flexGrow ?: 0f) > 0f
                                    }
                                    val hasInteractiveButtons = flowNodes.any { child ->
                                        child.kind == NodeKind.BUTTON ||
                                            child.kind == NodeKind.TOGGLE_BUTTON ||
                                            child.kind == NodeKind.SUBMIT_BUTTON ||
                                            child.kind == NodeKind.CANCEL_BUTTON ||
                                            child.kind == NodeKind.DESTRUCTIVE_BUTTON ||
                                            child.props[PropId.UTILITY_CLASSES]?.label
                                                ?.split(' ')?.contains("button-with-content") == true
                                    }
                                    val isCarouselControlsX = "carousel-controls-x" in classes
                                    val isJoinedGroup = "button-demo-joined" in classes || "kit-otp-toolbar-group" in classes
                                    val isRowReverse = appearance.flexDirection == "row-reverse"
                                    val hasEditorDiffCode = "editor-diff-code" in classes || flowNodes.any { child ->
                                        child.props[PropId.UTILITY_CLASSES]?.label?.contains("editor-diff-code") == true
                                    }
                                    val needsNarrowHorizontalScroll = !insideHorizontalScroll && (
                                        hasEditorDiffCode || (
                                            narrow && (
                                                "kit-dt-header" in classes ||
                                                    "kit-dt-row" in classes ||
                                                    "kit-dp-cal-2" in classes
                                                )
                                            )
                                        )
                                    val isTabsBarRow = "kit-tabs-standard-bar" in classes || "kit-tabs-folder-bar" in classes
                                    val useHorizontalScroll = !isTabsBarRow && (
                                        appearance.scrollHorizontal ||
                                            "tab-scroll-strip" in classes ||
                                            needsNarrowHorizontalScroll
                                        )
                                    val skipAutoWrap = insideHorizontalScroll ||
                                        isTabsBarRow ||
                                        isMaterialAlertFooter ||
                                        (inMaterialAlertDialog && "alert-dialog-header" in classes) ||
                                        appearance.flexShrink == 0f ||
                                        appearance.width != null ||
                                        isCarouselControlsX ||
                                        isJoinedGroup ||
                                        isRowReverse ||
                                        needsNarrowHorizontalScroll ||
                                        "form-row" in classes ||
                                        "kit-radio-billing-row" in classes ||
                                        classes.any {
                                            it.startsWith("calendar-") ||
                                                it == "avatar-portraits" ||
                                                it == "picker-tabs" ||
                                                it == "picker-channel-row" ||
                                                it == "msg-actions-failed-footer" ||
                                                it == "msg-hf-support-header" ||
                                                it.startsWith("msg-hf-") ||
                                                it.startsWith("msg-actions-") ||
                                                it.startsWith("carousel-controls-")
                                        } ||
                                        flowNodes.any { child ->
                                            val childCls = child.props[PropId.UTILITY_CLASSES]?.label.orEmpty()
                                            childCls.contains("calendar-") || childCls.contains("picker-tile")
                                        }
                                    val hasFlexBasis = flowNodes.any {
                                        NodeAppearance(it, style, dark, narrow).flexBasis != null
                                    }
                                    val narrowFormRow = LocalConfiguration.current.screenWidthDp < 500 &&
                                        "form-row" in classes && flowNodes.size >= 3
                                    val wrapIntoSingleColumn = narrowFormRow || (narrow && "kit-slider-hsl-row" in classes) || (
                                        narrow && appearance.flexWrap && !useHorizontalScroll && !skipAutoWrap && (
                                            "explorer-chart-cases" in classes ||
                                                flowNodes.any { (NodeAppearance(it, style, dark, narrow).flexBasis ?: 0f) >= 200f }
                                            )
                                        )
                                    val allowWrapWithGrow = appearance.flexWrap && narrow &&
                                        (hasFlexBasis || "explorer-chart-cases" in classes)
                                    val shouldWrap = (!hasFlexGrow || allowWrapWithGrow) && !useHorizontalScroll && !skipAutoWrap && (
                                        appearance.flexWrap || (
                                            narrow && (
                                                flowNodes.size > 2 ||
                                                    (flowNodes.size == 2 && appearance.justifyContent != "space-between" && hasInteractiveButtons)
                                                )
                                            )
                                        )
                                    if (wrapIntoSingleColumn) {
                                        Column(
                                            flowMod,
                                            verticalArrangement = Arrangement.spacedBy(gap.coerceAtLeast(12.dp)),
                                            horizontalAlignment = Alignment.Start,
                                        ) {
                                            NamedForm(record) {
                                                flowNodes.forEach { child ->
                                                    val childApp = NodeAppearance(child, style, dark, narrow)
                                                    val childLayout = forwardedChildLayout(child, store, style, dark, narrow)
                                                    val childMod = if ((childLayout.flexGrow ?: 0f) > 0f || (childApp.flexBasis ?: 0f) >= 200f) {
                                                        Modifier.fillMaxWidth()
                                                    } else {
                                                        Modifier
                                                    }
                                                    key(child.renderIdentity) {
                                                        RenderNode(store, bridge, child.id, style, childMod)
                                                    }
                                                }
                                            }
                                        }
                                    } else if (shouldWrap) {
                                        FlowRow(
                                            flowMod,
                                            horizontalArrangement = horizontalArrangement,
                                            verticalArrangement = Arrangement.spacedBy(gap.coerceAtLeast(8.dp)),
                                            itemVerticalAlignment = verticalAlign,
                                        ) {
                                            NamedForm(record) {
                                                flowNodes.forEach { child ->
                                                    key(child.renderIdentity) {
                                                        RenderNode(store, bridge, child.id, style)
                                                    }
                                                }
                                            }
                                        }
                                    } else {
                                        val orderedFlow = when {
                                            isMaterialAlertFooter && flowNodes.size == 2 &&
                                                flowNodes.last().kind == NodeKind.CANCEL_BUTTON -> flowNodes.reversed()
                                            isRowReverse -> flowNodes.reversed()
                                            isCarouselControlsX -> reorderCarouselControls(flowNodes)
                                            else -> flowNodes
                                        }
                                        val negativeOverlap = if (isRowReverse) {
                                            orderedFlow.mapNotNull { child ->
                                                NodeAppearance(child, style, dark, narrow).marginInsets.start.takeIf { it < 0f }
                                            }.minOrNull()
                                        } else null
                                        val isSwatchRow = flowNodes.isNotEmpty() && flowNodes.all { child ->
                                            child.props[PropId.UTILITY_CLASSES]?.label?.contains("picker-tile") == true
                                        }
                                        val isMaterialCalendarSevenColRow = isMaterial &&
                                            orderedFlow.size == 7 && (
                                                "calendar-day-row" in classes ||
                                                    orderedFlow.any { child ->
                                                        val cls = child.props[PropId.UTILITY_CLASSES]?.label.orEmpty()
                                                        "kit-calendar-weekday" in cls ||
                                                            "calendar-month-day" in cls ||
                                                            "calendar-adjacent" in cls ||
                                                            "calendar-outside" in cls ||
                                                            "calendar-day" in cls
                                                    }
                                                )
                                        val isMaterialCalendarNavRow = isMaterial &&
                                            "kit-calendar-nav" in classes &&
                                            "kit-dp-nav-2" !in classes &&
                                            (!narrow || "kit-calendar-wide-nav" !in classes)
                                        val effectiveRowArrangement = when {
                                            isMaterialAlertFooter -> Arrangement.spacedBy(8.dp, Alignment.End)
                                            inMaterialAlertDialog && "alert-dialog-header" in classes -> Arrangement.spacedBy(12.dp)
                                            isMaterial && "kit-tabs-dynamic-tools" in classes -> Arrangement.spacedBy(10.dp)
                                            isMaterialCalendarNavRow -> Arrangement.SpaceBetween
                                            isMaterialCalendarSevenColRow -> Arrangement.spacedBy(0.dp)
                                            isSwatchRow -> Arrangement.spacedBy(2.dp)
                                            negativeOverlap != null -> Arrangement.spacedBy(negativeOverlap.dp)
                                            isJoinedGroup -> Arrangement.spacedBy(
                                                if (isMaterial && "dropdown-button" in classes) 2.dp else (-1).dp,
                                            )
                                            isCarouselControlsX -> Arrangement.spacedBy((appearance.carouselArrowOffset ?: 8f).dp, Alignment.CenterHorizontally)
                                            else -> horizontalArrangement
                                        }
                                        val rowModifier = when {
                                            isMaterialAlertFooter || (inMaterialAlertDialog && "alert-dialog-header" in classes) -> flowMod.fillMaxWidth()
                                            isMaterialCalendarSevenColRow || isMaterialCalendarNavRow -> flowMod.fillMaxWidth()
                                            useHorizontalScroll -> flowMod.horizontalScroll(rememberScrollState())
                                            isSwatchRow -> flowMod.fillMaxWidth()
                                            else -> flowMod
                                        }
                                        CompositionLocalProvider(
                                            LocalInsideHorizontalScroll provides (useHorizontalScroll || insideHorizontalScroll),
                                            LocalSuppressNegativeStartOffset provides (negativeOverlap != null),
                                        ) {
                                            val effectiveRowVerticalAlign = if (inMaterialAlertDialog && "alert-dialog-header" in classes) {
                                                Alignment.Top
                                            } else {
                                                verticalAlign
                                            }
                                            Row(
                                                rowModifier,
                                                horizontalArrangement = effectiveRowArrangement,
                                                verticalAlignment = effectiveRowVerticalAlign,
                                            ) {
                                                NamedForm(record) {
                                                    val hasTrailingAction = !isMaterialAlertFooter && !hasFlexGrow && !isCarouselControlsX && !isJoinedGroup && !isRowReverse && orderedFlow.size >= 2 &&
                                                        orderedFlow.last().let { last ->
                                                            last.kind == NodeKind.BUTTON ||
                                                                last.props[PropId.UTILITY_CLASSES]?.label
                                                                    ?.split(' ')?.contains("button-with-content") == true
                                                        }
                                                    val flexBodyId = if (hasTrailingAction) {
                                                        orderedFlow.dropLast(1).lastOrNull {
                                                            it.kind == NodeKind.STACK || it.kind == NodeKind.TEXT
                                                        }?.id
                                                    } else {
                                                        null
                                                    }
                                                    val isPickerHexRow = "picker-rule" in classes &&
                                                        flowNodes.any { it.kind == NodeKind.TEXT_INPUT }
                                                    orderedFlow.forEach { childRecord ->
                                                        if (isMaterialCalendarSevenColRow) {
                                                            key(childRecord.renderIdentity) {
                                                                Box(
                                                                    modifier = Modifier.weight(1f),
                                                                    contentAlignment = Alignment.Center,
                                                                ) {
                                                                    RenderNode(store, bridge, childRecord.id, style)
                                                                }
                                                            }
                                                        } else {
                                                            val childClasses = childRecord.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
                                                            val grow = forwardedChildLayout(childRecord, store, style, dark, narrow).flexGrow
                                                            val childMod = when {
                                                                isMaterialAlertFooter -> Modifier
                                                                inMaterialAlertDialog && "alert-dialog-header" in classes && "kit-confirm-copy" in childClasses -> Modifier.weight(1f)
                                                                isSwatchRow -> Modifier.weight(1f).aspectRatio(1f)
                                                                isPickerHexRow && childRecord.kind == NodeKind.TEXT_INPUT -> Modifier.weight(1f)
                                                                isTabsBarRow && (
                                                                    "tabs" in childClasses ||
                                                                        "tab-scroll-strip" in childClasses ||
                                                                        childRecord.kind == NodeKind.SEGMENTED_CONTROL
                                                                    ) -> Modifier.weight(1f)
                                                                isTabsBarRow && "kit-tabs-grow" in childClasses -> Modifier
                                                                !useHorizontalScroll && grow != null && grow > 0f -> Modifier.weight(grow)
                                                                !useHorizontalScroll && ("form-row" in classes || "kit-radio-billing-row" in classes) -> Modifier.weight(1f)
                                                                isCarouselControlsX && "carousel-viewport" in childClasses -> Modifier.weight(1f, fill = false)
                                                                !useHorizontalScroll && childRecord.id == flexBodyId -> Modifier.weight(1f, fill = false)
                                                                else -> Modifier
                                                            }
                                                            key(childRecord.renderIdentity) {
                                                                RenderNode(store, bridge, childRecord.id, style, childMod)
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    val crossAlign = align ?: appearance.alignItems
                                    val isCarouselControlsY = "carousel-controls-y" in classes
                                    val effectiveVerticalArrangement = when {
                                        isCarouselControlsY -> Arrangement.spacedBy((appearance.carouselArrowOffset ?: 8f).dp, Alignment.CenterVertically)
                                        inMaterialAlertDialog && ("alert-dialog-header" in classes || "kit-confirm-copy" in classes) -> Arrangement.spacedBy(16.dp)
                                        isMaterialAlertFooter -> Arrangement.spacedBy(8.dp)
                                        inMaterialAlertDialog && "alert-dialog-content" in classes -> Arrangement.spacedBy(0.dp)
                                        else -> verticalArrangement
                                    }
                                    val orderedVerticalFlow = if (isCarouselControlsY) {
                                        reorderCarouselControls(flowNodes)
                                    } else {
                                        flowNodes
                                    }
                                    val narrowWideNav = if (narrow && "kit-calendar-wide" in classes) {
                                        orderedVerticalFlow.firstOrNull {
                                            "kit-calendar-wide-nav" in it.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
                                        }
                                    } else null
                                    val narrowWideGrids = if (narrow && "kit-calendar-wide" in classes) {
                                        orderedVerticalFlow.firstOrNull {
                                            "kit-calendar-grids" in it.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
                                        }
                                    } else null
                                    if (narrowWideNav != null && narrowWideGrids != null) {
                                        val navChildren = narrowWideNav.children.mapNotNull(store::record)
                                        val prevNode = navChildren.firstOrNull()
                                        val nextNode = navChildren.lastOrNull()?.takeIf { it.id != prevNode?.id }
                                        val selectorsNode = navChildren.getOrNull(1)
                                        val titleHolder = selectorsNode?.children?.mapNotNull(store::record)?.firstOrNull()
                                        val titleSlots = titleHolder?.children?.mapNotNull(store::record).orEmpty()
                                        val monthNodes = narrowWideGrids.children.mapNotNull(store::record)
                                        Column(
                                            flowMod.fillMaxWidth(),
                                            verticalArrangement = Arrangement.spacedBy(8.dp),
                                            horizontalAlignment = Alignment.CenterHorizontally,
                                        ) {
                                            NamedForm(record) {
                                                Row(
                                                    Modifier.fillMaxWidth(),
                                                    horizontalArrangement = Arrangement.SpaceBetween,
                                                    verticalAlignment = Alignment.CenterVertically,
                                                ) {
                                                    if (prevNode != null) {
                                                        key(prevNode.renderIdentity) {
                                                            RenderNode(store, bridge, prevNode.id, style)
                                                        }
                                                    }
                                                    Box(
                                                        Modifier.weight(1f),
                                                        contentAlignment = Alignment.Center,
                                                    ) {
                                                        titleSlots.firstOrNull()?.let { slot ->
                                                            key(slot.renderIdentity) {
                                                                RenderNode(store, bridge, slot.id, style)
                                                            }
                                                        }
                                                    }
                                                    if (nextNode != null) {
                                                        key(nextNode.renderIdentity) {
                                                            RenderNode(store, bridge, nextNode.id, style)
                                                        }
                                                    }
                                                }
                                                monthNodes.forEachIndexed { monthIdx, monthNode ->
                                                    if (monthIdx > 0) {
                                                        Spacer(Modifier.height(6.dp))
                                                        titleSlots.getOrNull(monthIdx)?.let { slot ->
                                                            Box(
                                                                Modifier.fillMaxWidth(),
                                                                contentAlignment = Alignment.Center,
                                                            ) {
                                                                key(slot.renderIdentity) {
                                                                    RenderNode(store, bridge, slot.id, style)
                                                                }
                                                            }
                                                        }
                                                    }
                                                    val monthMod = if (isMaterial) Modifier.fillMaxWidth() else Modifier
                                                    key(monthNode.renderIdentity) {
                                                        RenderNode(store, bridge, monthNode.id, style, monthMod)
                                                    }
                                                }
                                            }
                                        }
                                    } else {
                                        val gridCols = appearance.gridColumns?.takeIf { it > 1 }
                                        val isVerticalAlertFooter = "alert-dialog-footer" in classes
                                        val columnMod = if (isVerticalAlertFooter || isMaterialAlertContainer) flowMod.fillMaxWidth() else flowMod
                                        CompositionLocalProvider(
                                            LocalMaterialAlertHasIcon provides (LocalMaterialAlertHasIcon.current || isMaterialAlertIconHeader),
                                        ) {
                                        Column(
                                            columnMod,
                                            verticalArrangement = effectiveVerticalArrangement,
                                            horizontalAlignment =
                                                when {
                                                    isMaterialAlertIconHeader -> Alignment.CenterHorizontally
                                                    isCarouselControlsY || (isMaterial && "kit-dp-cal-col" in classes) -> Alignment.CenterHorizontally
                                                    crossAlign?.lowercase() == "center" -> Alignment.CenterHorizontally
                                                    crossAlign?.lowercase() == "end" -> Alignment.End
                                                    else -> Alignment.Start
                                                },
                                        ) {
                                            NamedForm(record) {
                                                if (gridCols != null) {
                                                    val rowGap = gap.coerceAtLeast(4.dp)
                                                    orderedVerticalFlow.chunked(gridCols).forEach { rowItems ->
                                                        Row(
                                                            Modifier.fillMaxWidth(),
                                                            horizontalArrangement = Arrangement.spacedBy(rowGap),
                                                            verticalAlignment = Alignment.CenterVertically,
                                                        ) {
                                                            rowItems.forEach { cell ->
                                                                Box(
                                                                    Modifier.weight(1f),
                                                                    contentAlignment = Alignment.Center,
                                                                ) {
                                                                    key(cell.renderIdentity) {
                                                                        RenderNode(store, bridge, cell.id, style, Modifier.fillMaxWidth())
                                                                    }
                                                                }
                                                            }
                                                            repeat(gridCols - rowItems.size) {
                                                                Spacer(Modifier.weight(1f))
                                                            }
                                                        }
                                                    }
                                                } else {
                                                    var idx = 0
                                                    while (idx < orderedVerticalFlow.size) {
                                                        val childRecord = orderedVerticalFlow[idx]
                                                        val childIdName = childRecord.props[PropId.ID]?.label.orEmpty()
                                                        val nextRecord = orderedVerticalFlow.getOrNull(idx + 1)
                                                        val nextIdName = nextRecord?.props?.get(PropId.ID)?.label.orEmpty()
                                                        if (childIdName.endsWith("-row-featured") && nextIdName.endsWith("-row-last") && nextRecord != null) {
                                                            val combinedTiles = childRecord.children.mapNotNull(store::record) +
                                                                nextRecord.children.mapNotNull(store::record)
                                                            Row(
                                                                Modifier.fillMaxWidth(),
                                                                horizontalArrangement = Arrangement.spacedBy(2.dp),
                                                                verticalAlignment = Alignment.CenterVertically,
                                                            ) {
                                                                combinedTiles.forEach { tile ->
                                                                    key(tile.renderIdentity) {
                                                                        RenderNode(
                                                                            store,
                                                                            bridge,
                                                                            tile.id,
                                                                            style,
                                                                            Modifier.weight(1f).aspectRatio(1f),
                                                                        )
                                                                    }
                                                                }
                                                            }
                                                            idx += 2
                                                        } else {
                                                            val childAlignSelf = NodeAppearance(childRecord, style, dark, narrow).alignSelf
                                                            var childMod: Modifier = when (childAlignSelf?.lowercase()) {
                                                                "start" -> Modifier.align(Alignment.Start)
                                                                "center" -> Modifier.align(Alignment.CenterHorizontally)
                                                                "end" -> Modifier.align(Alignment.End)
                                                                else -> Modifier
                                                            }
                                                            if (isVerticalAlertFooter) {
                                                                childMod = childMod.fillMaxWidth()
                                                            } else if (!LocalInsideVerticalScroll.current &&
                                                                childRecord.kind == NodeKind.SCROLL &&
                                                                idx < orderedVerticalFlow.lastIndex
                                                            ) {
                                                                childMod = childMod.weight(1f, fill = false)
                                                            }
                                                            key(childRecord.renderIdentity) {
                                                                RenderNode(store, bridge, childRecord.id, style, childMod)
                                                            }
                                                            idx += 1
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        }
                                    }
                                }
                            }
                            val stackTapMod = if (EventId.TAP in record.actions && enabled) {
                                m.clickable(enabled = enabled) {
                                    bridge.send(
                                        EventId.TAP,
                                        record.id,
                                        record.props[PropId.VALUE]?.label.orEmpty(),
                                    )
                                }
                            } else {
                                m
                            }
                            if (overlayNodes.isNotEmpty()) {
                                val boxMod = if ("att-file-xsmall" in classes) {
                                    stackTapMod.heightIn(min = 44.dp)
                                } else {
                                    stackTapMod
                                }
                                Box(boxMod) {
                                    val baseFlowMod = if ("att-file" in classes) {
                                        Modifier.matchParentSize()
                                    } else {
                                        Modifier
                                    }
                                    val innerFlowMod = if ("att-wrapper" in classes) {
                                        baseFlowMod.padding(top = 6.dp)
                                    } else if ("att-file-xsmall" in classes) {
                                        baseFlowMod.padding(start = 6.dp, end = 8.dp, top = 6.dp, bottom = 6.dp)
                                    } else if (appearance.paddingInsets.isNonZero) {
                                        baseFlowMod.padding(appearance.paddingInsets.toPaddingValues())
                                    } else {
                                        baseFlowMod
                                    }
                                    if (flowNodes.isNotEmpty()) {
                                        flowContainer(innerFlowMod)
                                    }
                                    overlayNodes.forEach { overlayChild ->
                                        val ovLayout = forwardedChildLayout(overlayChild, store, style, dark, narrow)
                                        val ovClasses = overlayChild.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
                                        val ovMod = if ("att-remove-anchor" in ovClasses) {
                                            Modifier.align(Alignment.TopEnd).offset(x = 6.dp, y = 0.dp)
                                        } else {
                                            absoluteOverlayModifier(ovLayout)
                                        }
                                        key(overlayChild.renderIdentity) {
                                            RenderNode(store, bridge, overlayChild.id, style, ovMod)
                                        }
                                    }
                                }
                            } else {
                                val finalStackMod = if ("att-file-xsmall" in classes) {
                                    stackTapMod.padding(vertical = 6.dp)
                                } else if ("att-scroll-content" in classes) {
                                    stackTapMod.padding(end = 16.dp)
                                } else {
                                    stackTapMod
                                }
                                flowContainer(finalStackMod)
                            }
                        }
                    }
                }
                NodeKind.TEXT -> if (inMaterialAlertDialog && ("kit-confirm-title" in classes || name == "alert-dialog-title")) {
                    val centeredTitle = "kit-confirm-center" in classes || appearance.centered || LocalMaterialAlertHasIcon.current
                    val titleMod = m.fillMaxWidth().let { base ->
                        if (name != null) base.testTag(name).semantics { testTagsAsResourceId = true } else base
                    }
                    Text(
                        text = record.text.orEmpty(),
                        modifier = titleMod,
                        style = MaterialTheme.typography.headlineSmall,
                        color = MaterialTheme.colorScheme.onSurface,
                        textAlign = if (centeredTitle) {
                            androidx.compose.ui.text.style.TextAlign.Center
                        } else {
                            androidx.compose.ui.text.style.TextAlign.Start
                        },
                    )
                } else if (inMaterialAlertDialog && ("kit-confirm-description" in classes || "kit-confirm-question" in classes || name == "alert-dialog-message")) {
                    val bodyMod = m.fillMaxWidth().let { base ->
                        if (name != null) base.testTag(name).semantics { testTagsAsResourceId = true } else base
                    }
                    Text(
                        text = record.text.orEmpty(),
                        modifier = bodyMod,
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        textAlign = androidx.compose.ui.text.style.TextAlign.Start,
                    )
                } else {
                    ControlText(record, m, appearance, MaterialTheme.typography.bodyMedium,
                        if (parent?.kind == NodeKind.CHECKLIST_ROW && parent.flag(PropId.CHECKED)) TextDecoration.LineThrough else null)
                }
                NodeKind.NAVIGATION_TITLE -> NavigationTitle(record, m, appearance)
                NodeKind.SHEET_TITLE -> SheetTitle(record, m, appearance)
                NodeKind.LIST_FOOTER -> ListFooter(record, m, appearance)
                NodeKind.IMAGE -> {
                    val drawing = record.props[PropId.DRAWING] as? Property.Drawing
                    val source = record.props[PropId.SOURCE]?.label.orEmpty()
                    val isMaterialTabGlyph = isMaterial && "kit-tabs-glyph-icon" in classes
                    val isMaterialTabStripIcon = isMaterial && "kit-tabs-strip-icon" in classes
                    val tint = when {
                        isMaterialAlertIcon -> MaterialTheme.colorScheme.secondary
                        isMaterialAlertCrossIcon -> MaterialTheme.colorScheme.onSurfaceVariant
                        isMaterialTabGlyph -> LocalContentColor.current
                        isMaterialTabStripIcon -> MaterialTheme.colorScheme.onSurfaceVariant
                        else -> appearance.foreground ?: LocalContentColor.current
                    }
                    val contentScale = when (appearance.objectFit) {
                        "contain" -> ContentScale.Fit
                        "cover" -> ContentScale.Crop
                        "fill" -> ContentScale.FillBounds
                        else -> ContentScale.Crop
                    }
                    if (drawing != null) {
                        val hasExplicitDrawingSize = record.props[PropId.WIDTH] != null ||
                            record.props[PropId.HEIGHT] != null ||
                            appearance.width != null ||
                            appearance.height != null
                        val drawingMod = if (isMaterialTabGlyph || isMaterialTabStripIcon || isMaterialAlertIcon || isMaterialAlertCrossIcon) {
                            m
                        } else if (hasExplicitDrawingSize) {
                            m.requiredSizeIn(minWidth = 14.dp, minHeight = 14.dp)
                        } else {
                            m.size(16.dp)
                        }
                        val drawingTint = if (isMaterialTabGlyph || isMaterialTabStripIcon || isMaterialAlertIcon || isMaterialAlertCrossIcon) {
                            tint
                        } else {
                            appearance.drawingColor ?: if (
                                "icon-tint" in classes ||
                                "kit-icon" in classes ||
                                source.endsWith(".svg", ignoreCase = true)
                            ) {
                                tint
                            } else {
                                null
                            }
                        }
                        DrawingCanvas(drawing.spec, label, drawingMod, drawingTint)
                    } else if ("spinner-ring" in classes) {
                        SpinnerRingView(m, tint)
                    } else if (source.endsWith("/play.svg", ignoreCase = true) &&
                        (record.props[PropId.ID]?.label?.contains("overlay") == true)
                    ) {
                        Box(
                            modifier = Modifier
                                .size(28.dp)
                                .clip(CircleShape)
                                .background(Color.Black.copy(alpha = 0.58f), CircleShape),
                            contentAlignment = Alignment.Center,
                        ) {
                            Canvas(Modifier.size(13.dp)) {
                                val w = size.width
                                val h = size.height
                                val tri = Path().apply {
                                    moveTo(w * 0.28f, h * 0.16f)
                                    lineTo(w * 0.86f, h * 0.50f)
                                    lineTo(w * 0.28f, h * 0.84f)
                                    close()
                                }
                                drawPath(tri, Color.White)
                            }
                        }
                    } else {
                        CompositionLocalProvider(
                            LocalContentColor provides tint,
                            LocalImageContentScale provides contentScale,
                        ) {
                            style.image(source, m)
                        }
                    }
                }
                NodeKind.BUTTON, NodeKind.TOOLBAR_BUTTON, NodeKind.SUBMIT_BUTTON, NodeKind.CANCEL_BUTTON, NodeKind.DESTRUCTIVE_BUTTON, NodeKind.CHECKMARK_BUTTON -> {
                    val androidContext = LocalContext.current
                    val onTap: () -> Unit = {
                        if (record.kind == NodeKind.SUBMIT_BUTTON && formInputs != null) {
                            formInputs.submit(record, parent, store::record, bridge)
                        } else {
                            val rawValue = record.props[PropId.VALUE]?.label.orEmpty()
                            val value = if ("time-segment" in classes && rawValue.isNotEmpty() && ':' !in rawValue) {
                                "$rawValue:up"
                            } else {
                                rawValue
                            }
                            val onAccepted: (() -> Unit)? = if ("clipboard-copy-value" in classes) {
                                { writeAndroidClipboard(androidContext, value) }
                            } else null
                            bridge.send(EventId.TAP, id, value, onAccepted = onAccepted)
                        }
                    }
                    val label: @Composable () -> Unit = {
                        if (!record.text.isNullOrEmpty() || !appearance.buttonSymbol.isNullOrEmpty()) {
                            StyledLabel(
                                record,
                                appearance,
                                enabled,
                                singleLine = true,
                                overrideColor = resolvedButtonForeground,
                                overrideFontSize = if (!isMaterial && isCalendarPickerOption && "calendar-picker-months" in parentClasses) 12f else null,
                            )
                        }
                        CompositionLocalProvider(
                            LocalContentColor provides (resolvedButtonForeground ?: LocalContentColor.current),
                        ) {
                            children()
                        }
                    }
                    val isTextLinkButton = "breadcrumb-route" in classes || "external-link" in classes
                    val isMenuCheckbox = "menu-checkbox" in classes ||
                        "kit-menu-checkable" in classes ||
                        appearance.menuCheckedSymbol != null ||
                        (insideMenuPopup && record.props.containsKey(PropId.CHECKED))
                    val isCheckedFlag = record.flag(PropId.CHECKED)
                    val hasCheckedProp = record.props.containsKey(PropId.CHECKED)
                    val buttonRole = if (isMenuCheckbox) Role.Checkbox else Role.Button
                    val buttonModifier = m.semantics {
                        if (!enabled) disabled()
                        if (isMenuCheckbox) {
                            role = Role.Checkbox
                            toggleableState = if (isCheckedFlag) ToggleableState.On else ToggleableState.Off
                        } else if (hasCheckedProp) {
                            selected = isCheckedFlag
                        }
                    }
                    if (parent?.kind == NodeKind.SEGMENTED_CONTROL) {
                        FilterChip(
                            selected = record.flag(PropId.CHECKED),
                            onClick = onTap,
                            label = label,
                            modifier = m,
                            enabled = enabled,
                        )
                    } else if (isMaterialAlertCross) {
                        Box(
                            buttonModifier
                                .defaultMinSize(minWidth = 32.dp, minHeight = 32.dp)
                                .clip(CircleShape)
                                .clickable(enabled = enabled, role = Role.Button, onClick = onTap)
                                .padding(4.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            CompositionLocalProvider(
                                LocalContentColor provides MaterialTheme.colorScheme.onSurfaceVariant,
                            ) {
                                children()
                            }
                        }
                    } else if (isMaterialAlertAction) {
                        val actionColor = if (isDangerStyledButton) {
                            MaterialTheme.colorScheme.error
                        } else {
                            MaterialTheme.colorScheme.primary
                        }
                        val isFullWidthAction = "kit-confirm-wide" in classes &&
                            "alert-dialog-footer" in parentClasses &&
                            (parent?.children?.size ?: 0) == 1
                        TextButton(
                            onClick = onTap,
                            modifier = buttonModifier.defaultMinSize(minWidth = 48.dp, minHeight = 40.dp),
                            enabled = enabled,
                            shape = RoundedCornerShape(20.dp),
                            colors = ButtonDefaults.textButtonColors(
                                containerColor = Color.Transparent,
                                contentColor = actionColor,
                                disabledContainerColor = Color.Transparent,
                                disabledContentColor = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.38f),
                            ),
                            contentPadding = PaddingValues(horizontal = 12.dp, vertical = 10.dp),
                        ) {
                            val textContent: @Composable () -> Unit = {
                                Text(
                                    text = record.text.orEmpty(),
                                    style = MaterialTheme.typography.labelLarge,
                                    color = if (enabled) actionColor else MaterialTheme.colorScheme.onSurface.copy(alpha = 0.38f),
                                    maxLines = 1,
                                )
                            }
                            if (isFullWidthAction) {
                                Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.CenterEnd) {
                                    textContent()
                                }
                            } else {
                                textContent()
                            }
                        }
                    } else if ("att-open" in classes) {
                        val openBg = MaterialTheme.colorScheme.surface.copy(alpha = 0.94f)
                        val openShape = RoundedCornerShape(8.dp)
                        Box(
                            buttonModifier
                                .heightIn(min = 28.dp)
                                .clip(openShape)
                                .background(openBg, openShape)
                                .border(0.75.dp, MaterialTheme.colorScheme.outlineVariant, openShape)
                                .clickable(enabled = enabled, role = Role.Button, onClick = onTap)
                                .padding(horizontal = 10.dp, vertical = 4.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            CompositionLocalProvider(
                                LocalContentColor provides MaterialTheme.colorScheme.onSurface,
                            ) {
                                Text(
                                    text = record.text.orEmpty(),
                                    color = MaterialTheme.colorScheme.onSurface,
                                    fontSize = 12.sp,
                                    lineHeight = 16.sp,
                                    fontWeight = FontWeight.Medium,
                                    maxLines = 1,
                                )
                            }
                        }
                    } else if ("att-link" in classes) {
                        Box(
                            buttonModifier.clickable(enabled = enabled, role = Role.Button, onClick = onTap),
                            contentAlignment = Alignment.CenterStart,
                        ) {
                            Text(
                                text = record.text.orEmpty(),
                                color = MaterialTheme.colorScheme.primary,
                                fontSize = 12.sp,
                                lineHeight = 15.sp,
                                fontWeight = FontWeight.SemiBold,
                                textDecoration = TextDecoration.Underline,
                                maxLines = 1,
                            )
                        }
                    } else if (isTextLinkButton) {
                        Box(
                            buttonModifier.clickable(enabled = enabled, role = Role.Button, onClick = onTap),
                            contentAlignment = Alignment.CenterStart,
                        ) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(4.dp),
                            ) {
                                label()
                            }
                        }
                    } else if (styledButton) {
                        val isCalendarDay = "calendar-month-day" in classes
                        val isBubblePill = "bubble-pill" in classes
                        val isMenuItemButton = insideMenuPopup ||
                            "menu-item" in classes ||
                            "select-option" in classes ||
                            "kit-menu-checkable" in classes ||
                            "kit-combo-row" in classes ||
                            "picker-option" in classes
                        val buttonPadding = when {
                            isCalendarDay -> PaddingValues(0.dp)
                            isCalendarPickerOption -> PaddingValues(horizontal = 2.dp, vertical = 6.dp)
                            isMaterialTimeSegment -> PaddingValues(horizontal = 12.dp, vertical = 2.dp)
                            isBubblePill -> PaddingValues(horizontal = 8.dp, vertical = 4.dp)
                            isMenuItemButton && isMaterial -> PaddingValues(horizontal = 12.dp, vertical = 10.dp)
                            keepPalette -> appearance.paddingInsets.toPaddingValues()
                            appearance.paddingInsets.isNonZero -> {
                                if (hasVisibleButtonText && hasVisibleSurface) {
                                    PaddingValues(
                                        start = appearance.paddingInsets.start.coerceAtLeast(14f).dp,
                                        top = appearance.paddingInsets.top.coerceAtLeast(8f).dp,
                                        end = appearance.paddingInsets.end.coerceAtLeast(14f).dp,
                                        bottom = appearance.paddingInsets.bottom.coerceAtLeast(8f).dp,
                                    )
                                } else if (!hasVisibleButtonText) {
                                    PaddingValues(4.dp)
                                } else {
                                    appearance.paddingInsets.toPaddingValues()
                                }
                            }
                            hasVisibleButtonText && hasVisibleSurface -> PaddingValues(horizontal = 14.dp, vertical = 8.dp)
                            hasVisibleButtonText -> PaddingValues(horizontal = 8.dp, vertical = 6.dp)
                            else -> PaddingValues(0.dp)
                        }
                        val isToolbarMenuTrigger = "dropdown-size" in classes ||
                            "dropdown-options" in classes ||
                            classes.any { it.startsWith("dropdown-size") || it.startsWith("dropdown-options") } ||
                            (name != null && (name.contains("dropdown-size") || name.contains("dropdown-options")))
                        val showMenuChevron = "menu-trigger" in classes &&
                            record.children.isEmpty() &&
                            !isToolbarMenuTrigger &&
                            ("select-trigger" in classes || "picker-field" in classes || classes.any { it.startsWith("select-") })
                        val showMenuCheck = appearance.menuCheckedSymbol != null && record.flag(PropId.CHECKED)
                        val minButtonHeight = when {
                            isCalendarDay || "att-remove" in classes || "att-retry-image" in classes || "att-retry-file" in classes -> 0.dp
                            isCalendarPickerOption -> 36.dp
                            isMaterialTimeSegment -> 48.dp
                            isBubblePill -> 26.dp
                            isMenuItemButton && isMaterial -> 44.dp
                            "picker-tile" in classes -> 20.dp
                            keepPalette -> (appearance.minHeight ?: 0f).dp
                            hasVisibleButtonText && hasVisibleSurface -> 38.dp
                            compactGlyphButton -> 28.dp
                            else -> 24.dp
                        }
                        val minButtonWidth = when {
                            isCalendarDay || "att-remove" in classes || "att-retry-image" in classes || "att-retry-file" in classes -> 0.dp
                            isMaterialTimeSegment -> 56.dp
                            "picker-tile" in classes -> 20.dp
                            keepPalette -> (appearance.minWidth ?: 0f).dp
                            compactGlyphButton -> 28.dp
                            else -> 0.dp
                        }
                        val effectivePadding = if (compactGlyphButton && !keepPalette) PaddingValues(4.dp) else buttonPadding
                        val buttonClipShape = if (isDismissButton) CircleShape else shape
                        val buttonAlign = if (isMenuItemButton || appearance.justifyContent == "start") {
                            Alignment.CenterStart
                        } else {
                            Alignment.Center
                        }
                        val clickableBoxMod = if ("context-trigger" in classes) {
                            @OptIn(ExperimentalFoundationApi::class)
                            buttonModifier
                                .defaultMinSize(minWidth = minButtonWidth, minHeight = minButtonHeight)
                                .clip(buttonClipShape)
                                .combinedClickable(
                                    enabled = enabled,
                                    role = buttonRole,
                                    onClick = onTap,
                                    onLongClick = {
                                        val rawValue = record.props[PropId.VALUE]?.label.orEmpty()
                                        bridge.send(EventId.TAP, id, "context:$rawValue")
                                    },
                                )
                                .padding(effectivePadding)
                        } else {
                            buttonModifier
                                .defaultMinSize(minWidth = minButtonWidth, minHeight = minButtonHeight)
                                .clip(buttonClipShape)
                                .clickable(enabled = enabled, role = buttonRole, onClick = onTap)
                                .padding(effectivePadding)
                        }
                        val exactTouchTarget = "kit-number-suffix-btn" in classes ||
                            "kit-ig-compact-btn" in classes ||
                            "kit-ig-icon-btn" in classes
                        val buttonBox: @Composable () -> Unit = {
                            Box(
                                clickableBoxMod,
                                contentAlignment = buttonAlign,
                            ) {
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                                ) {
                                    if (showMenuCheck) {
                                        val checkTint = resolvedButtonForeground ?: LocalContentColor.current
                                        CompositionLocalProvider(LocalContentColor provides checkTint) {
                                            DefaultEweIcon("check", Modifier.size(14.dp))
                                        }
                                    }
                                    label()
                                    if (showMenuChevron) {
                                        val chevronTint = resolvedButtonForeground
                                            ?: MaterialTheme.colorScheme.onSurfaceVariant
                                        CompositionLocalProvider(LocalContentColor provides chevronTint) {
                                            DefaultEweIcon("chevron-down", Modifier.size(14.dp))
                                        }
                                    }
                                }
                            }
                        }
                        if (exactTouchTarget) {
                            val baseViewConfig = LocalViewConfiguration.current
                            val exactTouchViewConfig = remember(baseViewConfig) {
                                object : ViewConfiguration by baseViewConfig {
                                    override val minimumTouchTargetSize: DpSize = DpSize.Zero
                                }
                            }
                            CompositionLocalProvider(LocalViewConfiguration provides exactTouchViewConfig) {
                                buttonBox()
                            }
                        } else {
                            buttonBox()
                        }
                    } else when (record.kind) {
                        NodeKind.DESTRUCTIVE_BUTTON -> DestructiveButton(onTap, buttonModifier, enabled, label)
                        NodeKind.TOOLBAR_BUTTON -> ToolbarButton(onTap, buttonModifier, enabled, label)
                        NodeKind.CANCEL_BUTTON -> CancelButton(onTap, buttonModifier, enabled, label)
                        NodeKind.SUBMIT_BUTTON -> SubmitButton(onTap, buttonModifier, enabled, label)
                        NodeKind.CHECKMARK_BUTTON -> CheckmarkButton(record, record.flag(PropId.CHECKED), onTap)
                        else -> Button(
                            onClick = onTap,
                            modifier = buttonModifier.defaultMinSize(minHeight = 38.dp),
                            enabled = enabled,
                            contentPadding = PaddingValues(horizontal = 14.dp, vertical = 8.dp),
                        ) { label() }
                    }
                }
                NodeKind.SEARCH_INPUT -> SearchInput(record, bridge, m, enabled)
                NodeKind.TEXT_INPUT -> {
                    val name = record.props[PropId.ID]?.label
                    val serverValue = record.props[PropId.VALUE]?.label.orEmpty()
                    val placeholderText = record.props[PropId.PLACEHOLDER]?.label.orEmpty()
                    val settledTick = LocalTextChangeSettledTick.current
                    var value by remember(record.renderIdentity) {
                        mutableStateOf(formInputs?.draft(name) ?: serverValue)
                    }
                    var lastServerValue by remember(record.renderIdentity) {
                        mutableStateOf(serverValue)
                    }
                    LaunchedEffect(serverValue, settledTick) {
                        if (!bridge.hasPendingTextChange(name) && serverValue != lastServerValue) {
                            lastServerValue = serverValue
                            if (value != serverValue) {
                                value = serverValue
                            }
                        }
                    }
                    DisposableEffect(formInputs, record, serverValue) {
                        formInputs?.fields?.set(record) { value }
                        onDispose { formInputs?.fields?.remove(record) }
                    }
                    val inputColor = appearance.foreground ?: MaterialTheme.colorScheme.onSurface
                    val hintColor = appearance.placeholderColor ?: MaterialTheme.colorScheme.onSurfaceVariant
                    val textStyle = (appearance.font ?: MaterialTheme.typography.bodyMedium).copy(
                        color = if (enabled) inputColor else inputColor.copy(alpha = 0.5f),
                        fontSize = appearance.fontSize?.sp
                            ?: (appearance.font ?: MaterialTheme.typography.bodyMedium).fontSize,
                    )
                    val hasOwnChrome = (appearance.background != null && appearance.background.alpha > 0f) ||
                        appearance.border != null
                    val parentHasChrome = parent != null &&
                        NodeAppearance(parent, style, dark, narrow).let { pa ->
                            (pa.background != null && pa.background.alpha > 0f) || pa.border != null
                        }
                    val explicitHeightDp = EweTheme.length(appearance.height.orEmpty())?.dp
                        ?: appearance.minHeight?.takeIf { it > 0f }?.dp
                    val compactInput = explicitHeightDp != null && explicitHeightDp < 30.dp
                    val focusOnUpdate = "focus-on-update" in classes
                    val isOtpHiddenInput = "otp-hidden-input" in classes
                    val updateFocusRequester = remember(record.renderIdentity) { FocusRequester() }
                    LaunchedEffect(record.renderIdentity, serverValue, focusOnUpdate, enabled) {
                        if (focusOnUpdate && enabled) {
                            runCatching { updateFocusRequester.requestFocus() }
                        }
                    }
                    var fieldModifier = (if (compactInput) m else m.defaultMinSize(minHeight = 36.dp))
                        .focusRequester(updateFocusRequester)
                    if (!hasOwnChrome && !parentHasChrome) {
                        fieldModifier = fieldModifier
                            .background(MaterialTheme.colorScheme.surfaceContainerLow, RoundedCornerShape(6.dp))
                            .border(1.dp, MaterialTheme.colorScheme.outlineVariant, RoundedCornerShape(6.dp))
                    }
                    if (isOtpHiddenInput) {
                        BasicTextField(
                            value = TextFieldValue(text = value, selection = TextRange(value.length)),
                            onValueChange = { next ->
                                val updated = next.text
                                value = updated
                                formInputs?.setDraft(name, updated)
                                bridge.send(EventId.CHANGE, id, updated)
                            },
                            modifier = fieldModifier,
                            enabled = enabled,
                            singleLine = true,
                            textStyle = textStyle,
                            cursorBrush = SolidColor(MaterialTheme.colorScheme.primary),
                            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                            keyboardActions =
                                KeyboardActions(onDone = { bridge.send(EventId.SUBMIT, id, value) }),
                        )
                    } else BasicTextField(
                        value = value,
                        onValueChange = {
                            value = it
                            formInputs?.setDraft(name, it)
                            bridge.send(EventId.CHANGE, id, it)
                        },
                        modifier = fieldModifier,
                        enabled = enabled,
                        singleLine = true,
                        textStyle = textStyle,
                        cursorBrush = SolidColor(MaterialTheme.colorScheme.primary),
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                        keyboardActions =
                            KeyboardActions(onDone = { bridge.send(EventId.SUBMIT, id, value) }),
                        decorationBox = { innerTextField ->
                            val innerPad = when {
                                compactInput -> PaddingValues(horizontal = 8.dp, vertical = 2.dp)
                                appearance.paddingInsets.isNonZero -> PaddingValues(
                                    start = appearance.paddingInsets.start.coerceAtLeast(8f).dp,
                                    top = appearance.paddingInsets.top.coerceAtLeast(4f).dp,
                                    end = appearance.paddingInsets.end.coerceAtLeast(8f).dp,
                                    bottom = appearance.paddingInsets.bottom.coerceAtLeast(4f).dp,
                                )
                                else -> PaddingValues(horizontal = 10.dp, vertical = 6.dp)
                            }
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(innerPad),
                                contentAlignment = Alignment.CenterStart,
                            ) {
                                if (value.isEmpty() && placeholderText.isNotEmpty()) {
                                    Text(
                                        placeholderText,
                                        style = textStyle.copy(color = hintColor),
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                                innerTextField()
                            }
                        },
                    )
                }
                NodeKind.TOGGLE -> {
                    val title = record.text
                    val description = label ?: title
                    val checked = record.flag(PropId.CHECKED)
                    val toggleChange: (Boolean) -> Unit = { bridge.send(EventId.CHANGE, id, checked = it) }
                    var semantics: Modifier = Modifier
                    if (name != null) semantics = semantics.testTag(name).semantics { testTagsAsResourceId = true }
                    if (description != null) semantics = semantics.semantics { contentDescription = description }
                    Row(m, horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically) {
                        if (title != null) {
                            Text(
                                title,
                                Modifier
                                    .weight(1f, fill = false)
                                    .clickable(enabled = enabled) { toggleChange(!checked) }
                                    .clearAndSetSemantics {},
                                color = appearance.foreground ?: Color.Unspecified,
                            )
                        }
                        if (isMaterial) {
                            Switch(
                                checked = checked,
                                onCheckedChange = toggleChange,
                                modifier = semantics,
                                enabled = enabled,
                                thumbContent = if (checked) {
                                    {
                                        CompositionLocalProvider(LocalContentColor provides MaterialTheme.colorScheme.primary) {
                                            DefaultEweIcon("check", Modifier.size(14.dp))
                                        }
                                    }
                                } else {
                                    null
                                },
                            )
                        } else {
                            GpuiSwitch(
                                checked = checked,
                                enabled = enabled,
                                dark = dark,
                                modifier = semantics,
                                onCheckedChange = toggleChange,
                            )
                        }
                    }
                }
                NodeKind.CHECKBOX -> {
                    val title = record.text?.takeIf { it.isNotEmpty() }
                        ?: if ("checkbox-show-label" in classes) label?.takeIf { it.isNotEmpty() } else null
                    val description = label ?: title
                    val state = record.checkboxState
                    val toggleCheckbox: () -> Unit = {
                        bridge.send(EventId.CHANGE, id, checked = state != ToggleableState.On)
                    }
                    var semantics: Modifier = Modifier.commandFocus(record, name, enabled)
                    if (name != null) {
                        semantics = semantics.testTag(name).semantics { testTagsAsResourceId = true }
                    }
                    if (description != null) {
                        semantics = semantics.semantics { contentDescription = description }
                    }
                    val sizedDp = when {
                        "checkbox-xsmall" in classes -> 12.dp
                        "checkbox-small" in classes -> 14.dp
                        "checkbox-medium" in classes -> 16.dp
                        "checkbox-large" in classes -> 18.dp
                        else -> null
                    }
                    val isMaterialBox = isMaterial
                    Row(m, horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically) {
                        if (sizedDp != null || !isMaterialBox) {
                            SizedCheckbox(
                                state = state,
                                boxSize = sizedDp ?: 18.dp,
                                enabled = enabled,
                                isMaterial = isMaterialBox,
                                dark = dark,
                                modifier = semantics,
                                onClick = toggleCheckbox,
                            )
                        } else {
                            TriStateCheckbox(
                                state = state,
                                onClick = toggleCheckbox,
                                modifier = semantics,
                                enabled = enabled,
                            )
                        }
                        if (title != null) {
                            Text(
                                title,
                                Modifier
                                    .clickable(enabled = enabled, onClick = toggleCheckbox)
                                    .clearAndSetSemantics {},
                                color = appearance.foreground ?: LocalContentColor.current,
                                fontSize = appearance.fontSize?.sp ?: androidx.compose.ui.unit.TextUnit.Unspecified,
                            )
                        }
                    }
                }
                NodeKind.RADIO ->
                    RadioControl(record, bridge, appearance, enabled, name, label, m, children)
                NodeKind.TOGGLE_BUTTON ->
                    ToggleButtonControl(record, bridge, appearance, enabled, m, children)
                NodeKind.TEXTAREA ->
                    TextAreaControl(record, bridge, formInputs, appearance, classes, enabled, m)
                NodeKind.TOOLBAR ->
                    ToolbarControl(record, appearance, spacing, m, children)
                NodeKind.SLIDER ->
                    if (isLayoutSplitter(classes)) {
                        val isVerticalSplitter = "layout-splitter-vertical" in classes ||
                            record.props[PropId.AXIS]?.label == "Vertical"
                        val splitterColor = appearance.border
                            ?: appearance.background?.takeIf { it.alpha > 0f }
                            ?: MaterialTheme.colorScheme.outlineVariant
                        if (isVerticalSplitter) {
                            Box(
                                Modifier
                                    .width(1.dp)
                                    .heightIn(min = 24.dp)
                                    .background(splitterColor),
                            )
                        } else {
                            Box(
                                Modifier
                                    .fillMaxWidth()
                                    .height(1.dp)
                                    .background(splitterColor),
                            )
                        }
                    } else {
                        SliderControl(record, bridge, enabled, m)
                    }
                NodeKind.SELECT ->
                    SelectControl(record, bridge, enabled, verticalArrangement, m, children)
                NodeKind.COMBOBOX ->
                    ComboboxControl(record, bridge, formInputs, enabled, verticalArrangement, m, children)
                NodeKind.COMMAND ->
                    CommandControl(record, bridge, appearance, enabled, verticalArrangement, m, children)
                NodeKind.RANGE_SLIDER ->
                    RangeSliderControl(record, store, bridge, enabled, m)
                NodeKind.LIST, NodeKind.INSET_LIST ->
                    InsetList(record.children, m, spacing, scroll) { RenderNode(store, bridge, it, style) }
                NodeKind.SCROLL -> {
                    val verticalScrollKey = name?.let { "$it:v" }
                    val horizontalScrollKey = name?.let { "$it:h" }
                    val isBothScroll = "scrollbar-both" in classes
                    val isHorizontalScroll = !(narrow && "kit-calendar-scroll" in classes) && (
                        appearance.scrollHorizontal ||
                            record.props[PropId.AXIS]?.label == "Horizontal"
                        )
                    val hasExplicitHeight = record.props[PropId.HEIGHT] != null ||
                        appearance.height != null ||
                        "diff-frame" in classes ||
                        "editor-diff-revision" in classes
                    val boundedMod = if (LocalInsideVerticalScroll.current &&
                        record.props[PropId.HEIGHT] == null && appearance.height == null &&
                        (isBothScroll || "diff-frame" in classes || "editor-diff-revision" in classes)
                    ) {
                        m.heightIn(max = 512.dp)
                    } else {
                        m
                    }
                    if (isBothScroll && LocalInsideVerticalScroll.current && !hasExplicitHeight) {
                        Column(
                            boundedMod.horizontalScroll(
                                rememberPersistedScrollState(horizontalScrollKey),
                                enabled = scroll,
                            ),
                        ) {
                            CompositionLocalProvider(LocalInsideHorizontalScroll provides true) {
                                children()
                            }
                        }
                    } else if (isBothScroll) {
                        Column(
                            boundedMod
                                .verticalScroll(
                                    rememberPersistedScrollState(verticalScrollKey),
                                    enabled = scroll,
                                )
                                .horizontalScroll(
                                    rememberPersistedScrollState(horizontalScrollKey),
                                    enabled = scroll,
                                ),
                        ) {
                            CompositionLocalProvider(
                                LocalInsideVerticalScroll provides true,
                                LocalInsideHorizontalScroll provides true,
                            ) {
                                children()
                            }
                        }
                    } else if (isHorizontalScroll) {
                        val hScrollState = rememberPersistedScrollState(horizontalScrollKey)
                        val scrollRowMod = if (appearance.fillWidth || "att-row" in classes) {
                            m.fillMaxWidth().horizontalScroll(hScrollState, enabled = scroll)
                        } else {
                            m.horizontalScroll(hScrollState, enabled = scroll)
                        }
                        Row(
                            scrollRowMod,
                            horizontalArrangement = Arrangement.spacedBy(gap, Alignment.Start),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            CompositionLocalProvider(LocalInsideHorizontalScroll provides true) {
                                children()
                            }
                        }
                    } else if (LocalInsideVerticalScroll.current && !hasExplicitHeight) {
                        Column(m) { children() }
                    } else {
                        Column(
                            boundedMod.verticalScroll(
                                rememberPersistedScrollState(verticalScrollKey),
                                enabled = scroll,
                            ),
                        ) {
                            CompositionLocalProvider(LocalInsideVerticalScroll provides true) {
                                children()
                            }
                        }
                    }
                }
                NodeKind.SPACER -> Spacer(m)
                NodeKind.MODAL -> {
                    ModalComponent.Render(record, store, bridge, appearance, m, children)
                }
                NodeKind.BOTTOM_SHEET -> {
                    BottomSheetComponent.Render(m) {
                        BottomSheetComponent.Children(record.children.mapNotNull(store::record)) { node ->
                            RenderNode(store, bridge, node.id, style)
                        }
                    }
                }
                NodeKind.OVERLAY -> if (bindings.any { it.dialog }) Box(m) { children() }
                    else OverlayComponent.Render(m, children)
                else ->
                    Column(m) {
                        Text("Unsupported node ${record.kind}")
                        children()
                    }
            }
    }
    val display: @Composable () -> Unit = {
        if (bindings.any { it.transition }) AnimatedVisibility(visible = !hidden) { content() }
        else content()
    }
    val dismiss = {
        findCancelAction(record, store::record)?.let {
            bridge.send(EventId.TAP, it.id, it.props[PropId.VALUE]?.label.orEmpty())
        }
        Unit
    }
    if (record.kind == NodeKind.CONFIRMATION_DIALOG) {
        ConfirmationDialog(record.children.mapNotNull(store::record), m, dismiss) { RenderNode(store, bridge, it.id, style) }
    } else if (bindings.any { it.dialog }) {
        var open by remember(record) { mutableStateOf(true) }
        val allowDismiss = bindings.any { it.dismiss }
        if (open)
            Dialog(
                onDismissRequest = {
                    if (allowDismiss) {
                        val cancel = findCancelAction(record, store::record)
                        if (cancel != null) {
                            bridge.send(EventId.TAP, cancel.id, cancel.props[PropId.VALUE]?.label.orEmpty())
                        } else {
                            open = false
                        }
                    }
                },
                properties = androidx.compose.ui.window.DialogProperties(
                    usePlatformDefaultWidth = false,
                    dismissOnBackPress = allowDismiss,
                    dismissOnClickOutside = allowDismiss,
                ),
            ) {
                Surface(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 24.dp)
                        .widthIn(max = 420.dp),
                    shape = if (isMaterial) RoundedCornerShape(28.dp) else RoundedCornerShape(8.dp),
                    color = if (isMaterial) {
                        MaterialTheme.colorScheme.surfaceContainerHigh
                    } else {
                        appearance.background ?: MaterialTheme.colorScheme.surface
                    },
                    tonalElevation = if (isMaterial) 6.dp else 0.dp,
                    shadowElevation = if (isMaterial) 12.dp else 0.dp,
                    border = if (isMaterial) null else BorderStroke(
                        1.dp,
                        appearance.border ?: MaterialTheme.colorScheme.outlineVariant,
                    ),
                ) {
                    Box(Modifier.padding(if (isMaterial) 24.dp else 20.dp)) { display() }
                }
            }
    } else display()
}


/** Resolved border color, per-edge widths in dp, and stroke style. */
internal data class BorderSpec(
    val color: Color,
    val top: Float,
    val bottom: Float,
    val left: Float,
    val right: Float,
    val dashed: Boolean,
) {
    val hasVisibleEdge: Boolean
        get() = top > 0f || bottom > 0f || left > 0f || right > 0f

    val isUniform: Boolean
        get() = top == bottom && top == left && top == right

    companion object {
        /** Resolve border widths and style from node appearance values. */
        fun fromAppearance(appearance: NodeAppearance): BorderSpec? {
            val color = appearance.border?.takeIf { it.alpha > 0.01f } ?: return null
            val hasPerEdge = appearance.borderTopWidth != null ||
                appearance.borderBottomWidth != null ||
                appearance.borderLeftWidth != null ||
                appearance.borderRightWidth != null
            val fallback = appearance.borderWidth ?: if (hasPerEdge) 0f else 2f
            val spec = BorderSpec(
                color = color,
                top = (appearance.borderTopWidth ?: fallback).coerceAtLeast(0f),
                bottom = (appearance.borderBottomWidth ?: fallback).coerceAtLeast(0f),
                left = (appearance.borderLeftWidth ?: fallback).coerceAtLeast(0f),
                right = (appearance.borderRightWidth ?: fallback).coerceAtLeast(0f),
                dashed = appearance.borderStyle == "dashed",
            )
            return spec.takeIf { it.hasVisibleEdge }
        }
    }
}

/** Apply uniform, per-edge, solid, or dashed borders to a modifier. */
internal fun Modifier.eweBorder(spec: BorderSpec, shape: Shape): Modifier {
    if (!spec.hasVisibleEdge) return this
    if (spec.isUniform && !spec.dashed) {
        return border(spec.top.dp, spec.color, shape)
    }
    return drawWithContent {
        drawContent()
        fun dashEffect(strokePx: Float): PathEffect? {
            if (!spec.dashed) return null
            val dash = (strokePx * 3f).coerceAtLeast(6.dp.toPx())
            val gap = (strokePx * 2f).coerceAtLeast(4.dp.toPx())
            return PathEffect.dashPathEffect(floatArrayOf(dash, gap), 0f)
        }
        if (spec.isUniform) {
            val strokePx = spec.top.dp.toPx()
            if (strokePx > 0f) {
                val half = strokePx / 2f
                val insetWidth = (size.width - strokePx).coerceAtLeast(0f)
                val insetHeight = (size.height - strokePx).coerceAtLeast(0f)
                val outline = shape.createOutline(Size(insetWidth, insetHeight), layoutDirection, this)
                translate(left = half, top = half) {
                    drawOutline(
                        outline = outline,
                        color = spec.color,
                        style = Stroke(width = strokePx, pathEffect = dashEffect(strokePx)),
                    )
                }
            }
            return@drawWithContent
        }
        if (spec.top > 0f) {
            val w = spec.top.dp.toPx()
            val y = w / 2f
            drawLine(spec.color, Offset(0f, y), Offset(size.width, y), strokeWidth = w, pathEffect = dashEffect(w))
        }
        if (spec.bottom > 0f) {
            val w = spec.bottom.dp.toPx()
            val y = size.height - w / 2f
            drawLine(spec.color, Offset(0f, y), Offset(size.width, y), strokeWidth = w, pathEffect = dashEffect(w))
        }
        if (spec.left > 0f) {
            val w = spec.left.dp.toPx()
            val x = w / 2f
            drawLine(spec.color, Offset(x, 0f), Offset(x, size.height), strokeWidth = w, pathEffect = dashEffect(w))
        }
        if (spec.right > 0f) {
            val w = spec.right.dp.toPx()
            val x = size.width - w / 2f
            drawLine(spec.color, Offset(x, 0f), Offset(x, size.height), strokeWidth = w, pathEffect = dashEffect(w))
        }
    }
}

@Composable
internal fun StyledLabel(
    record: NodeRecord,
    appearance: NodeAppearance,
    enabled: Boolean,
    singleLine: Boolean = false,
    overrideColor: Color? = null,
    overrideFontSize: Float? = null,
) {
    val language = LocalRenderLanguage.current
    val text = appearance.buttonSymbol ?: record.text.orEmpty()
    // Android reads the language from a span on the text, independent of the font style.
    val spokenText = remember(text, language) {
        if (language == null || text.isEmpty()) AnnotatedString(text)
        else AnnotatedString(text, SpanStyle(localeList = LocaleList(language)))
    }
    Text(
        spokenText,
        color = if (enabled) overrideColor ?: appearance.foreground ?: Color.Unspecified else Color.Unspecified,
        style = appearance.font ?: LocalTextStyle.current,
        fontSize = (overrideFontSize ?: appearance.fontSize)?.sp ?: androidx.compose.ui.unit.TextUnit.Unspecified,
        fontWeight = appearance.fontWeight,
        fontFamily = appearance.fontFamily,
        letterSpacing = appearance.letterSpacing?.sp ?: androidx.compose.ui.unit.TextUnit.Unspecified,
        lineHeight = appearance.lineHeight?.sp ?: androidx.compose.ui.unit.TextUnit.Unspecified,
        textAlign = appearance.textAlign,
        textDecoration = if (appearance.underline == true) TextDecoration.Underline else null,
        maxLines = if (singleLine) 1 else Int.MAX_VALUE,
        softWrap = !singleLine,
        overflow = if (singleLine) TextOverflow.Ellipsis else TextOverflow.Clip,
    )
}

internal fun resolvePopupDismissTarget(
    popup: NodeRecord,
    store: NodeStore,
    classes: List<String>,
    anchorId: String?,
): NodeRecord? {
    fun resolveTapNode(node: NodeRecord?): NodeRecord? {
        if (node == null || !node.flag(PropId.ENABLED, true)) return null
        if (node.actions[EventId.TAP] != null) return node
        val queue = ArrayDeque<NodeRecord>()
        node.children.mapNotNull(store::record).forEach(queue::addLast)
        while (queue.isNotEmpty()) {
            val current = queue.removeFirst()
            if (current.kind == NodeKind.BUTTON &&
                current.actions[EventId.TAP] != null &&
                current.flag(PropId.ENABLED, true)
            ) {
                return current
            }
            current.children.mapNotNull(store::record).forEach(queue::addLast)
        }
        return null
    }
    val anchorNode = anchorId?.let { targetId ->
        store.nodes.firstOrNull { it.props[PropId.ID]?.label == targetId }
    }
    val anchorTap = resolveTapNode(anchorNode)
    val siblingMenuTrigger = popup.parent?.let(store::record)?.children
        ?.asSequence()
        ?.mapNotNull(store::record)
        ?.filter { it !== popup }
        ?.mapNotNull(::resolveTapNode)
        ?.firstOrNull()
    return when {
        "dismiss-on-trigger" in classes && anchorTap != null -> anchorTap
        else -> resolveTapNode(findCancelAction(popup, store::record))
            ?: resolveTapNode(findDismissButton(popup, store::record))
            ?: anchorTap
            ?: siblingMenuTrigger
    }
}

private fun findDismissButton(node: NodeRecord, lookup: (UInt) -> NodeRecord?): NodeRecord? {
    val queue = ArrayDeque<NodeRecord>()
    queue.addLast(node)
    while (queue.isNotEmpty()) {
        val current = queue.removeFirst()
        if (current.kind == NodeKind.BUTTON) {
            val id = current.props[PropId.ID]?.label.orEmpty()
            val cls = current.props[PropId.UTILITY_CLASSES]?.label.orEmpty()
            if ("dismiss" in cls || "close" in id.lowercase() || "dismiss" in id.lowercase()) {
                return current
            }
        }
        current.children.mapNotNull(lookup).forEach(queue::addLast)
    }
    return null
}

private fun reorderCarouselControls(nodes: List<NodeRecord>): List<NodeRecord> {
    val prev = nodes.filter {
        val c = it.props[PropId.UTILITY_CLASSES]?.label.orEmpty()
        "carousel-arrow-left" in c || "carousel-arrow-top" in c || "carousel-previous" in c
    }
    val next = nodes.filter {
        val c = it.props[PropId.UTILITY_CLASSES]?.label.orEmpty()
        "carousel-arrow-right" in c || "carousel-arrow-bottom" in c || "carousel-next" in c
    }
    val middle = nodes.filter { it !in prev && it !in next }
    return prev + middle + next
}

private fun joinedButtonShape(classes: List<String>, radius: Float, isMaterial: Boolean = false): Shape? {
    val isExpressiveSplit = isMaterial && (
        "split-trigger" in classes ||
            "button-demo-primary" in classes ||
            "button-demo-default" in classes ||
            "button-demo-ghost" in classes ||
            "button-demo-secondary" in classes
        )
    if (isExpressiveSplit) {
        return when {
            "joined-left" in classes -> RoundedCornerShape(topStart = 20.dp, bottomStart = 20.dp, topEnd = 4.dp, bottomEnd = 4.dp)
            "joined-right" in classes && "split-expanded" in classes -> CircleShape
            "joined-right" in classes -> RoundedCornerShape(topStart = 4.dp, bottomStart = 4.dp, topEnd = 20.dp, bottomEnd = 20.dp)
            else -> null
        }
    }
    val r = radius.dp
    return when {
        "joined-left" in classes -> RoundedCornerShape(topStart = r, bottomStart = r, topEnd = 0.dp, bottomEnd = 0.dp)
        "joined-right" in classes -> RoundedCornerShape(topStart = 0.dp, bottomStart = 0.dp, topEnd = r, bottomEnd = r)
        "joined-center" in classes || "joined-middle" in classes -> RectangleShape
        "joined-top" in classes -> RoundedCornerShape(topStart = r, topEnd = r, bottomStart = 0.dp, bottomEnd = 0.dp)
        "joined-bottom" in classes -> RoundedCornerShape(topStart = 0.dp, topEnd = 0.dp, bottomStart = r, bottomEnd = r)
        else -> null
    }
}

private data class ForwardedChildLayout(
    val position: String?,
    val top: Float?,
    val right: Float?,
    val bottom: Float?,
    val left: Float?,
    val flexGrow: Float?,
)

private fun forwardedChildLayout(
    child: NodeRecord,
    store: NodeStore,
    style: ScreenStyle,
    dark: Boolean,
    narrow: Boolean,
): ForwardedChildLayout {
    val own = NodeAppearance(child, style, dark, narrow)
    val childClasses = child.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
    if (child.kind != NodeKind.STACK || "button-with-content" !in childClasses) {
        return ForwardedChildLayout(own.position, own.top, own.right, own.bottom, own.left, own.flexGrow)
    }
    val childNodes = child.children.mapNotNull(store::record)
    val trigger = childNodes.firstOrNull { node ->
        (node.kind == NodeKind.BUTTON || node.kind == NodeKind.CANCEL_BUTTON) &&
            node.props[PropId.UTILITY_CLASSES]?.label?.split(' ')?.contains("button-with-content-trigger") == true
    } ?: childNodes.firstOrNull { it.kind == NodeKind.BUTTON || it.kind == NodeKind.CANCEL_BUTTON }
    if (trigger == null) {
        return ForwardedChildLayout(own.position, own.top, own.right, own.bottom, own.left, own.flexGrow)
    }
    val trig = NodeAppearance(trigger, style, dark, narrow)
    return ForwardedChildLayout(
        position = own.position ?: trig.position,
        top = own.top ?: trig.top,
        right = own.right ?: trig.right,
        bottom = own.bottom ?: trig.bottom,
        left = own.left ?: trig.left,
        flexGrow = own.flexGrow ?: trig.flexGrow,
    )
}

private fun BoxScope.absoluteOverlayModifier(layout: ForwardedChildLayout): Modifier {
    val base = when (layout.position) {
        "absolute-fill" -> Modifier.matchParentSize()
        "absolute-bottom" -> Modifier.align(Alignment.BottomStart)
        "absolute-end" -> Modifier.align(Alignment.TopEnd)
        "absolute-start", "absolute-top-start" -> Modifier.align(Alignment.TopStart)
        "absolute-bottom-end" -> Modifier.align(Alignment.BottomEnd)
        "toast" -> Modifier.align(Alignment.BottomEnd).padding(16.dp)
        else -> Modifier
    }
    val offsetX = when (layout.position) {
        "absolute-end", "absolute-bottom-end", "toast" -> -(layout.right ?: 0f)
        else -> layout.left ?: 0f
    }
    val offsetY = when (layout.position) {
        "absolute-bottom", "absolute-bottom-end", "toast" -> -(layout.bottom ?: 0f)
        else -> layout.top ?: 0f
    }
    return if (offsetX != 0f || offsetY != 0f) base.offset(x = offsetX.dp, y = offsetY.dp) else base
}

internal fun shouldHideTouchClass(classes: List<String>): Boolean =
    "desktop-overlay-trigger" in classes ||
        "hover-tooltip" in classes ||
        "toast-expire" in classes ||
        ("hover-only" in classes && "notification-close" !in classes && "att-remove-anchor" !in classes)

internal fun isFloatingNotificationContainer(classes: List<String>, position: String?): Boolean =
    position == "toast" ||
        "notification-stack" in classes ||
        "notification-layer" in classes ||
        "toast-layer" in classes ||
        "kit-notification-layer" in classes ||
        "notification-region" in classes ||
        "alert-dialog-notification" in classes ||
        "notification-banner" in classes

internal fun parseToastAutoDismissMs(classes: List<String>, fallbackMs: Long): Long {
    val parsed = classes.firstNotNullOfOrNull { token ->
        if (token.startsWith("toast-auto-ms-")) {
            token.removePrefix("toast-auto-ms-").toLongOrNull()
        } else {
            null
        }
    }
    return (parsed ?: fallbackMs).coerceAtLeast(0L)
}

internal fun isLayoutSplitter(classes: List<String>): Boolean =
    classes.any { it.startsWith("layout-splitter") }

@Composable
private fun ColorWheelCanvas(
    drawing: DrawingSpec,
    valueText: String?,
    contentDescription: String?,
    modifier: Modifier,
    onSelect: (String) -> Unit,
) {
    val parsed = remember(valueText) {
        val parts = valueText?.split(',')
        if (parts != null && parts.size == 2) {
            val h = parts[0].trim().toFloatOrNull()
            val s = parts[1].trim().toFloatOrNull()
            if (h != null && s != null) Pair(((h % 360f) + 360f) % 360f, s.coerceIn(0f, 100f)) else null
        } else null
    }
    var isDragging by remember { mutableStateOf(false) }
    var lastSent by remember { mutableStateOf<String?>(null) }
    var hue by remember { mutableStateOf(parsed?.first ?: 0f) }
    var sat by remember { mutableStateOf(parsed?.second ?: 0f) }
    LaunchedEffect(parsed, isDragging) {
        if (!isDragging && parsed != null) {
            hue = parsed.first
            sat = parsed.second
            lastSent = "${kotlin.math.round(parsed.first).toInt()},${kotlin.math.round(parsed.second).toInt()}"
        }
    }

    fun updateAt(offset: Offset, size: IntSize) {
        val w = size.width.toFloat()
        val h = size.height.toFloat()
        if (w <= 0f || h <= 0f) return
        val maxR = 0.48f
        val rawDx = (offset.x / w) - 0.5f
        val rawDy = (offset.y / h) - 0.5f
        val dist = kotlin.math.hypot(rawDx.toDouble(), rawDy.toDouble()).toFloat()
        val clamped = minOf(dist, maxR)
        val scale = if (dist > 1e-6f) clamped / dist else 0f
        val dx = rawDx * scale
        val dy = rawDy * scale
        val nextHue = (((Math.toDegrees(kotlin.math.atan2(dy.toDouble(), dx.toDouble())) + 90.0) % 360.0 + 360.0) % 360.0).toFloat()
        val nextSat = ((clamped / maxR) * 100f).coerceIn(0f, 100f)
        hue = nextHue
        sat = nextSat
        val payload = "${kotlin.math.round(nextHue).toInt()},${kotlin.math.round(nextSat).toInt()}"
        if (payload != lastSent) {
            lastSent = payload
            onSelect(payload)
        }
    }

    val insideVerticalScroll = LocalInsideVerticalScroll.current
    val interactiveMod = modifier
        .let { if (contentDescription != null) it.semantics { this.contentDescription = contentDescription } else it }
        .scrollSafePointerInput(
            insideVerticalScroll,
            yieldVerticalDrag = insideVerticalScroll,
            horizontalOnly = false,
            onTap = { offset -> updateAt(offset, size) },
            onDragStart = { offset ->
                isDragging = true
                updateAt(offset, size)
            },
            onDrag = { position -> updateAt(position, size) },
            onDragEnd = { isDragging = false },
        )

    Canvas(interactiveMod) {
        val side = minOf(size.width, size.height)
        if (side <= 0f) return@Canvas
        val center = Offset(size.width / 2f, size.height / 2f)
        val radius = side * 0.48f
        // Sweep gradient starts at 3 o'clock (0 deg); rotate colors so 12 o'clock (-90 deg) is red (0 deg hue).
        val stops = (0..12).map { i ->
            val deg = ((i * 30f) + 90f) % 360f
            Color.hsv(deg, 1f, 1f)
        }
        drawCircle(
            brush = Brush.sweepGradient(colors = stops, center = center),
            radius = radius,
            center = center,
        )
        drawCircle(
            brush = Brush.radialGradient(
                colors = listOf(Color.White, Color.White.copy(alpha = 0f)),
                center = center,
                radius = radius,
            ),
            radius = radius,
            center = center,
        )
        val angleRad = Math.toRadians((hue - 90f).toDouble())
        val distPx = (sat / 100f) * radius
        val tx = center.x + (distPx * kotlin.math.cos(angleRad)).toFloat()
        val ty = center.y + (distPx * kotlin.math.sin(angleRad)).toFloat()
        val thumbCenter = Offset(tx, ty)
        val thumbRadius = side * 0.056f
        drawCircle(color = Color.hsv(hue, sat / 100f, 1f), radius = thumbRadius, center = thumbCenter)
        drawCircle(color = Color.White, radius = thumbRadius, center = thumbCenter, style = Stroke(width = 2.5.dp.toPx()))
        drawCircle(color = Color(0x47000000), radius = thumbRadius + 1.25.dp.toPx(), center = thumbCenter, style = Stroke(width = 1.dp.toPx()))
    }
}

private fun collectChartReadings(store: NodeStore, canvasNode: NodeRecord): Map<String, String> {
    var scope: NodeRecord? = canvasNode.parent?.let(store::record)
    var depth = 0
    while (scope != null && depth < 8) {
        val cls = scope.props[PropId.UTILITY_CLASSES]?.label.orEmpty()
        if ("explorer-chart-case" in cls) break
        if (scope.children.any { cid ->
                store.record(cid)?.props?.get(PropId.UTILITY_CLASSES)?.label?.contains("chart-readings") == true
            }
        ) {
            break
        }
        scope = scope.parent?.let(store::record)
        depth++
    }
    val root = scope ?: return emptyMap()
    val out = LinkedHashMap<String, String>()
    fun walk(node: NodeRecord) {
        if (node.id != canvasNode.id && node.children.isEmpty()) {
            val id = node.props[PropId.ID]?.label
            val txt = node.text?.trim()
            if (!id.isNullOrEmpty() && !txt.isNullOrEmpty()) {
                out[id] = txt
            }
        }
        for (cid in node.children) {
            store.record(cid)?.let(::walk)
        }
    }
    walk(root)
    return out
}

/** Keep chart net lines and plot grid rules legible on Light and Dark cards. */
internal fun ensureGridContrast(color: Color, dark: Boolean, isRadar: Boolean): Color {
    val bgR = if (dark) 36f else 234f
    val bgG = if (dark) 36f else 235f
    val bgB = if (dark) 41f else 240f
    val r = color.red * 255f
    val g = color.green * 255f
    val b = color.blue * 255f
    val a = color.alpha
    val compR = r * a + bgR * (1f - a)
    val compG = g * a + bgG * (1f - a)
    val compB = b * a + bgB * (1f - a)
    val bgLuma = 0.2126f * bgR + 0.7152f * bgG + 0.0722f * bgB
    val blendedLuma = 0.2126f * compR + 0.7152f * compG + 0.0722f * compB
    val signedDelta = if (dark) blendedLuma - bgLuma else bgLuma - blendedLuma
    return if (isRadar) {
        if (signedDelta >= 38f) color
        else if (dark) Color(244, 244, 247, 92) else Color(71, 85, 105, 92)
    } else {
        if (signedDelta >= 22f) color
        else if (dark) Color(244, 244, 247, 46) else Color(71, 85, 105, 46)
    }
}

@Composable
private fun DrawingCanvas(
    drawing: DrawingSpec,
    contentDescription: String?,
    modifier: Modifier,
    overrideColor: Color? = null,
    appearance: NodeAppearance? = null,
    classes: Set<String> = emptySet(),
    readings: Map<String, String> = emptyMap(),
    dark: Boolean = isSystemInDarkTheme(),
) {
    val interactive = drawing.marks.size > 1 && "icon" !in classes && "decorative-icon" !in classes
    var selectedMark by remember(drawing) { mutableStateOf<Triple<String, String, Offset>?>(null) }
    val areaFade = "area-fade" in classes
    val sharedX = "shared-x-guide" in classes
    val rowGuide = "row-guide" in classes
    val colGuide = "column-guide" in classes
    val spokeGuide = "spoke-guide" in classes
    val flowGuide = "flow-guide" in classes

    fun resolveLabel(markName: String): String {
        return readings["$markName-tooltip"] ?: readings[markName] ?: markName
    }

    fun markCenter(commands: List<DrawingStep>): Offset? {
        var minX = 1f
        var minY = 1f
        var maxX = 0f
        var maxY = 0f
        var hasPt = false
        for (cmd in commands) {
            val pt = when (cmd) {
                is DrawingStep.Move -> Offset(cmd.x, cmd.y)
                is DrawingStep.Line -> Offset(cmd.x, cmd.y)
                is DrawingStep.Cubic -> Offset(cmd.x, cmd.y)
                DrawingStep.Close -> null
            }
            if (pt != null) {
                hasPt = true
                if (pt.x < minX) minX = pt.x
                if (pt.y < minY) minY = pt.y
                if (pt.x > maxX) maxX = pt.x
                if (pt.y > maxY) maxY = pt.y
            }
        }
        return if (hasPt) Offset((minX + maxX) / 2f, (minY + maxY) / 2f) else null
    }

    fun nearestMark(tap: Offset, width: Float, height: Float, density: Float): Triple<String, String, Offset>? {
        if (width <= 0f || height <= 0f) return null
        val il = ((appearance?.plotInsetLeft ?: 0f) * density).coerceAtMost(width)
        val insetTop = ((appearance?.plotInsetTop ?: 0f) * density).coerceAtMost(height)
        val ib = (appearance?.plotInsetBottom ?: 0f) * density
        val aw = (width - il).coerceAtLeast(1f)
        val ah = (height - insetTop - ib).coerceAtLeast(1f)
        val scaleX: Float
        val scaleY: Float
        val offsetX: Float
        val offsetY: Float
        if (drawing.fit == DrawingFit.Contain) {
            val side = minOf(aw, ah)
            scaleX = side
            scaleY = side
            offsetX = il + (aw - side) / 2f
            offsetY = insetTop + (ah - side) / 2f
        } else {
            scaleX = aw
            scaleY = ah
            offsetX = il
            offsetY = insetTop
        }
        val nx = (tap.x - offsetX) / scaleX.coerceAtLeast(1f)
        val ny = (tap.y - offsetY) / scaleY.coerceAtLeast(1f)
        val hasMatchingReading = drawing.marks.any { m ->
            m.name in readings || "${m.name}-tooltip" in readings
        }
        var best: Triple<String, String, Offset>? = null
        var bestDist = Float.POSITIVE_INFINITY
        for (mark in drawing.marks) {
            if ("-ring-" in mark.name || "-axis-" in mark.name || mark.name.endsWith("-stroke")) continue
            if (hasMatchingReading && mark.name !in readings && "${mark.name}-tooltip" !in readings) continue
            val center = markCenter(mark.commands) ?: continue
            val dist = when {
                spokeGuide -> {
                    val a1 = kotlin.math.atan2((ny - 0.5f).toDouble(), (nx - 0.5f).toDouble())
                    val a2 = kotlin.math.atan2((center.y - 0.5f).toDouble(), (center.x - 0.5f).toDouble())
                    (1.0 - kotlin.math.cos(a1 - a2)).toFloat()
                }
                sharedX || colGuide -> kotlin.math.abs(nx - center.x)
                rowGuide -> kotlin.math.abs(ny - center.y)
                else -> {
                    val dx = nx - center.x
                    val dy = ny - center.y
                    dx * dx + dy * dy
                }
            }
            if (dist < bestDist) {
                bestDist = dist
                best = Triple(mark.name, resolveLabel(mark.name), center)
            }
        }
        return best
    }

    val semanticText = listOfNotNull(contentDescription, selectedMark?.second?.replace('\n', ' '))
        .joinToString(" · ")
        .ifEmpty { null }
    val baseMod = if (semanticText != null) {
        modifier.semantics { this.contentDescription = semanticText }
    } else {
        modifier
    }
    val density = androidx.compose.ui.platform.LocalDensity.current.density
    val canvasMod = if (interactive) {
        baseMod.scrollSafePointerInput(
            drawing,
            readings,
            yieldVerticalDrag = true,
            horizontalOnly = true,
            onTap = { tap ->
                selectedMark = nearestMark(tap, size.width.toFloat(), size.height.toFloat(), density)
            },
            onDragStart = { start ->
                selectedMark = nearestMark(start, size.width.toFloat(), size.height.toFloat(), density)
            },
            onDrag = { position ->
                selectedMark = nearestMark(position, size.width.toFloat(), size.height.toFloat(), density)
            },
        )
    } else {
        baseMod
    }
    Box(canvasMod) {
        Canvas(Modifier.matchParentSize()) {
            val w = size.width
            val h = size.height
            if (w <= 0f || h <= 0f) return@Canvas
            val il = ((appearance?.plotInsetLeft ?: 0f) * density).coerceAtMost(w)
            val insetTop = ((appearance?.plotInsetTop ?: 0f) * density).coerceAtMost(h)
            val ib = (appearance?.plotInsetBottom ?: 0f) * density
            val aw = (w - il).coerceAtLeast(0f)
            val ah = (h - insetTop - ib).coerceAtLeast(0f)
            val scaleX: Float
            val scaleY: Float
            val offsetX: Float
            val offsetY: Float
            if (drawing.fit == DrawingFit.Contain) {
                val side = minOf(aw, ah)
                scaleX = side
                scaleY = side
                offsetX = il + (aw - side) / 2f
                offsetY = insetTop + (ah - side) / 2f
            } else {
                scaleX = aw
                scaleY = ah
                offsetX = il
                offsetY = insetTop
            }

            // 1. Paint background plot grid when configured in theme.
            val gridIntervals = appearance?.plotGridIntervals ?: 0
            val gridColor = appearance?.plotGridColor?.let { ensureGridContrast(it, dark, isRadar = false) }
            if (gridIntervals > 0 && gridColor != null) {
                val vertical = appearance.plotGridVertical
                val extent = if (vertical) scaleX else scaleY
                val gTop = appearance.plotGridTop * density
                val gBottom = appearance.plotGridBottom * density
                val spanLen = (extent - gTop - gBottom).coerceAtLeast(0f)
                val axisIdx = (appearance.plotGridAxis ?: gridIntervals).coerceIn(0, gridIntervals)
                val axisColor = (appearance.plotGridAxisColor ?: gridColor).let {
                    ensureGridContrast(it, dark, isRadar = false)
                }
                val dashEffect = if (appearance.plotGridDashed) {
                    PathEffect.dashPathEffect(floatArrayOf(4.dp.toPx(), 2.dp.toPx()), 0f)
                } else null
                for (i in 0..gridIntervals) {
                    if (i == gridIntervals && axisIdx in 1 until gridIntervals) continue
                    val pos = (gTop + spanLen * (i.toFloat() / gridIntervals)).coerceAtMost((extent - 1f).coerceAtLeast(0f))
                    val isAxis = i == axisIdx
                    val strokeColor = if (isAxis) axisColor else gridColor
                    val effect = if (!isAxis) dashEffect else null
                    if (vertical) {
                        drawLine(
                            color = strokeColor,
                            start = Offset(offsetX + pos, offsetY),
                            end = Offset(offsetX + pos, offsetY + scaleY),
                            strokeWidth = 1f,
                            pathEffect = effect,
                        )
                    } else {
                        drawLine(
                            color = strokeColor,
                            start = Offset(offsetX, offsetY + pos),
                            end = Offset(offsetX + scaleX, offsetY + pos),
                            strokeWidth = 1f,
                            pathEffect = effect,
                        )
                    }
                }
            }

            // 2. Paint marks with bar corners/gradients, area-fade, screen-space dots, and selection dimming.
            val shorter = minOf(scaleX, scaleY)
            val barCorners = appearance?.barCorners
            val barGradient = appearance?.barGradient
            val barRadiusPx = (appearance?.barRadius ?: 0f) * density
            val dotRadiusPx = appearance?.plotDotRadius?.let { it * density }
            val strokeOverridePx = appearance?.plotStrokeWidth?.let { it * density }
            val drawingGridColor = appearance?.drawingGridColor
            val selectedName = selectedMark?.first

            for (mark in drawing.marks) {
                if (mark.commands.isEmpty()) continue
                val isGrid = "-ring-" in mark.name || "-axis-" in mark.name
                val r = ((mark.colorRgba shr 24) and 0xFFu).toInt()
                val g = ((mark.colorRgba shr 16) and 0xFFu).toInt()
                val b = ((mark.colorRgba shr 8) and 0xFFu).toInt()
                val a = (mark.colorRgba and 0xFFu).toInt()
                var baseColor = when {
                    isGrid -> ensureGridContrast(drawingGridColor ?: Color(r, g, b, a), dark, isRadar = true)
                    overrideColor != null -> overrideColor.copy(alpha = (a / 255f) * overrideColor.alpha)
                    else -> Color(r, g, b, a)
                }
                if (selectedName != null && (colGuide || rowGuide) && mark.strokeWidth <= 0f && mark.name != selectedName) {
                    baseColor = baseColor.copy(alpha = baseColor.alpha * 0.55f)
                }

                // Screen-space circular dot aspect.
                if (dotRadiusPx != null && dotRadiusPx > 0f && mark.strokeWidth <= 0f && mark.commands.size == 13) {
                    val center = markCenter(mark.commands)
                    if (center != null) {
                        drawCircle(
                            color = baseColor,
                            radius = dotRadiusPx,
                            center = Offset(offsetX + center.x * scaleX, offsetY + center.y * scaleY),
                        )
                        continue
                    }
                }

                // Rounded bar corners / capped 30dp bar gradients fast path.
                if (mark.strokeWidth <= 0f && (barCorners != null || barGradient != null)) {
                    var minX = Float.POSITIVE_INFINITY
                    var minY = Float.POSITIVE_INFINITY
                    var maxX = Float.NEGATIVE_INFINITY
                    var maxY = Float.NEGATIVE_INFINITY
                    for (cmd in mark.commands) {
                        val pt = when (cmd) {
                            is DrawingStep.Move -> Offset(offsetX + cmd.x * scaleX, offsetY + cmd.y * scaleY)
                            is DrawingStep.Line -> Offset(offsetX + cmd.x * scaleX, offsetY + cmd.y * scaleY)
                            is DrawingStep.Cubic -> Offset(offsetX + cmd.x * scaleX, offsetY + cmd.y * scaleY)
                            DrawingStep.Close -> null
                        }
                        if (pt != null) {
                            if (pt.x < minX) minX = pt.x
                            if (pt.y < minY) minY = pt.y
                            if (pt.x > maxX) maxX = pt.x
                            if (pt.y > maxY) maxY = pt.y
                        }
                    }
                    if (minX.isFinite() && maxX > minX && maxY > minY) {
                        var bx = minX
                        var by = minY
                        var bw = maxX - minX
                        var bh = maxY - minY
                        if (barGradient != null) {
                            val cap = 30.dp.toPx()
                            if (barGradient == "down") {
                                val c = bh.coerceAtMost(cap)
                                by += (bh - c) / 2f
                                bh = c
                            } else {
                                val c = bw.coerceAtMost(cap)
                                bx += (bw - c) / 2f
                                bw = c
                            }
                            val rad = barRadiusPx.coerceAtMost(minOf(bw, bh) / 2f)
                            val brush = when (barGradient) {
                                "across" -> Brush.horizontalGradient(
                                    colors = listOf(baseColor, baseColor.copy(alpha = baseColor.alpha * 0.7f)),
                                    startX = bx,
                                    endX = bx + bw,
                                )
                                "down" -> Brush.verticalGradient(
                                    colors = listOf(baseColor, baseColor.copy(alpha = baseColor.alpha * 0.7f)),
                                    startY = by,
                                    endY = by + bh,
                                )
                                else -> Brush.linearGradient(
                                    colors = listOf(baseColor, appearance?.barEndColor ?: baseColor),
                                    start = Offset(bx, by + bh),
                                    end = Offset(bx + bw, by),
                                )
                            }
                            drawRoundRect(
                                brush = brush,
                                topLeft = Offset(bx, by),
                                size = androidx.compose.ui.geometry.Size(bw, bh),
                                cornerRadius = CornerRadius(rad, rad),
                            )
                            continue
                        } else {
                            val rad = barRadiusPx.coerceAtMost(minOf(bw, bh) / 2f)
                            drawRoundRect(
                                color = baseColor,
                                topLeft = Offset(bx, by),
                                size = androidx.compose.ui.geometry.Size(bw, bh),
                                cornerRadius = CornerRadius(rad, rad),
                            )
                            if (barCorners == "top" && rad > 0f && bh > rad) {
                                drawRect(
                                    color = baseColor,
                                    topLeft = Offset(bx, by + bh - rad),
                                    size = androidx.compose.ui.geometry.Size(bw, rad),
                                )
                            }
                            continue
                        }
                    }
                }

                // General vector mark path.
                val path = Path()
                for (cmd in mark.commands) {
                    when (cmd) {
                        is DrawingStep.Move -> path.moveTo(offsetX + cmd.x * scaleX, offsetY + cmd.y * scaleY)
                        is DrawingStep.Line -> path.lineTo(offsetX + cmd.x * scaleX, offsetY + cmd.y * scaleY)
                        is DrawingStep.Cubic -> path.cubicTo(
                            offsetX + cmd.controlX * scaleX,
                            offsetY + cmd.controlY * scaleY,
                            offsetX + cmd.nextControlX * scaleX,
                            offsetY + cmd.nextControlY * scaleY,
                            offsetX + cmd.x * scaleX,
                            offsetY + cmd.y * scaleY,
                        )
                        DrawingStep.Close -> path.close()
                    }
                }
                if (mark.strokeWidth <= 0f) {
                    if (areaFade && baseColor.alpha > 0f) {
                        drawPath(
                            path = path,
                            brush = Brush.verticalGradient(
                                colors = listOf(baseColor, baseColor.copy(alpha = 0f)),
                                startY = offsetY,
                                endY = offsetY + scaleY,
                            ),
                            style = Fill,
                        )
                    } else if (baseColor.alpha > 0f) {
                        drawPath(path, color = baseColor, style = Fill)
                    }
                } else {
                    val strokePx = strokeOverridePx ?: (mark.strokeWidth * shorter).coerceAtLeast(1f)
                    drawPath(
                        path,
                        color = baseColor,
                        style = Stroke(width = strokePx, cap = StrokeCap.Round, join = StrokeJoin.Round),
                    )
                }
            }

            // 3. Paint active selection guide (crosshair + marker halo).
            selectedMark?.let { (_, _, norm) ->
                val center = Offset(offsetX + norm.x * scaleX, offsetY + norm.y * scaleY)
                if (!spokeGuide && !flowGuide) {
                    drawLine(
                        color = Color(0x66737373),
                        start = Offset(center.x, offsetY),
                        end = Offset(center.x, offsetY + scaleY),
                        strokeWidth = 1f,
                        pathEffect = PathEffect.dashPathEffect(floatArrayOf(4.dp.toPx(), 2.dp.toPx()), 0f),
                    )
                }
                drawCircle(color = Color(0x382563EB), radius = 10.dp.toPx(), center = center)
                drawCircle(color = Color(0xFF2563EB), radius = 4.dp.toPx(), center = center)
            }
        }
        selectedMark?.let { (_, tooltipText, _) ->
            Surface(
                modifier = Modifier.align(Alignment.TopEnd).padding(6.dp),
                shape = RoundedCornerShape(6.dp),
                shadowElevation = 3.dp,
            ) {
                Column(modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp)) {
                    val lines = tooltipText.lines().filter { it.isNotBlank() }
                    lines.forEachIndexed { idx, line ->
                        Text(
                            text = line,
                            style = if (idx == 0) {
                                MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.SemiBold)
                            } else {
                                MaterialTheme.typography.labelSmall
                            },
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun SeparatorView(
    record: NodeRecord,
    classes: List<String>,
    appearance: NodeAppearance,
    isMaterial: Boolean,
    dark: Boolean,
    modifier: Modifier,
    hasLabel: Boolean,
    children: @Composable () -> Unit,
) {
    val vertical = "separator-vertical" in classes ||
        record.props[PropId.AXIS]?.label?.equals("vertical", ignoreCase = true) == true
    val dashed = "separator-dashed" in classes
    val lineColor = when {
        isMaterial -> {
            val custom = appearance.border?.takeIf { !it.isNeutral() }
            custom ?: MaterialTheme.colorScheme.outline.copy(alpha = 0.65f)
        }
        else -> appearance.border ?: if (dark) Color(0xFF5A5A66) else Color(0xFF9EA2B0)
    }
    if (vertical) {
        Column(
            modifier = modifier.defaultMinSize(minHeight = 12.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            SeparatorRule(vertical = true, dashed = dashed, color = lineColor, modifier = Modifier.weight(1f))
            if (hasLabel) {
                Box(modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp)) {
                    children()
                }
                SeparatorRule(vertical = true, dashed = dashed, color = lineColor, modifier = Modifier.weight(1f))
            }
        }
    } else {
        Row(
            modifier = modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            SeparatorRule(vertical = false, dashed = dashed, color = lineColor, modifier = Modifier.weight(1f))
            if (hasLabel) {
                Box(modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp)) {
                    children()
                }
                SeparatorRule(vertical = false, dashed = dashed, color = lineColor, modifier = Modifier.weight(1f))
            }
        }
    }
}

@Composable
private fun SeparatorRule(
    vertical: Boolean,
    dashed: Boolean,
    color: Color,
    modifier: Modifier = Modifier,
) {
    if (!dashed) {
        val sized = if (vertical) modifier.width(1.dp) else modifier.height(1.dp)
        Box(sized.background(color))
        return
    }
    val sized = if (vertical) modifier.width(1.dp) else modifier.height(1.dp)
    Canvas(sized) {
        val strokePx = 1.dp.toPx()
        val effect = PathEffect.dashPathEffect(floatArrayOf(4.dp.toPx(), 2.dp.toPx()), 0f)
        if (vertical) {
            val cx = size.width / 2f
            drawLine(
                color = color,
                start = Offset(cx, 0f),
                end = Offset(cx, size.height),
                strokeWidth = strokePx,
                pathEffect = effect,
            )
        } else {
            val cy = size.height / 2f
            drawLine(
                color = color,
                start = Offset(0f, cy),
                end = Offset(size.width, cy),
                strokeWidth = strokePx,
                pathEffect = effect,
            )
        }
    }
}

@Composable
private fun ProgressRingView(
    record: NodeRecord,
    appearance: NodeAppearance,
    modifier: Modifier,
    children: @Composable () -> Unit,
) {
    val percent = (record.props[PropId.VALUE]?.label?.toFloatOrNull() ?: 0f).coerceIn(0f, 100f)
    val trackColor = appearance.border
        ?: appearance.background?.takeIf { it.alpha > 0.01f }
        ?: MaterialTheme.colorScheme.outlineVariant.copy(alpha = 0.45f)
    val progressColor = appearance.foreground ?: appearance.accent ?: MaterialTheme.colorScheme.primary
    Box(
        modifier.defaultMinSize(minWidth = 20.dp, minHeight = 20.dp),
        contentAlignment = Alignment.Center,
    ) {
        Canvas(Modifier.matchParentSize()) {
            val strokePx = (minOf(size.width, size.height) * 0.14f).coerceIn(2.dp.toPx(), 6.dp.toPx())
            val inset = strokePx / 2f
            val arcSize = Size((size.width - strokePx).coerceAtLeast(0f), (size.height - strokePx).coerceAtLeast(0f))
            drawArc(
                color = trackColor,
                startAngle = 0f,
                sweepAngle = 360f,
                useCenter = false,
                topLeft = Offset(inset, inset),
                size = arcSize,
                style = Stroke(width = strokePx, cap = StrokeCap.Round),
            )
            if (percent > 0f) {
                drawArc(
                    color = progressColor,
                    startAngle = -90f,
                    sweepAngle = (percent / 100f) * 360f,
                    useCenter = false,
                    topLeft = Offset(inset, inset),
                    size = arcSize,
                    style = Stroke(width = strokePx, cap = StrokeCap.Round),
                )
            }
        }
        children()
    }
}

@Composable
private fun SpinnerRingView(modifier: Modifier, tint: Color) {
    val angle = if (ValueAnimator.areAnimatorsEnabled()) {
        val transition = rememberInfiniteTransition(label = "Spinner")
        transition.animateFloat(
            initialValue = 0f,
            targetValue = 360f,
            animationSpec = infiniteRepeatable(tween(900, easing = LinearEasing), RepeatMode.Restart),
            label = "SpinnerAngle",
        ).value
    } else 0f
    Canvas(modifier.defaultMinSize(minWidth = 16.dp, minHeight = 16.dp).rotate(angle)) {
        val strokePx = (minOf(size.width, size.height) * 0.14f).coerceIn(1.5.dp.toPx(), 3.5.dp.toPx())
        val inset = strokePx / 2f
        val arcSize = Size((size.width - strokePx).coerceAtLeast(0f), (size.height - strokePx).coerceAtLeast(0f))
        drawArc(
            color = tint.copy(alpha = 0.22f),
            startAngle = 0f,
            sweepAngle = 360f,
            useCenter = false,
            topLeft = Offset(inset, inset),
            size = arcSize,
            style = Stroke(width = strokePx, cap = StrokeCap.Round),
        )
        drawArc(
            color = tint,
            startAngle = -90f,
            sweepAngle = 270f,
            useCenter = false,
            topLeft = Offset(inset, inset),
            size = arcSize,
            style = Stroke(width = strokePx, cap = StrokeCap.Round),
        )
    }
}

@Composable
private fun BadgeContainerView(
    target: NodeRecord,
    indicator: NodeRecord,
    style: ScreenStyle,
    dark: Boolean,
    narrow: Boolean,
    modifier: Modifier,
    renderNode: @Composable (UInt, Modifier) -> Unit,
) {
    val indClasses = indicator.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
    val indAppearance = NodeAppearance(indicator, style, dark, narrow)
    val badgeColor = when {
        "badge-red" in indClasses -> Color(0xFFEF4444)
        "badge-green" in indClasses -> Color(0xFF22C55E)
        "badge-blue" in indClasses -> Color(0xFF3B82F6)
        "badge-cyan" in indClasses -> Color(0xFF06B6D4)
        "badge-yellow" in indClasses -> Color(0xFFEAB308)
        indAppearance.background != null && indAppearance.background.alpha > 0.01f -> indAppearance.background
        else -> Color(0xFFEF4444)
    }
    val surfaceColor = MaterialTheme.colorScheme.surface
    val isCount = "badge-count" in indClasses
    val isDot = "badge-dot" in indClasses
    val isIcon = "badge-icon" in indClasses
    val isOverlayIcon = isIcon && "badge-overlay" in indClasses
    val dotSize = when {
        "badge-xsmall" in indClasses -> 6.dp
        "badge-small" in indClasses -> 8.dp
        "badge-large" in indClasses -> 12.dp
        else -> 9.dp
    }
    val iconBadgeSize = when {
        "badge-xsmall" in indClasses -> 16.dp
        "badge-small" in indClasses -> 18.dp
        "badge-large" in indClasses -> 24.dp
        else -> 20.dp
    }
    val indName = indicator.props[PropId.ID]?.label
    val indLabel = indicator.props[PropId.A11Y_LABEL]?.label?.takeIf { it.isNotBlank() }
    val indSemantics: Modifier = if (indName != null) {
        Modifier.testTag(indName).semantics {
            testTagsAsResourceId = true
            if (indLabel != null) contentDescription = indLabel
        }
    } else if (indLabel != null) {
        Modifier.semantics { contentDescription = indLabel }
    } else {
        Modifier
    }
    if (isIcon && !isOverlayIcon) {
        Row(
            modifier,
            horizontalArrangement = Arrangement.spacedBy(4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            renderNode(target.id, Modifier)
            Box(
                Modifier
                    .size(iconBadgeSize)
                    .background(badgeColor, CircleShape)
                    .padding(3.dp)
                    .then(indSemantics),
                contentAlignment = Alignment.Center,
            ) {
                CompositionLocalProvider(LocalContentColor provides Color.White) {
                    indicator.children.forEach { childId -> renderNode(childId, Modifier.fillMaxSize()) }
                }
            }
        }
    } else {
        Box(modifier) {
            renderNode(target.id, Modifier)
            when {
                isCount -> {
                    Box(
                        Modifier
                            .align(Alignment.TopEnd)
                            .offset(x = 4.dp, y = (-4).dp)
                            .defaultMinSize(minWidth = 16.dp, minHeight = 16.dp)
                            .background(badgeColor, RoundedCornerShape(999.dp))
                            .border(1.5.dp, surfaceColor, RoundedCornerShape(999.dp))
                            .padding(horizontal = 4.dp, vertical = 1.dp)
                            .then(indSemantics),
                        contentAlignment = Alignment.Center,
                    ) {
                        Text(
                            indicator.text.orEmpty(),
                            color = Color.White,
                            fontSize = 10.sp,
                            lineHeight = 12.sp,
                            maxLines = 1,
                        )
                    }
                }
                isDot -> {
                    Box(
                        Modifier
                            .align(Alignment.TopEnd)
                            .offset(x = 2.dp, y = (-2).dp)
                            .size(dotSize)
                            .background(badgeColor, CircleShape)
                            .border(1.5.dp, surfaceColor, CircleShape)
                            .then(indSemantics),
                    )
                }
                isOverlayIcon -> {
                    Box(
                        Modifier
                            .align(Alignment.BottomEnd)
                            .offset(x = 2.dp, y = 2.dp)
                            .size(iconBadgeSize)
                            .background(badgeColor, CircleShape)
                            .border(1.5.dp, surfaceColor, CircleShape)
                            .padding(3.dp)
                            .then(indSemantics),
                        contentAlignment = Alignment.Center,
                    ) {
                        CompositionLocalProvider(LocalContentColor provides Color.White) {
                            indicator.children.forEach { childId -> renderNode(childId, Modifier.fillMaxSize()) }
                        }
                    }
                }
            }
        }
    }
}

private fun findCarouselAction(
    viewport: NodeRecord,
    store: NodeStore,
    roleClass: String,
): NodeRecord? {
    var root = viewport.parent?.let(store::record) ?: return null
    var cursor: NodeRecord? = root
    while (cursor != null) {
        val tokens = cursor.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
        if ("carousel-controls-x" in tokens || "carousel-controls-y" in tokens) {
            root = cursor
            break
        }
        if ("carousel-horizontal" in tokens || "carousel-vertical" in tokens) {
            root = cursor
            break
        }
        cursor = cursor.parent?.let(store::record)
    }
    val queue = ArrayDeque<NodeRecord>()
    queue.addLast(root)
    while (queue.isNotEmpty()) {
        val current = queue.removeFirst()
        val tokens = current.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
        if (current.id != root.id &&
            ("carousel-horizontal" in tokens || "carousel-vertical" in tokens)
        ) {
            continue
        }
        if (roleClass in tokens &&
            current.flag(PropId.ENABLED, true) &&
            EventId.TAP in current.actions
        ) {
            return current
        }
        current.children.mapNotNull(store::record).forEach(queue::addLast)
    }
    return null
}

@Composable
private fun CarouselViewportView(
    record: NodeRecord,
    store: NodeStore,
    bridge: EventBridge,
    classes: List<String>,
    nodes: List<NodeRecord>,
    shape: Shape,
    modifier: Modifier,
    renderNode: @Composable (UInt, Modifier) -> Unit,
) {
    val isVertical = "carousel-track-vertical" in classes
    val isRtl = LocalLayoutDirection.current == LayoutDirection.Rtl
    val position = classes.firstNotNullOfOrNull {
        if (it.startsWith("carousel-position-")) it.removePrefix("carousel-position-").toIntOrNull() else null
    } ?: 0
    val visible = (classes.firstNotNullOfOrNull {
        if (it.startsWith("carousel-visible-")) it.removePrefix("carousel-visible-").toIntOrNull() else null
    } ?: 1).coerceAtLeast(1)
    val trackGap = classes.firstNotNullOfOrNull {
        if (it.startsWith("carousel-gap-")) it.removePrefix("carousel-gap-").toFloatOrNull() else null
    } ?: 0f
    val maxStart = (nodes.size - visible).coerceAtLeast(0)
    val start = position.coerceIn(0, maxStart)
    val shown = nodes.drop(start).take(visible)
    val prevButton = findCarouselAction(record, store, "carousel-previous")
    val nextButton = findCarouselAction(record, store, "carousel-next")
    val latestPrev by rememberUpdatedState(prevButton)
    val latestNext by rememberUpdatedState(nextButton)
    val latestIsVertical by rememberUpdatedState(isVertical)
    val latestIsRtl by rememberUpdatedState(isRtl)
    Box(
        modifier
            .clip(shape)
            .pointerInput(record.id, isVertical, isRtl) {
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    val touchSlop = viewConfiguration.touchSlop
                    var totalX = 0f
                    var totalY = 0f
                    var locked: Boolean? = null
                    while (true) {
                        val event = awaitPointerEvent()
                        val change = event.changes.firstOrNull { it.id == down.id } ?: break
                        if (!change.pressed) {
                            break
                        }
                        val delta = change.position - change.previousPosition
                        totalX += delta.x
                        totalY += delta.y
                        if (locked == null) {
                            val absX = kotlin.math.abs(totalX)
                            val absY = kotlin.math.abs(totalY)
                            if (maxOf(absX, absY) >= touchSlop) {
                                val vertical = latestIsVertical
                                val primary = if (vertical) totalY else if (latestIsRtl) -totalX else totalX
                                val cross = if (vertical) totalX else totalY
                                val axisMatch = kotlin.math.abs(primary) > kotlin.math.abs(cross) ||
                                    (vertical && kotlin.math.abs(primary) == kotlin.math.abs(cross))
                                val target = if (primary < 0f) latestNext else latestPrev
                                if (!axisMatch || target == null) {
                                    locked = false
                                    break
                                }
                                locked = true
                                change.consume()
                            }
                        } else {
                            change.consume()
                        }
                    }
                    if (locked == true) {
                        val vertical = latestIsVertical
                        val primary = if (vertical) totalY else if (latestIsRtl) -totalX else totalX
                        val span = if (vertical) size.height.toFloat() else size.width.toFloat()
                        val threshold = maxOf(24f, minOf(64f, span * 0.2f))
                        if (kotlin.math.abs(primary) >= threshold) {
                            val target = if (primary < 0f) latestNext else latestPrev
                            if (target != null) {
                                bridge.send(
                                    EventId.TAP,
                                    target.id,
                                    target.props[PropId.VALUE]?.label.orEmpty(),
                                )
                            }
                        }
                    }
                }
            },
    ) {
        if (isVertical) {
            Column(
                Modifier.fillMaxSize(),
                verticalArrangement = Arrangement.spacedBy(trackGap.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                shown.forEach { slide ->
                    val slideMod = if (visible > 1) Modifier.weight(1f).fillMaxWidth() else Modifier.fillMaxSize()
                    renderNode(slide.id, slideMod)
                }
            }
        } else {
            Row(
                Modifier.fillMaxSize(),
                horizontalArrangement = Arrangement.spacedBy(trackGap.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                shown.forEach { slide ->
                    val slideMod = if (visible > 1) Modifier.weight(1f).fillMaxHeight() else Modifier.fillMaxSize()
                    renderNode(slide.id, slideMod)
                }
            }
        }
    }
}

@Composable
private fun GpuiSwitch(
    checked: Boolean,
    enabled: Boolean,
    dark: Boolean,
    modifier: Modifier,
    onCheckedChange: (Boolean) -> Unit,
) {
    val trackColor = when {
        checked && dark -> Color(0xFFFAFAFA)
        checked -> Color(0xFF171717)
        dark -> Color(0xFF3F3F46)
        else -> Color(0xFFE4E4E7)
    }
    val thumbColor = when {
        checked && dark -> Color(0xFF171717)
        else -> Color(0xFFFFFFFF)
    }
    Box(
        modifier = modifier
            .size(width = 36.dp, height = 20.dp)
            .alpha(if (enabled) 1f else 0.38f)
            .clip(CircleShape)
            .background(trackColor, CircleShape)
            .clickable(enabled = enabled, role = Role.Switch) { onCheckedChange(!checked) }
            .padding(2.dp),
        contentAlignment = if (checked) Alignment.CenterEnd else Alignment.CenterStart,
    ) {
        Box(
            Modifier
                .size(16.dp)
                .background(thumbColor, CircleShape),
        )
    }
}

@Composable
private fun SizedCheckbox(
    state: ToggleableState,
    boxSize: androidx.compose.ui.unit.Dp,
    enabled: Boolean,
    isMaterial: Boolean = true,
    dark: Boolean = false,
    modifier: Modifier,
    onClick: () -> Unit,
) {
    val checked = state == ToggleableState.On || state == ToggleableState.Indeterminate
    val activeFill = when {
        isMaterial -> MaterialTheme.colorScheme.primary
        dark -> Color(0xFFFAFAFA)
        else -> Color(0xFF171717)
    }
    val activeGlyph = when {
        isMaterial -> MaterialTheme.colorScheme.onPrimary
        dark -> Color(0xFF171717)
        else -> Color(0xFFFFFFFF)
    }
    val borderCol = when {
        checked -> activeFill
        isMaterial -> MaterialTheme.colorScheme.outline
        dark -> Color(0xFF52525B)
        else -> Color(0xFFD4D4D8)
    }
    Box(
        modifier
            .triStateToggleable(
                state = state,
                enabled = enabled,
                role = Role.Checkbox,
                onClick = onClick,
            )
            .size(boxSize)
            .alpha(if (enabled) 1f else 0.38f),
        contentAlignment = Alignment.Center,
    ) {
        Canvas(Modifier.fillMaxSize()) {
            val radius = (size.minDimension * 0.22f).coerceIn(2.dp.toPx(), 4.dp.toPx())
            val stroke = 1.5.dp.toPx()
            if (checked) {
                drawRoundRect(
                    color = activeFill,
                    cornerRadius = CornerRadius(radius, radius),
                )
                val glyphStroke = Stroke(
                    width = (size.minDimension * 0.14f).coerceIn(1.5.dp.toPx(), 2.5.dp.toPx()),
                    cap = StrokeCap.Round,
                    join = StrokeJoin.Round,
                )
                if (state == ToggleableState.On) {
                    val path = Path().apply {
                        moveTo(size.width * 0.22f, size.height * 0.52f)
                        lineTo(size.width * 0.42f, size.height * 0.72f)
                        lineTo(size.width * 0.78f, size.height * 0.30f)
                    }
                    drawPath(path, color = activeGlyph, style = glyphStroke)
                } else {
                    drawLine(
                        color = activeGlyph,
                        start = Offset(size.width * 0.24f, size.height * 0.50f),
                        end = Offset(size.width * 0.76f, size.height * 0.50f),
                        strokeWidth = glyphStroke.width,
                        cap = StrokeCap.Round,
                    )
                }
            } else {
                drawRoundRect(
                    color = borderCol,
                    topLeft = Offset(stroke / 2f, stroke / 2f),
                    size = Size(size.width - stroke, size.height - stroke),
                    cornerRadius = CornerRadius(radius, radius),
                    style = Stroke(width = stroke),
                )
            }
        }
    }
}

@Composable
private fun SdkArtworkCanvas(modifier: Modifier) {
    Canvas(modifier.background(Color.White)) {
        val w = size.width
        val h = size.height
        if (w <= 0f || h <= 0f) return@Canvas
        // Fit the 397x242 sdk.svg artwork centered inside the tile with clean padding.
        val vw = 397f
        val vh = 242f
        val scale = minOf(w / vw, h / vh) * 0.96f
        val ox = (w - vw * scale) / 2f
        val oy = (h - vh * scale) / 2f
        fun px(x: Float) = ox + x * scale
        fun py(y: Float) = oy + y * scale

        val gridColor = Color(0xFFB3C2D7)
        val gridStroke = (2.2f * scale).coerceAtLeast(0.6f)
        val dash = androidx.compose.ui.graphics.PathEffect.dashPathEffect(
            floatArrayOf(5.3f * scale, 5.3f * scale),
        )
        for (gy in floatArrayOf(27.4f, 107.7f, 130.4f, 208.8f)) {
            drawLine(gridColor, Offset(px(0f), py(gy)), Offset(px(395f), py(gy)), gridStroke, pathEffect = dash)
        }
        for (gx in floatArrayOf(42.5f, 367.7f)) {
            drawLine(gridColor, Offset(px(gx), py(2f)), Offset(px(gx), py(240f)), gridStroke, pathEffect = dash)
        }

        // Blue Python square (#1E94FF fill, #0076E0 stroke).
        val sqLeft = px(43.7f)
        val sqTop = py(28.0f)
        val sqW = 175.4f * scale
        val sqH = 180.8f * scale
        drawRect(Color(0xFF1E94FF), topLeft = Offset(sqLeft, sqTop), size = Size(sqW, sqH))
        drawRect(
            Color(0xFF0076E0),
            topLeft = Offset(sqLeft, sqTop),
            size = Size(sqW, sqH),
            style = Stroke(width = (3.25f * scale).coerceAtLeast(0.8f)),
        )

        // Yellow Rust circle (#FFD000 fill, #FFB800 stroke).
        val cX = px(274.9f)
        val cY = py(118.4f)
        val cR = 90.4f * scale
        drawCircle(Color(0xFFFFD000), radius = cR, center = Offset(cX, cY))
        drawCircle(
            Color(0xFFFFB800),
            radius = cR,
            center = Offset(cX, cY),
            style = Stroke(width = (3.25f * scale).coerceAtLeast(0.8f)),
        )

        // Overlapping darker blue lens (#007CEC) where the circle meets the square right edge.
        val lensPath = Path().apply {
            moveTo(px(220.3f), py(43.8f))
            lineTo(px(220.3f), py(193.1f))
            quadraticTo(px(176f), py(118.4f), px(220.3f), py(43.8f))
            close()
        }
        drawPath(lensPath, Color(0xFF007CEC))

        // White Python emblem inside the blue square.
        val pyCorner = CornerRadius(14f * scale, 14f * scale)
        drawRoundRect(
            Color.White,
            topLeft = Offset(px(106f), py(68f)),
            size = Size(48f * scale, 44f * scale),
            cornerRadius = pyCorner,
        )
        drawRoundRect(
            Color.White,
            topLeft = Offset(px(82f), py(92f)),
            size = Size(72f * scale, 44f * scale),
            cornerRadius = pyCorner,
        )
        drawRoundRect(
            Color.White,
            topLeft = Offset(px(106f), py(118f)),
            size = Size(70f * scale, 46f * scale),
            cornerRadius = pyCorner,
        )
        drawLine(
            Color(0xFF1E94FF),
            Offset(px(100f), py(115f)),
            Offset(px(158f), py(115f)),
            strokeWidth = (5f * scale).coerceAtLeast(1f),
        )
        drawCircle(Color(0xFF1E94FF), radius = (4.5f * scale).coerceAtLeast(1f), center = Offset(px(117f), py(79f)))
        drawCircle(Color(0xFF1E94FF), radius = (4.5f * scale).coerceAtLeast(1f), center = Offset(px(143f), py(152f)))

        // White Rust gear ring + R emblem inside the yellow circle.
        val gearR = 45f * scale
        drawCircle(
            Color.White,
            radius = gearR,
            center = Offset(cX, cY),
            style = Stroke(width = (9.5f * scale).coerceAtLeast(1.4f)),
        )
        val rStroke = (10f * scale).coerceAtLeast(1.4f)
        drawLine(Color.White, Offset(cX - 18f * scale, cY - 22f * scale), Offset(cX - 18f * scale, cY + 22f * scale), rStroke)
        drawLine(Color.White, Offset(cX - 24f * scale, cY - 20f * scale), Offset(cX + 12f * scale, cY - 20f * scale), rStroke)
        drawLine(Color.White, Offset(cX - 18f * scale, cY + 1f * scale), Offset(cX + 10f * scale, cY + 1f * scale), rStroke)
        drawLine(Color.White, Offset(cX + 10f * scale, cY - 20f * scale), Offset(cX + 14f * scale, cY - 9f * scale), rStroke)
        drawLine(Color.White, Offset(cX + 14f * scale, cY - 9f * scale), Offset(cX + 10f * scale, cY + 1f * scale), rStroke)
        drawLine(Color.White, Offset(cX + 4f * scale, cY + 1f * scale), Offset(cX + 20f * scale, cY + 22f * scale), rStroke)

        // Dimension callouts on the right (yellow top, black bottom).
        val calloutStroke = (2.2f * scale).coerceAtLeast(0.7f)
        drawLine(Color(0xFFFFD000), Offset(px(275.8f), py(27.5f)), Offset(px(368.1f), py(27.5f)), calloutStroke)
        drawCircle(Color(0xFFFFD000), radius = (4.3f * scale).coerceAtLeast(1f), center = Offset(px(368f), py(27.5f)))
        drawLine(Color.Black, Offset(px(367.5f), py(121.7f)), Offset(px(367.5f), py(211.3f)), calloutStroke)
        drawCircle(Color.Black, radius = (4.3f * scale).coerceAtLeast(1f), center = Offset(px(368f), py(209.4f)))
    }
}

@Composable
internal fun DefaultEweIcon(source: String, modifier: Modifier) {
    val lowerSource = source.lowercase()
    if (lowerSource.endsWith(".png") || lowerSource.endsWith(".jpg") ||
        lowerSource.endsWith(".jpeg") || lowerSource.endsWith(".webp")
    ) {
        val context = LocalContext.current
        val bitmap = remember(source) {
            val clean = source.removePrefix("/")
            val candidates = listOf(clean, "EweResources/$clean")
            candidates.firstNotNullOfOrNull { path ->
                runCatching {
                    context.assets.open(path).use { BitmapFactory.decodeStream(it) }
                }.getOrNull()
            }?.asImageBitmap()
        }
        if (bitmap != null) {
            Image(
                bitmap = bitmap,
                contentDescription = null,
                modifier = modifier,
                contentScale = LocalImageContentScale.current,
            )
        } else {
            Spacer(modifier)
        }
        return
    }
    val name = source.substringAfterLast('/').substringBeforeLast('.').lowercase()
    val tint = LocalContentColor.current
    val known = name in setOf(
        "chevron-down", "chevron-up", "chevron-right", "chevron-left",
        "chevrons-up-down", "arrow-right", "arrow-left", "check", "x", "close",
        "plus", "minus", "search", "button-search", "user", "shield", "help-circle", "circle-help",
        "settings", "gear", "eye", "inbox", "moon", "sun", "info", "alert-circle", "triangle-alert", "lock",
        "file-text", "refresh-cw", "ban", "loader", "loader-circle", "spinner", "circle-check", "play", "maximize",
        "heart", "bell", "star", "asterisk",
        "copy", "ellipsis", "calendar", "globe", "folder", "folder-open", "file", "frame", "sdk",
        "bot", "map", "book-open",
        "circle-user", "layout-dashboard", "palette", "square-terminal", "github",
        "external-link", "trending-up", "trending-down", "rotate-cw", "delete", "trash", "trash-2",
    )
    if (!known) {
        Spacer(modifier)
        return
    }
    if (name == "spinner" || name == "loader" || name == "loader-circle") {
        SpinnerRingView(modifier, tint)
        return
    }
    if (name == "sdk") {
        SdkArtworkCanvas(modifier)
        return
    }
    val canvasSize = if (LocalInsideMaterialAlertDialog.current && name != "x" && name != "close") {
        24.dp
    } else {
        14.dp
    }
    Box(
        modifier = modifier.defaultMinSize(minWidth = canvasSize, minHeight = canvasSize),
        contentAlignment = Alignment.Center,
    ) {
        Canvas(Modifier.size(canvasSize)) {
        val w = size.width
        val h = size.height
        val lineWidth = (minOf(w, h) * 0.13f).coerceIn(2f, 4.5f)
        val stroke = Stroke(
            width = (minOf(w, h) * 0.11f).coerceIn(1.5f, 3.5f),
            cap = StrokeCap.Round,
            join = StrokeJoin.Round,
        )
        fun seg(x1: Float, y1: Float, x2: Float, y2: Float) {
            drawLine(
                color = tint,
                start = Offset(w * x1, h * y1),
                end = Offset(w * x2, h * y2),
                strokeWidth = lineWidth,
                cap = StrokeCap.Round,
            )
        }
        fun path(block: Path.() -> Unit) {
            drawPath(Path().apply(block), color = tint, style = stroke)
        }
        when (name) {
            "chevron-down" -> {
                seg(0.25f, 0.38f, 0.50f, 0.63f)
                seg(0.50f, 0.63f, 0.75f, 0.38f)
            }
            "chevron-up" -> {
                seg(0.25f, 0.62f, 0.50f, 0.37f)
                seg(0.50f, 0.37f, 0.75f, 0.62f)
            }
            "chevron-right" -> {
                seg(0.38f, 0.25f, 0.63f, 0.50f)
                seg(0.63f, 0.50f, 0.38f, 0.75f)
            }
            "chevron-left" -> {
                seg(0.62f, 0.25f, 0.37f, 0.50f)
                seg(0.37f, 0.50f, 0.62f, 0.75f)
            }
            "chevrons-up-down" -> {
                seg(0.30f, 0.38f, 0.50f, 0.18f)
                seg(0.50f, 0.18f, 0.70f, 0.38f)
                seg(0.30f, 0.62f, 0.50f, 0.82f)
                seg(0.50f, 0.82f, 0.70f, 0.62f)
            }
            "arrow-right" -> {
                seg(0.22f, 0.50f, 0.78f, 0.50f)
                seg(0.52f, 0.25f, 0.78f, 0.50f)
                seg(0.78f, 0.50f, 0.52f, 0.75f)
            }
            "arrow-left" -> {
                seg(0.78f, 0.50f, 0.22f, 0.50f)
                seg(0.48f, 0.25f, 0.22f, 0.50f)
                seg(0.22f, 0.50f, 0.48f, 0.75f)
            }
            "check" -> {
                seg(0.22f, 0.52f, 0.42f, 0.72f)
                seg(0.42f, 0.72f, 0.78f, 0.30f)
            }
            "x", "close" -> {
                seg(0.28f, 0.28f, 0.72f, 0.72f)
                seg(0.72f, 0.28f, 0.28f, 0.72f)
            }
            "plus" -> {
                seg(0.50f, 0.22f, 0.50f, 0.78f)
                seg(0.22f, 0.50f, 0.78f, 0.50f)
            }
            "minus" -> {
                seg(0.22f, 0.50f, 0.78f, 0.50f)
            }
            "search", "button-search" -> {
                drawCircle(tint, radius = minOf(w, h) * 0.28f, center = Offset(w * 0.44f, h * 0.44f), style = stroke)
                seg(0.65f, 0.65f, 0.82f, 0.82f)
            }
            "user" -> {
                drawCircle(tint, radius = minOf(w, h) * 0.17f, center = Offset(w * 0.50f, h * 0.34f), style = stroke)
                path {
                    moveTo(w * 0.22f, h * 0.80f)
                    quadraticTo(w * 0.50f, h * 0.54f, w * 0.78f, h * 0.80f)
                }
            }
            "settings", "gear" -> {
                val r = minOf(w, h)
                drawCircle(tint, radius = r * 0.16f, center = Offset(w * 0.50f, h * 0.50f), style = stroke)
                drawCircle(tint, radius = r * 0.30f, center = Offset(w * 0.50f, h * 0.50f), style = stroke)
                for (i in 0 until 8) {
                    val angle = i * (Math.PI / 4.0)
                    val cos = kotlin.math.cos(angle).toFloat()
                    val sin = kotlin.math.sin(angle).toFloat()
                    drawLine(
                        color = tint,
                        start = Offset(w * 0.50f + cos * r * 0.30f, h * 0.50f + sin * r * 0.30f),
                        end = Offset(w * 0.50f + cos * r * 0.42f, h * 0.50f + sin * r * 0.42f),
                        strokeWidth = stroke.width,
                        cap = StrokeCap.Round,
                    )
                }
            }
            "eye" -> {
                path {
                    moveTo(w * 0.14f, h * 0.50f)
                    quadraticTo(w * 0.50f, h * 0.16f, w * 0.86f, h * 0.50f)
                    quadraticTo(w * 0.50f, h * 0.84f, w * 0.14f, h * 0.50f)
                    close()
                }
                drawCircle(tint, radius = minOf(w, h) * 0.13f, center = Offset(w * 0.50f, h * 0.50f), style = stroke)
            }
            "inbox" -> {
                path {
                    moveTo(w * 0.22f, h * 0.24f)
                    lineTo(w * 0.78f, h * 0.24f)
                    lineTo(w * 0.86f, h * 0.54f)
                    lineTo(w * 0.86f, h * 0.78f)
                    lineTo(w * 0.14f, h * 0.78f)
                    lineTo(w * 0.14f, h * 0.54f)
                    close()
                    moveTo(w * 0.14f, h * 0.54f)
                    lineTo(w * 0.36f, h * 0.54f)
                    lineTo(w * 0.42f, h * 0.64f)
                    lineTo(w * 0.58f, h * 0.64f)
                    lineTo(w * 0.64f, h * 0.54f)
                    lineTo(w * 0.86f, h * 0.54f)
                }
            }
            "moon" -> path {
                moveTo(w * 0.62f, h * 0.20f)
                quadraticTo(w * 0.24f, h * 0.26f, w * 0.26f, h * 0.56f)
                quadraticTo(w * 0.28f, h * 0.82f, w * 0.72f, h * 0.76f)
                quadraticTo(w * 0.48f, h * 0.68f, w * 0.48f, h * 0.46f)
                quadraticTo(w * 0.48f, h * 0.30f, w * 0.62f, h * 0.20f)
                close()
            }
            "sun" -> {
                val r = minOf(w, h)
                drawCircle(tint, radius = r * 0.19f, center = Offset(w * 0.50f, h * 0.50f), style = stroke)
                for (i in 0 until 8) {
                    val angle = i * (Math.PI / 4.0)
                    val cos = kotlin.math.cos(angle).toFloat()
                    val sin = kotlin.math.sin(angle).toFloat()
                    drawLine(
                        color = tint,
                        start = Offset(w * 0.50f + cos * r * 0.30f, h * 0.50f + sin * r * 0.30f),
                        end = Offset(w * 0.50f + cos * r * 0.42f, h * 0.50f + sin * r * 0.42f),
                        strokeWidth = stroke.width,
                        cap = StrokeCap.Round,
                    )
                }
            }
            "shield" -> path {
                moveTo(w * 0.50f, h * 0.16f)
                lineTo(w * 0.80f, h * 0.28f)
                lineTo(w * 0.76f, h * 0.58f)
                lineTo(w * 0.50f, h * 0.84f)
                lineTo(w * 0.24f, h * 0.58f)
                lineTo(w * 0.20f, h * 0.28f)
                close()
            }
            "lock" -> {
                drawRect(tint, topLeft = Offset(w * 0.24f, h * 0.46f), size = Size(w * 0.52f, h * 0.36f), style = stroke)
                path {
                    moveTo(w * 0.34f, h * 0.46f)
                    lineTo(w * 0.34f, h * 0.32f)
                    quadraticTo(w * 0.50f, h * 0.14f, w * 0.66f, h * 0.32f)
                    lineTo(w * 0.66f, h * 0.46f)
                }
            }
            "info" -> {
                drawCircle(tint, radius = minOf(w, h) * 0.36f, center = Offset(w * 0.50f, h * 0.50f), style = stroke)
                path {
                    moveTo(w * 0.50f, h * 0.34f)
                    lineTo(w * 0.50f, h * 0.35f)
                    moveTo(w * 0.50f, h * 0.46f)
                    lineTo(w * 0.50f, h * 0.66f)
                }
            }
            "file-text" -> path {
                moveTo(w * 0.26f, h * 0.16f)
                lineTo(w * 0.58f, h * 0.16f)
                lineTo(w * 0.76f, h * 0.34f)
                lineTo(w * 0.76f, h * 0.84f)
                lineTo(w * 0.26f, h * 0.84f)
                close()
                moveTo(w * 0.58f, h * 0.16f)
                lineTo(w * 0.58f, h * 0.34f)
                lineTo(w * 0.76f, h * 0.34f)
                moveTo(w * 0.36f, h * 0.50f)
                lineTo(w * 0.64f, h * 0.50f)
                moveTo(w * 0.36f, h * 0.66f)
                lineTo(w * 0.64f, h * 0.66f)
            }
            "refresh-cw" -> {
                drawArc(
                    color = tint,
                    startAngle = -50f,
                    sweepAngle = 290f,
                    useCenter = false,
                    topLeft = Offset(w * 0.20f, h * 0.20f),
                    size = Size(w * 0.60f, h * 0.60f),
                    style = stroke,
                )
                path {
                    moveTo(w * 0.78f, h * 0.18f)
                    lineTo(w * 0.78f, h * 0.38f)
                    lineTo(w * 0.58f, h * 0.38f)
                }
            }
            "ban" -> {
                drawCircle(tint, radius = minOf(w, h) * 0.36f, center = Offset(w * 0.50f, h * 0.50f), style = stroke)
                path {
                    moveTo(w * 0.26f, h * 0.26f)
                    lineTo(w * 0.74f, h * 0.74f)
                }
            }
            "circle-check" -> {
                drawCircle(tint, radius = minOf(w, h) * 0.36f, center = Offset(w * 0.50f, h * 0.50f), style = stroke)
                path {
                    moveTo(w * 0.34f, h * 0.52f)
                    lineTo(w * 0.46f, h * 0.64f)
                    lineTo(w * 0.68f, h * 0.38f)
                }
            }
            "play" -> path {
                moveTo(w * 0.32f, h * 0.22f)
                lineTo(w * 0.76f, h * 0.50f)
                lineTo(w * 0.32f, h * 0.78f)
                close()
            }
            "maximize" -> path {
                moveTo(w * 0.20f, h * 0.38f)
                lineTo(w * 0.20f, h * 0.20f)
                lineTo(w * 0.38f, h * 0.20f)
                moveTo(w * 0.62f, h * 0.20f)
                lineTo(w * 0.80f, h * 0.20f)
                lineTo(w * 0.80f, h * 0.38f)
                moveTo(w * 0.80f, h * 0.62f)
                lineTo(w * 0.80f, h * 0.80f)
                lineTo(w * 0.62f, h * 0.80f)
                moveTo(w * 0.38f, h * 0.80f)
                lineTo(w * 0.20f, h * 0.80f)
                lineTo(w * 0.20f, h * 0.62f)
            }
            "heart" -> path {
                moveTo(w * 0.50f, h * 0.78f)
                cubicTo(w * 0.16f, h * 0.56f, w * 0.16f, h * 0.24f, w * 0.36f, h * 0.24f)
                cubicTo(w * 0.44f, h * 0.24f, w * 0.50f, h * 0.32f, w * 0.50f, h * 0.36f)
                cubicTo(w * 0.50f, h * 0.32f, w * 0.56f, h * 0.24f, w * 0.64f, h * 0.24f)
                cubicTo(w * 0.84f, h * 0.24f, w * 0.84f, h * 0.56f, w * 0.50f, h * 0.78f)
                close()
            }
            "bell" -> path {
                moveTo(w * 0.24f, h * 0.66f)
                lineTo(w * 0.76f, h * 0.66f)
                moveTo(w * 0.30f, h * 0.66f)
                lineTo(w * 0.30f, h * 0.44f)
                quadraticTo(w * 0.30f, h * 0.22f, w * 0.50f, h * 0.22f)
                quadraticTo(w * 0.70f, h * 0.22f, w * 0.70f, h * 0.44f)
                lineTo(w * 0.70f, h * 0.66f)
                moveTo(w * 0.42f, h * 0.76f)
                quadraticTo(w * 0.50f, h * 0.84f, w * 0.58f, h * 0.76f)
            }
            "star" -> path {
                moveTo(w * 0.50f, h * 0.16f)
                lineTo(w * 0.60f, h * 0.39f)
                lineTo(w * 0.84f, h * 0.42f)
                lineTo(w * 0.66f, h * 0.58f)
                lineTo(w * 0.71f, h * 0.82f)
                lineTo(w * 0.50f, h * 0.70f)
                lineTo(w * 0.29f, h * 0.82f)
                lineTo(w * 0.34f, h * 0.58f)
                lineTo(w * 0.16f, h * 0.42f)
                lineTo(w * 0.40f, h * 0.39f)
                close()
            }
            "asterisk" -> {
                val r = minOf(w, h) * 0.32f
                for (i in 0 until 3) {
                    val angle = i * (Math.PI / 3.0)
                    val cos = kotlin.math.cos(angle).toFloat()
                    val sin = kotlin.math.sin(angle).toFloat()
                    drawLine(
                        color = tint,
                        start = Offset(w * 0.50f - cos * r, h * 0.50f - sin * r),
                        end = Offset(w * 0.50f + cos * r, h * 0.50f + sin * r),
                        strokeWidth = stroke.width,
                        cap = StrokeCap.Round,
                    )
                }
            }
            "copy" -> {
                drawRoundRect(
                    color = tint,
                    topLeft = Offset(w * 0.36f, h * 0.36f),
                    size = Size(w * 0.48f, h * 0.48f),
                    cornerRadius = CornerRadius(w * 0.08f, h * 0.08f),
                    style = stroke,
                )
                path {
                    moveTo(w * 0.24f, h * 0.64f)
                    lineTo(w * 0.18f, h * 0.64f)
                    lineTo(w * 0.18f, h * 0.18f)
                    lineTo(w * 0.64f, h * 0.18f)
                    lineTo(w * 0.64f, h * 0.24f)
                }
            }
            "ellipsis" -> {
                val r = minOf(w, h) * 0.07f
                drawCircle(tint, radius = r, center = Offset(w * 0.24f, h * 0.50f))
                drawCircle(tint, radius = r, center = Offset(w * 0.50f, h * 0.50f))
                drawCircle(tint, radius = r, center = Offset(w * 0.76f, h * 0.50f))
            }
            "calendar" -> {
                drawRoundRect(
                    color = tint,
                    topLeft = Offset(w * 0.18f, h * 0.26f),
                    size = Size(w * 0.64f, h * 0.58f),
                    cornerRadius = CornerRadius(w * 0.08f, h * 0.08f),
                    style = stroke,
                )
                path {
                    moveTo(w * 0.34f, h * 0.16f)
                    lineTo(w * 0.34f, h * 0.32f)
                    moveTo(w * 0.66f, h * 0.16f)
                    lineTo(w * 0.66f, h * 0.32f)
                    moveTo(w * 0.18f, h * 0.44f)
                    lineTo(w * 0.82f, h * 0.44f)
                }
            }
            "globe" -> {
                drawCircle(tint, radius = minOf(w, h) * 0.36f, center = Offset(w * 0.50f, h * 0.50f), style = stroke)
                drawOval(
                    color = tint,
                    topLeft = Offset(w * 0.34f, h * 0.14f),
                    size = Size(w * 0.32f, h * 0.72f),
                    style = stroke,
                )
                path {
                    moveTo(w * 0.14f, h * 0.50f)
                    lineTo(w * 0.86f, h * 0.50f)
                }
            }
            "folder" -> path {
                moveTo(w * 0.16f, h * 0.28f)
                lineTo(w * 0.42f, h * 0.28f)
                lineTo(w * 0.50f, h * 0.38f)
                lineTo(w * 0.84f, h * 0.38f)
                lineTo(w * 0.84f, h * 0.76f)
                lineTo(w * 0.16f, h * 0.76f)
                close()
            }
            "folder-open" -> path {
                moveTo(w * 0.16f, h * 0.28f)
                lineTo(w * 0.42f, h * 0.28f)
                lineTo(w * 0.50f, h * 0.38f)
                lineTo(w * 0.80f, h * 0.38f)
                lineTo(w * 0.80f, h * 0.48f)
                moveTo(w * 0.16f, h * 0.28f)
                lineTo(w * 0.16f, h * 0.76f)
                lineTo(w * 0.76f, h * 0.76f)
                lineTo(w * 0.86f, h * 0.48f)
                lineTo(w * 0.28f, h * 0.48f)
                lineTo(w * 0.16f, h * 0.76f)
            }
            "file" -> path {
                moveTo(w * 0.26f, h * 0.16f)
                lineTo(w * 0.58f, h * 0.16f)
                lineTo(w * 0.76f, h * 0.34f)
                lineTo(w * 0.76f, h * 0.84f)
                lineTo(w * 0.26f, h * 0.84f)
                close()
                moveTo(w * 0.58f, h * 0.16f)
                lineTo(w * 0.58f, h * 0.34f)
                lineTo(w * 0.76f, h * 0.34f)
            }
            "sdk" -> {
                drawRoundRect(
                    color = tint,
                    topLeft = Offset(w * 0.16f, h * 0.20f),
                    size = Size(w * 0.68f, h * 0.60f),
                    cornerRadius = CornerRadius(w * 0.08f, h * 0.08f),
                    style = stroke,
                )
                drawCircle(tint, radius = minOf(w, h) * 0.08f, center = Offset(w * 0.35f, h * 0.38f), style = stroke)
                path {
                    moveTo(w * 0.18f, h * 0.72f)
                    lineTo(w * 0.44f, h * 0.50f)
                    lineTo(w * 0.60f, h * 0.64f)
                    lineTo(w * 0.70f, h * 0.54f)
                    lineTo(w * 0.84f, h * 0.70f)
                }
            }
            "frame" -> path {
                moveTo(w * 0.16f, h * 0.30f)
                lineTo(w * 0.84f, h * 0.30f)
                moveTo(w * 0.16f, h * 0.70f)
                lineTo(w * 0.84f, h * 0.70f)
                moveTo(w * 0.30f, h * 0.16f)
                lineTo(w * 0.30f, h * 0.84f)
                moveTo(w * 0.70f, h * 0.16f)
                lineTo(w * 0.70f, h * 0.84f)
            }
            "circle-user" -> {
                drawCircle(tint, radius = minOf(w, h) * 0.36f, center = Offset(w * 0.50f, h * 0.50f), style = stroke)
                drawCircle(tint, radius = minOf(w, h) * 0.12f, center = Offset(w * 0.50f, h * 0.40f), style = stroke)
                path {
                    moveTo(w * 0.28f, h * 0.74f)
                    quadraticTo(w * 0.50f, h * 0.56f, w * 0.72f, h * 0.74f)
                }
            }
            "layout-dashboard" -> {
                val r = CornerRadius(w * 0.05f, h * 0.05f)
                drawRoundRect(tint, topLeft = Offset(w * 0.16f, h * 0.16f), size = Size(w * 0.28f, h * 0.36f), cornerRadius = r, style = stroke)
                drawRoundRect(tint, topLeft = Offset(w * 0.56f, h * 0.16f), size = Size(w * 0.28f, h * 0.22f), cornerRadius = r, style = stroke)
                drawRoundRect(tint, topLeft = Offset(w * 0.56f, h * 0.48f), size = Size(w * 0.28f, h * 0.36f), cornerRadius = r, style = stroke)
                drawRoundRect(tint, topLeft = Offset(w * 0.16f, h * 0.62f), size = Size(w * 0.28f, h * 0.22f), cornerRadius = r, style = stroke)
            }
            "palette" -> {
                drawCircle(tint, radius = minOf(w, h) * 0.36f, center = Offset(w * 0.50f, h * 0.50f), style = stroke)
                val dotR = minOf(w, h) * 0.055f
                drawCircle(tint, radius = dotR, center = Offset(w * 0.36f, h * 0.38f))
                drawCircle(tint, radius = dotR, center = Offset(w * 0.52f, h * 0.30f))
                drawCircle(tint, radius = dotR, center = Offset(w * 0.66f, h * 0.42f))
                drawCircle(tint, radius = dotR, center = Offset(w * 0.34f, h * 0.56f))
            }
            "square-terminal" -> {
                drawRoundRect(
                    color = tint,
                    topLeft = Offset(w * 0.16f, h * 0.18f),
                    size = Size(w * 0.68f, h * 0.64f),
                    cornerRadius = CornerRadius(w * 0.10f, h * 0.10f),
                    style = stroke,
                )
                path {
                    moveTo(w * 0.30f, h * 0.42f)
                    lineTo(w * 0.42f, h * 0.52f)
                    lineTo(w * 0.30f, h * 0.62f)
                    moveTo(w * 0.50f, h * 0.62f)
                    lineTo(w * 0.68f, h * 0.62f)
                }
            }
            "github" -> {
                drawCircle(tint, radius = minOf(w, h) * 0.36f, center = Offset(w * 0.50f, h * 0.50f), style = stroke)
                path {
                    moveTo(w * 0.38f, h * 0.80f)
                    lineTo(w * 0.38f, h * 0.66f)
                    quadraticTo(w * 0.26f, h * 0.64f, w * 0.26f, h * 0.48f)
                    lineTo(w * 0.34f, h * 0.34f)
                    lineTo(w * 0.42f, h * 0.40f)
                    lineTo(w * 0.58f, h * 0.40f)
                    lineTo(w * 0.66f, h * 0.34f)
                    lineTo(w * 0.74f, h * 0.48f)
                    quadraticTo(w * 0.74f, h * 0.64f, w * 0.62f, h * 0.66f)
                    lineTo(w * 0.62f, h * 0.80f)
                }
            }
            "external-link" -> path {
                moveTo(w * 0.58f, h * 0.18f)
                lineTo(w * 0.82f, h * 0.18f)
                lineTo(w * 0.82f, h * 0.42f)
                moveTo(w * 0.44f, h * 0.56f)
                lineTo(w * 0.82f, h * 0.18f)
                moveTo(w * 0.72f, h * 0.56f)
                lineTo(w * 0.72f, h * 0.82f)
                lineTo(w * 0.18f, h * 0.82f)
                lineTo(w * 0.18f, h * 0.28f)
                lineTo(w * 0.44f, h * 0.28f)
            }
            "trending-up" -> path {
                moveTo(w * 0.16f, h * 0.70f)
                lineTo(w * 0.42f, h * 0.44f)
                lineTo(w * 0.58f, h * 0.60f)
                lineTo(w * 0.84f, h * 0.30f)
                moveTo(w * 0.64f, h * 0.30f)
                lineTo(w * 0.84f, h * 0.30f)
                lineTo(w * 0.84f, h * 0.50f)
            }
            "trending-down" -> path {
                moveTo(w * 0.16f, h * 0.30f)
                lineTo(w * 0.42f, h * 0.56f)
                lineTo(w * 0.58f, h * 0.40f)
                lineTo(w * 0.84f, h * 0.70f)
                moveTo(w * 0.64f, h * 0.70f)
                lineTo(w * 0.84f, h * 0.70f)
                lineTo(w * 0.84f, h * 0.50f)
            }
            "rotate-cw" -> {
                drawArc(
                    color = tint,
                    startAngle = -45f,
                    sweepAngle = 290f,
                    useCenter = false,
                    topLeft = Offset(w * 0.20f, h * 0.20f),
                    size = Size(w * 0.60f, h * 0.60f),
                    style = stroke,
                )
                path {
                    moveTo(w * 0.80f, h * 0.18f)
                    lineTo(w * 0.80f, h * 0.38f)
                    lineTo(w * 0.60f, h * 0.38f)
                }
            }
            "bot" -> {
                // Robot antenna, head, side ears, and eyes.
                seg(0.50f, 0.14f, 0.50f, 0.28f)
                drawRoundRect(
                    color = tint,
                    topLeft = Offset(w * 0.20f, h * 0.28f),
                    size = Size(w * 0.60f, h * 0.52f),
                    cornerRadius = androidx.compose.ui.geometry.CornerRadius(w * 0.12f, h * 0.12f),
                    style = stroke,
                )
                seg(0.10f, 0.54f, 0.20f, 0.54f)
                seg(0.80f, 0.54f, 0.90f, 0.54f)
                seg(0.38f, 0.50f, 0.38f, 0.58f)
                seg(0.62f, 0.50f, 0.62f, 0.58f)
            }
            "map" -> {
                // Folded three-panel map outline and fold lines.
                path {
                    moveTo(w * 0.14f, h * 0.26f)
                    lineTo(w * 0.38f, h * 0.18f)
                    lineTo(w * 0.62f, h * 0.26f)
                    lineTo(w * 0.86f, h * 0.18f)
                    lineTo(w * 0.86f, h * 0.74f)
                    lineTo(w * 0.62f, h * 0.82f)
                    lineTo(w * 0.38f, h * 0.74f)
                    lineTo(w * 0.14f, h * 0.82f)
                    close()
                }
                seg(0.38f, 0.18f, 0.38f, 0.74f)
                seg(0.62f, 0.26f, 0.62f, 0.82f)
            }
            "book-open" -> {
                // Open book with left page, right page, and center spine.
                path {
                    moveTo(w * 0.50f, h * 0.28f)
                    lineTo(w * 0.50f, h * 0.82f)
                    moveTo(w * 0.14f, h * 0.22f)
                    lineTo(w * 0.36f, h * 0.22f)
                    lineTo(w * 0.50f, h * 0.28f)
                    lineTo(w * 0.64f, h * 0.22f)
                    lineTo(w * 0.86f, h * 0.22f)
                    lineTo(w * 0.86f, h * 0.74f)
                    lineTo(w * 0.64f, h * 0.74f)
                    lineTo(w * 0.50f, h * 0.82f)
                    lineTo(w * 0.36f, h * 0.74f)
                    lineTo(w * 0.14f, h * 0.74f)
                    close()
                }
            }
            "delete", "trash", "trash-2" -> path {
                moveTo(w * 0.18f, h * 0.28f)
                lineTo(w * 0.82f, h * 0.28f)
                moveTo(w * 0.36f, h * 0.28f)
                lineTo(w * 0.36f, h * 0.18f)
                lineTo(w * 0.64f, h * 0.18f)
                lineTo(w * 0.64f, h * 0.28f)
                moveTo(w * 0.26f, h * 0.28f)
                lineTo(w * 0.30f, h * 0.82f)
                lineTo(w * 0.70f, h * 0.82f)
                lineTo(w * 0.74f, h * 0.28f)
                moveTo(w * 0.42f, h * 0.42f)
                lineTo(w * 0.42f, h * 0.68f)
                moveTo(w * 0.58f, h * 0.42f)
                lineTo(w * 0.58f, h * 0.68f)
            }
            else -> {
                drawCircle(tint, radius = minOf(w, h) * 0.36f, center = Offset(w * 0.50f, h * 0.50f), style = stroke)
                path {
                    moveTo(w * 0.50f, h * 0.34f)
                    lineTo(w * 0.50f, h * 0.54f)
                    moveTo(w * 0.50f, h * 0.66f)
                    lineTo(w * 0.50f, h * 0.68f)
                }
            }
        }
        }
    }
}

/**
 * Handle tap and drag events without stealing vertical scroll from a parent container.
 */
private fun Modifier.scrollSafePointerInput(
    vararg keys: Any?,
    yieldVerticalDrag: Boolean,
    horizontalOnly: Boolean,
    onTap: androidx.compose.ui.input.pointer.PointerInputScope.(Offset) -> Unit,
    onDragStart: androidx.compose.ui.input.pointer.PointerInputScope.(Offset) -> Unit,
    onDrag: androidx.compose.ui.input.pointer.PointerInputScope.(Offset) -> Unit,
    onDragEnd: () -> Unit = {},
): Modifier = pointerInput(*keys) {
    awaitEachGesture {
        val down = awaitFirstDown(requireUnconsumed = false)
        if (down.isConsumed) return@awaitEachGesture
        val slop = viewConfiguration.touchSlop
        var dragging = false
        try {
            while (true) {
                val event = awaitPointerEvent()
                val change = event.changes.firstOrNull { it.id == down.id } ?: break
                if (change.isConsumed) break
                if (!change.pressed) {
                    if (!dragging && (change.position - down.position).getDistance() <= slop) {
                        change.consume()
                        onTap(change.position)
                    } else if (dragging) {
                        change.consume()
                    }
                    break
                }
                val delta = change.position - down.position
                if (!dragging) {
                    val dx = kotlin.math.abs(delta.x)
                    val dy = kotlin.math.abs(delta.y)
                    if (delta.getDistance() > slop) {
                        if ((yieldVerticalDrag || horizontalOnly) && dy > dx) {
                            // Leave vertical movement unconsumed so outer scroll containers scroll.
                            break
                        }
                        dragging = true
                        change.consume()
                        onDragStart(change.position)
                    }
                } else {
                    change.consume()
                    onDrag(change.position)
                }
            }
        } finally {
            if (dragging) {
                onDragEnd()
            }
        }
    }
}

private fun formatMaterialDateTitle(raw: String?): String? {
    val trimmed = raw?.trim()?.takeIf { it.isNotEmpty() } ?: return null
    val rangeMatch = Regex("^(\\d{4})[/-](\\d{2})[/-](\\d{2})\\s*-\\s*(\\d{4})[/-](\\d{2})[/-](\\d{2})$")
        .matchEntire(trimmed)
    if (rangeMatch != null) {
        return try {
            val start = java.time.LocalDate.of(
                rangeMatch.groupValues[1].toInt(),
                rangeMatch.groupValues[2].toInt(),
                rangeMatch.groupValues[3].toInt(),
            )
            val end = java.time.LocalDate.of(
                rangeMatch.groupValues[4].toInt(),
                rangeMatch.groupValues[5].toInt(),
                rangeMatch.groupValues[6].toInt(),
            )
            val fmt = java.time.format.DateTimeFormatter.ofPattern("MMM d", java.util.Locale.ENGLISH)
            "${start.format(fmt)} – ${end.format(fmt)}"
        } catch (_: Throwable) {
            trimmed
        }
    }
    val dateMatch = Regex("^(\\d{4})[/-](\\d{2})[/-](\\d{2})(?:\\s+(.+))?$").matchEntire(trimmed)
        ?: return trimmed
    val year = dateMatch.groupValues[1].toIntOrNull() ?: return trimmed
    val month = dateMatch.groupValues[2].toIntOrNull() ?: return trimmed
    val day = dateMatch.groupValues[3].toIntOrNull() ?: return trimmed
    val tail = dateMatch.groupValues[4].trim()
    return try {
        val date = java.time.LocalDate.of(year, month, day)
        val formatted = date.format(
            java.time.format.DateTimeFormatter.ofPattern("EEE, MMM d", java.util.Locale.ENGLISH),
        )
        if (tail.isNotEmpty()) "$formatted · $tail" else formatted
    } catch (_: Throwable) {
        trimmed
    }
}

private fun writeAndroidClipboard(context: Context, text: String) {
    val manager = context.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager ?: return
    manager.setPrimaryClip(ClipData.newPlainText("Copied text", text))
}
