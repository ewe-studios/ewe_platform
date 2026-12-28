package ewe.ui.compose

import android.animation.ValueAnimator
import android.os.Build
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawOutline
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.selection.selectableGroup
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.*
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.intl.LocaleList
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.sp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import io.github.ewe_studios.ewe.core.NativeGraphics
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
    NodeView(store, bridge, rootId, style, screenModifier)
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
                kind == NodeKind.TOOLBAR ||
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
    if ("desktop-overlay-trigger" in classes) return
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
    val isPopupSurface = record.kind == NodeKind.STACK && (
        "popover" in classes ||
            "menu-entries" in classes ||
            "accordion-menu" in classes ||
            classes.any { it.startsWith("popup-anchor-") }
        )
    val isModal = record.kind == NodeKind.MODAL
    val compactGlyphButton = isButtonKind &&
        record.text?.trim() in setOf("×", "✕", "✖", "x", "X", "+", "-", "←", "→", "‹", "›")
    val hasVisibleButtonText = isButtonKind && !record.text.isNullOrBlank() && !compactGlyphButton
    var m = modifier
    if (appearance.marginInsets.isNonZero && !isModal) {
        m = m.padding(
            start = appearance.marginInsets.start.coerceAtLeast(0f).dp,
            top = appearance.marginInsets.top.coerceAtLeast(0f).dp,
            end = appearance.marginInsets.end.coerceAtLeast(0f).dp,
            bottom = appearance.marginInsets.bottom.coerceAtLeast(0f).dp,
        )
        val offsetX = appearance.marginInsets.start.coerceAtMost(0f)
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
        m = m
            .limitSize(effectiveMaxWidth, appearance.maxHeight)
            .sizeProp(record.props[PropId.WIDTH], true)
            .sizeProp(record.props[PropId.HEIGHT], false)
        if (record.props[PropId.WIDTH] == null) {
            when {
                appearance.fillWidth -> m = m.fillMaxWidth()
                appearance.widthPercent != null -> m = m.fillMaxWidth(appearance.widthPercent)
                appearance.width != null -> {
                    EweTheme.length(appearance.width)?.let { w ->
                        m = when {
                            hasVisibleButtonText || isButtonWithContentStack || isPopupSurface ->
                                m.widthIn(min = w.dp)
                            narrow && w > 300f ->
                                m.fillMaxWidth().widthIn(max = w.dp)
                            else ->
                                m.width(w.dp)
                        }
                    } ?: EweTheme.fraction(appearance.width)?.let { m = m.fillMaxWidth(it) }
                }
            }
        }
        if (record.props[PropId.HEIGHT] == null) {
            when {
                appearance.fillHeight -> if (!LocalInsideVerticalScroll.current) m = m.fillMaxHeight()
                appearance.height != null -> {
                    EweTheme.length(appearance.height)?.let { h ->
                        m = if (hasVisibleButtonText || isButtonWithContentStack) {
                            m.heightIn(min = h.dp)
                        } else {
                            m.height(h.dp)
                        }
                    } ?: EweTheme.fraction(appearance.height)?.let { m = m.fillMaxHeight(it) }
                }
            }
        }
        appearance.minWidth?.let { if (it > 0f) m = m.widthIn(min = it.dp) }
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
    val label = record.props[PropId.A11Y_LABEL]?.label
    if (record.kind != NodeKind.TOGGLE && record.kind != NodeKind.CHECKBOX && record.kind != NodeKind.RADIO) {
        if (name != null) m = m.testTag(name).semantics { testTagsAsResourceId = true }
        // A duplicate plain description hides the language span on the spoken button text.
        val localizedTextNamesButton = record.kind == NodeKind.BUTTON && record.children.isEmpty() &&
            LocalRenderLanguage.current != null && !label.isNullOrEmpty() && label == record.text
        if (label != null && record.kind != NodeKind.DRAWING_SURFACE && !localizedTextNamesButton) {
            m = m.semantics { contentDescription = label }
        }
    }
    if (appearance.visuallyHidden) {
        m = m.alpha(0f)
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
    val styledButton = (record.kind == NodeKind.BUTTON ||
        record.kind == NodeKind.CANCEL_BUTTON ||
        record.kind == NodeKind.SUBMIT_BUTTON ||
        record.kind == NodeKind.DESTRUCTIVE_BUTTON ||
        record.kind == NodeKind.TOOLBAR_BUTTON) &&
        parent?.kind != NodeKind.SEGMENTED_CONTROL &&
        (appearance.background != null || appearance.border != null)
    val hasVisibleSurface = (appearance.background != null && appearance.background.alpha > 0f) ||
        (BorderSpec.fromAppearance(appearance)?.hasVisibleEdge == true)
    val shape = when {
        !isMaterial -> appearance.shape
        styledButton && hasVisibleButtonText && hasVisibleSurface -> RoundedCornerShape(20.dp)
        isPopupSurface -> RoundedCornerShape(12.dp)
        record.kind == NodeKind.STACK && hasVisibleSurface && !isButtonWithContentStack ->
            RoundedCornerShape(12.dp)
        else -> appearance.shape
    }
    val resolvedBackground: Color? = when {
        !isMaterial -> appearance.background
        styledButton && isPrimaryStyledButton -> MaterialTheme.colorScheme.primary
        styledButton && isDangerStyledButton && appearance.border == null ->
            MaterialTheme.colorScheme.errorContainer
        styledButton && appearance.background != null && appearance.background.alpha > 0f &&
            appearance.background.isNeutral() ->
            if (record.flag(PropId.CHECKED)) MaterialTheme.colorScheme.secondaryContainer
            else MaterialTheme.colorScheme.surfaceContainerLow
        record.kind == NodeKind.STACK && !isButtonWithContentStack &&
            appearance.background != null && appearance.background.alpha > 0f &&
            appearance.background.isNeutral() ->
            if (appearance.border != null) MaterialTheme.colorScheme.surfaceContainerLow
            else MaterialTheme.colorScheme.surfaceContainerLowest
        else -> appearance.background
    }
    val resolvedBorderSpec: BorderSpec? = BorderSpec.fromAppearance(appearance)?.let { spec ->
        if (!isMaterial) spec
        else if (styledButton && isPrimaryStyledButton) null
        else if (spec.color.isNeutral()) spec.copy(color = MaterialTheme.colorScheme.outlineVariant)
        else spec
    }
    val resolvedButtonForeground: Color? = when {
        !isMaterial -> appearance.foreground
        styledButton && isPrimaryStyledButton -> MaterialTheme.colorScheme.onPrimary
        styledButton && isDangerStyledButton && appearance.border == null ->
            MaterialTheme.colorScheme.onErrorContainer
        styledButton && appearance.foreground != null && appearance.foreground.isNeutral() ->
            if (record.flag(PropId.CHECKED)) MaterialTheme.colorScheme.onSecondaryContainer
            else MaterialTheme.colorScheme.onSurface
        else -> appearance.foreground
    }
    if (!isModal) {
        if (appearance.clipOverflow) m = m.clip(shape)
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
    if (appearance.paddingInsets.isNonZero && !styledButton && !isModal) {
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
                NodeKind.DRAWING_SURFACE -> EweDrawingSurface(record.props[PropId.ID]?.label ?: record.id.toString(),
                    { requireNotNull(style.graphics) { "This screen has no graphics provider" }.invoke() },
                    { store.onError?.invoke("Graphics", it.message ?: it.toString()) }, contentDescription = label, modifier = m)
                NodeKind.STACK, NodeKind.SEGMENTED_CONTROL, NodeKind.CHECKLIST_ROW -> {
                    val align = record.props[PropId.ALIGN]?.label
                    val nodes = record.children.mapNotNull(store::record)
                    val isButtonWithContent = record.props[PropId.UTILITY_CLASSES]?.label
                        ?.split(' ')?.contains("button-with-content") == true
                    val buttonTrigger = if (isButtonWithContent) {
                        nodes.firstOrNull { child ->
                            child.kind == NodeKind.BUTTON &&
                                child.props[PropId.UTILITY_CLASSES]?.label
                                    ?.split(' ')?.contains("button-with-content-trigger") == true
                        } ?: nodes.firstOrNull { it.kind == NodeKind.BUTTON }
                    } else null
                    val title = nodes.firstOrNull { it.kind == NodeKind.NAVIGATION_TITLE }
                    if (buttonTrigger != null) {
                        val faceNodes = nodes.filter { it !== buttonTrigger }
                        val triggerAppearance = NodeAppearance(buttonTrigger, style, dark, narrow)
                        val triggerShape = triggerAppearance.shape
                        val triggerEnabled = buttonTrigger.flag(PropId.ENABLED, true) && enabled
                        val triggerLabel = buttonTrigger.props[PropId.A11Y_LABEL]?.label
                            ?: buttonTrigger.text.orEmpty()
                        val triggerName = buttonTrigger.props[PropId.ID]?.label
                        val onTriggerTap: () -> Unit = {
                            bridge.send(
                                EventId.TAP,
                                buttonTrigger.id,
                                buttonTrigger.props[PropId.VALUE]?.label.orEmpty(),
                            )
                        }
                        var boxModifier = m
                        if (triggerAppearance.fillWidth) boxModifier = boxModifier.fillMaxWidth()
                        triggerAppearance.minWidth?.let { if (it > 0f) boxModifier = boxModifier.widthIn(min = it.dp) }
                        triggerAppearance.minHeight?.let { if (it > 0f) boxModifier = boxModifier.heightIn(min = it.dp) }
                        triggerAppearance.background?.let { bg -> boxModifier = boxModifier.background(bg, triggerShape) }
                        BorderSpec.fromAppearance(triggerAppearance)?.let { spec ->
                            boxModifier = boxModifier.eweBorder(spec, triggerShape)
                        }
                        if (triggerName != null) {
                            boxModifier = boxModifier.testTag(triggerName).semantics { testTagsAsResourceId = true }
                        }
                        boxModifier = boxModifier
                            .clip(triggerShape)
                            .semantics(mergeDescendants = true) {
                                if (triggerLabel.isNotBlank()) contentDescription = triggerLabel
                                role = Role.Button
                                if (!triggerEnabled) disabled()
                            }
                            .clickable(enabled = triggerEnabled, role = Role.Button, onClick = onTriggerTap)
                        if (triggerAppearance.paddingInsets.isNonZero) {
                            boxModifier = boxModifier.padding(triggerAppearance.paddingInsets.toPaddingValues())
                        }
                        Box(boxModifier) {
                            if (faceNodes.size == 1) {
                                val face = faceNodes[0]
                                key(face.renderIdentity) {
                                    RenderNode(store, bridge, face.id, style)
                                }
                            } else {
                                Column(verticalArrangement = verticalArrangement) {
                                    faceNodes.forEach { face ->
                                        key(face.renderIdentity) {
                                            RenderNode(store, bridge, face.id, style)
                                        }
                                    }
                                }
                            }
                        }
                    } else if (title != null) {
                        val actions = nodes.filter { it.kind == NodeKind.TOOLBAR_BUTTON }
                        Column(m.fillMaxWidth()) {
                            TopAppBar(
                                title = { RenderNode(store, bridge, title.id, style) },
                                actions = { actions.forEach { RenderNode(store, bridge, it.id, style) } },
                            )
                            nodes.filter { it !== title && it !in actions }.forEach { child ->
                                key(child.renderIdentity) {
                                    RenderNode(store, bridge, child.id, style, Modifier.padding(horizontal = 16.dp))
                                }
                            }
                        }
                    } else if (record.kind == NodeKind.SEGMENTED_CONTROL && nodes.all { it.kind == NodeKind.BUTTON }) {
                        SegmentedControl(nodes, bridge, style, dark, m)
                    } else if (record.kind == NodeKind.CHECKLIST_ROW) {
                        ChecklistRow(record, nodes, bridge, m) { RenderNode(store, bridge, it.id, style) }
                    } else if (record.props[PropId.AXIS]?.label == "Horizontal" ||
                        appearance.layout == "horizontal" ||
                        appearance.flexDirection == "row" ||
                        appearance.flexDirection == "row-reverse"
                    ) {
                        val crossAlign = align ?: appearance.alignItems
                        val verticalAlign = when (crossAlign?.lowercase()) {
                            "start", "top" -> Alignment.Top
                            "end", "bottom" -> Alignment.Bottom
                            "center" -> Alignment.CenterVertically
                            else -> if (nodes.any {
                                it.kind == NodeKind.BUTTON || it.kind == NodeKind.TOGGLE ||
                                    it.kind == NodeKind.CHECKBOX || it.kind == NodeKind.RADIO
                            }) Alignment.CenterVertically else Alignment.Top
                        }
                        val hasFlexGrow = nodes.any {
                            (NodeAppearance(it, style, dark, narrow).flexGrow ?: 0f) > 0f
                        }
                        val hasInteractiveButtons = nodes.any { child ->
                            child.kind == NodeKind.BUTTON ||
                                child.kind == NodeKind.TOGGLE_BUTTON ||
                                child.kind == NodeKind.SUBMIT_BUTTON ||
                                child.kind == NodeKind.CANCEL_BUTTON ||
                                child.kind == NodeKind.DESTRUCTIVE_BUTTON ||
                                child.props[PropId.UTILITY_CLASSES]?.label
                                    ?.split(' ')?.contains("button-with-content") == true
                        }
                        val shouldWrap = !hasFlexGrow && !appearance.scrollHorizontal && (
                            appearance.flexWrap || (
                                narrow && (
                                    nodes.size > 2 ||
                                        (nodes.size == 2 && appearance.justifyContent != "space-between" && hasInteractiveButtons)
                                    )
                                )
                            )
                        if (shouldWrap) {
                            FlowRow(
                                m,
                                horizontalArrangement = horizontalArrangement,
                                verticalArrangement = Arrangement.spacedBy(gap.coerceAtLeast(8.dp)),
                                itemVerticalAlignment = verticalAlign,
                            ) { NamedForm(record) { children() } }
                        } else {
                            val rowModifier = if (appearance.scrollHorizontal) {
                                m.horizontalScroll(rememberScrollState())
                            } else {
                                m
                            }
                            Row(
                                rowModifier,
                                horizontalArrangement = horizontalArrangement,
                                verticalAlignment = verticalAlign,
                            ) {
                                NamedForm(record) {
                                    val hasTrailingAction = !hasFlexGrow && nodes.size >= 2 &&
                                        nodes.last().let { last ->
                                            last.kind == NodeKind.BUTTON ||
                                                last.props[PropId.UTILITY_CLASSES]?.label
                                                    ?.split(' ')?.contains("button-with-content") == true
                                        }
                                    val flexBodyId = if (hasTrailingAction) {
                                        nodes.dropLast(1).lastOrNull {
                                            it.kind == NodeKind.STACK || it.kind == NodeKind.TEXT
                                        }?.id
                                    } else {
                                        null
                                    }
                                    record.children.forEach { childId ->
                                        val childRecord = store.record(childId)
                                        val grow = childRecord?.let {
                                            NodeAppearance(it, style, dark, narrow).flexGrow
                                        }
                                        val childMod = when {
                                            grow != null && grow > 0f -> Modifier.weight(grow)
                                            childId == flexBodyId -> Modifier.weight(1f, fill = false)
                                            else -> Modifier
                                        }
                                        key(childRecord?.renderIdentity ?: childId) {
                                            RenderNode(store, bridge, childId, style, childMod)
                                        }
                                    }
                                }
                            }
                        }
                    }
                    else if (record.children.lastOrNull()?.let(store::record)?.kind == NodeKind.BOTTOM_SHEET) {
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
                    } else {
                        val crossAlign = align ?: appearance.alignItems
                        Column(
                            m,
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
                }
                NodeKind.TEXT -> ControlText(record, m, appearance, MaterialTheme.typography.bodyMedium,
                    if (parent?.kind == NodeKind.CHECKLIST_ROW && parent.flag(PropId.CHECKED)) TextDecoration.LineThrough else null)
                NodeKind.NAVIGATION_TITLE -> NavigationTitle(record, m, appearance)
                NodeKind.SHEET_TITLE -> SheetTitle(record, m, appearance)
                NodeKind.LIST_FOOTER -> ListFooter(record, m, appearance)
                NodeKind.IMAGE -> {
                    val source = record.props[PropId.SOURCE]?.label.orEmpty()
                    val tint = appearance.foreground ?: MaterialTheme.colorScheme.onSurfaceVariant
                    CompositionLocalProvider(LocalContentColor provides tint) {
                        style.image(source, m)
                    }
                }
                NodeKind.BUTTON, NodeKind.TOOLBAR_BUTTON, NodeKind.SUBMIT_BUTTON, NodeKind.CANCEL_BUTTON, NodeKind.DESTRUCTIVE_BUTTON, NodeKind.CHECKMARK_BUTTON -> {
                    val onTap: () -> Unit = {
                        if (record.kind == NodeKind.SUBMIT_BUTTON && formInputs != null) {
                            formInputs.submit(record, parent, store::record, bridge)
                        } else {
                            bridge.send(EventId.TAP, id, record.props[PropId.VALUE]?.label.orEmpty())
                        }
                    }
                    val label: @Composable () -> Unit = {
                        StyledLabel(
                            record,
                            appearance,
                            enabled,
                            singleLine = true,
                            overrideColor = resolvedButtonForeground,
                        )
                        children()
                    }
                    if (parent?.kind == NodeKind.SEGMENTED_CONTROL) {
                        FilterChip(
                            selected = record.flag(PropId.CHECKED),
                            onClick = onTap,
                            label = label,
                            modifier = m,
                            enabled = enabled,
                        )
                    } else if (styledButton) {
                        val buttonPadding = if (appearance.paddingInsets.isNonZero) {
                            if (hasVisibleButtonText && hasVisibleSurface) {
                                PaddingValues(
                                    start = appearance.paddingInsets.start.coerceAtLeast(14f).dp,
                                    top = appearance.paddingInsets.top.coerceAtLeast(8f).dp,
                                    end = appearance.paddingInsets.end.coerceAtLeast(14f).dp,
                                    bottom = appearance.paddingInsets.bottom.coerceAtLeast(8f).dp,
                                )
                            } else {
                                appearance.paddingInsets.toPaddingValues()
                            }
                        } else if (hasVisibleButtonText && hasVisibleSurface) {
                            PaddingValues(horizontal = 14.dp, vertical = 8.dp)
                        } else if (hasVisibleButtonText) {
                            PaddingValues(horizontal = 8.dp, vertical = 6.dp)
                        } else {
                            PaddingValues(0.dp)
                        }
                        val showMenuChevron = "menu-trigger" in classes && record.children.isEmpty()
                        val minButtonHeight = when {
                            hasVisibleButtonText && hasVisibleSurface -> 38.dp
                            compactGlyphButton -> 28.dp
                            else -> 24.dp
                        }
                        val minButtonWidth = if (compactGlyphButton) 28.dp else 0.dp
                        val effectivePadding = if (compactGlyphButton) PaddingValues(4.dp) else buttonPadding
                        Box(
                            m.defaultMinSize(minWidth = minButtonWidth, minHeight = minButtonHeight)
                                .clip(shape)
                                .clickable(enabled = enabled, role = Role.Button, onClick = onTap)
                                .padding(effectivePadding),
                            contentAlignment = Alignment.Center,
                        ) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(6.dp),
                            ) {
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
                    } else when (record.kind) {
                        NodeKind.DESTRUCTIVE_BUTTON -> DestructiveButton(onTap, m, enabled, label)
                        NodeKind.TOOLBAR_BUTTON -> ToolbarButton(onTap, m, enabled, label)
                        NodeKind.CANCEL_BUTTON -> CancelButton(onTap, m, enabled, label)
                        NodeKind.SUBMIT_BUTTON -> SubmitButton(onTap, m, enabled, label)
                        NodeKind.CHECKMARK_BUTTON -> CheckmarkButton(record, record.flag(PropId.CHECKED), onTap)
                        else -> Button(
                            onClick = onTap,
                            modifier = m.defaultMinSize(minHeight = 38.dp),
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
                    var value by remember(record.renderIdentity, serverValue) {
                        mutableStateOf(formInputs?.draft(name) ?: serverValue)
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
                    var fieldModifier = m.defaultMinSize(minHeight = 36.dp)
                    if (!hasOwnChrome && !parentHasChrome) {
                        fieldModifier = fieldModifier
                            .background(MaterialTheme.colorScheme.surfaceContainerLow, RoundedCornerShape(6.dp))
                            .border(1.dp, MaterialTheme.colorScheme.outlineVariant, RoundedCornerShape(6.dp))
                    }
                    BasicTextField(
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
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 10.dp, vertical = 6.dp),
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
                        Switch(
                            checked = checked,
                            onCheckedChange = toggleChange,
                            modifier = semantics,
                            enabled = enabled,
                        )
                    }
                }
                NodeKind.CHECKBOX -> {
                    val title = record.text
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
                    Row(m, horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically) {
                        TriStateCheckbox(
                            state = state,
                            onClick = toggleCheckbox,
                            modifier = semantics,
                            enabled = enabled,
                        )
                        if (title != null) {
                            Text(
                                title,
                                Modifier
                                    .clickable(enabled = enabled, onClick = toggleCheckbox)
                                    .clearAndSetSemantics {},
                                color = appearance.foreground ?: Color.Unspecified,
                            )
                        }
                    }
                }
                NodeKind.RADIO ->
                    RadioControl(record, bridge, appearance, enabled, name, label, m, children)
                NodeKind.TOGGLE_BUTTON ->
                    ToggleButtonControl(record, bridge, appearance, enabled, m, children)
                NodeKind.TEXTAREA ->
                    TextAreaControl(record, bridge, formInputs, enabled, m)
                NodeKind.TOOLBAR ->
                    ToolbarControl(record, appearance, spacing, m, children)
                NodeKind.SLIDER ->
                    SliderControl(record, bridge, enabled, m)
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
                NodeKind.SCROLL ->
                    if (LocalInsideVerticalScroll.current) {
                        Column(m) { children() }
                    } else {
                        Column(m.verticalScroll(rememberScrollState(), enabled = scroll)) {
                            CompositionLocalProvider(LocalInsideVerticalScroll provides true) {
                                children()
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
            val color = appearance.border ?: return null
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
) {
    val language = LocalRenderLanguage.current
    val text = record.text.orEmpty()
    // Android reads the language from a span on the text, independent of the font style.
    val spokenText = remember(text, language) {
        if (language == null || text.isEmpty()) AnnotatedString(text)
        else AnnotatedString(text, SpanStyle(localeList = LocaleList(language)))
    }
    Text(
        spokenText,
        color = if (enabled) overrideColor ?: appearance.foreground ?: Color.Unspecified else Color.Unspecified,
        style = appearance.font ?: LocalTextStyle.current,
        fontSize = appearance.fontSize?.sp ?: androidx.compose.ui.unit.TextUnit.Unspecified,
        fontWeight = appearance.fontWeight,
        fontFamily = appearance.fontFamily,
        letterSpacing = appearance.letterSpacing?.sp ?: androidx.compose.ui.unit.TextUnit.Unspecified,
        lineHeight = appearance.lineHeight?.sp ?: androidx.compose.ui.unit.TextUnit.Unspecified,
        textAlign = appearance.textAlign,
        maxLines = if (singleLine) 1 else Int.MAX_VALUE,
        softWrap = !singleLine,
        overflow = if (singleLine) TextOverflow.Ellipsis else TextOverflow.Clip,
    )
}

@Composable
internal fun DefaultEweIcon(source: String, modifier: Modifier) {
    val name = source.substringAfterLast('/').substringBeforeLast('.').lowercase()
    val tint = LocalContentColor.current
    val known = name in setOf(
        "chevron-down", "chevron-up", "chevron-right", "chevron-left",
        "chevrons-up-down", "arrow-right", "arrow-left", "check", "x", "close",
        "plus", "minus", "search", "user", "shield", "help-circle", "circle-help",
        "settings", "gear", "eye", "inbox", "moon", "info", "alert-circle", "triangle-alert", "lock",
    )
    if (!known) {
        Spacer(modifier)
        return
    }
    Canvas(modifier.defaultMinSize(minWidth = 16.dp, minHeight = 16.dp)) {
        val w = size.width
        val h = size.height
        val stroke = Stroke(
            width = (minOf(w, h) * 0.11f).coerceIn(1.5f, 3.5f),
            cap = StrokeCap.Round,
            join = StrokeJoin.Round,
        )
        fun path(block: Path.() -> Unit) {
            drawPath(Path().apply(block), color = tint, style = stroke)
        }
        when (name) {
            "chevron-down" -> path {
                moveTo(w * 0.25f, h * 0.38f)
                lineTo(w * 0.50f, h * 0.63f)
                lineTo(w * 0.75f, h * 0.38f)
            }
            "chevron-up" -> path {
                moveTo(w * 0.25f, h * 0.62f)
                lineTo(w * 0.50f, h * 0.37f)
                lineTo(w * 0.75f, h * 0.62f)
            }
            "chevron-right" -> path {
                moveTo(w * 0.38f, h * 0.25f)
                lineTo(w * 0.63f, h * 0.50f)
                lineTo(w * 0.38f, h * 0.75f)
            }
            "chevron-left" -> path {
                moveTo(w * 0.62f, h * 0.25f)
                lineTo(w * 0.37f, h * 0.50f)
                lineTo(w * 0.62f, h * 0.75f)
            }
            "chevrons-up-down" -> path {
                moveTo(w * 0.30f, h * 0.38f)
                lineTo(w * 0.50f, h * 0.18f)
                lineTo(w * 0.70f, h * 0.38f)
                moveTo(w * 0.30f, h * 0.62f)
                lineTo(w * 0.50f, h * 0.82f)
                lineTo(w * 0.70f, h * 0.62f)
            }
            "arrow-right" -> path {
                moveTo(w * 0.22f, h * 0.50f)
                lineTo(w * 0.78f, h * 0.50f)
                moveTo(w * 0.52f, h * 0.25f)
                lineTo(w * 0.78f, h * 0.50f)
                lineTo(w * 0.52f, h * 0.75f)
            }
            "arrow-left" -> path {
                moveTo(w * 0.78f, h * 0.50f)
                lineTo(w * 0.22f, h * 0.50f)
                moveTo(w * 0.48f, h * 0.25f)
                lineTo(w * 0.22f, h * 0.50f)
                lineTo(w * 0.48f, h * 0.75f)
            }
            "check" -> path {
                moveTo(w * 0.22f, h * 0.52f)
                lineTo(w * 0.42f, h * 0.72f)
                lineTo(w * 0.78f, h * 0.30f)
            }
            "x", "close" -> path {
                moveTo(w * 0.28f, h * 0.28f)
                lineTo(w * 0.72f, h * 0.72f)
                moveTo(w * 0.72f, h * 0.28f)
                lineTo(w * 0.28f, h * 0.72f)
            }
            "plus" -> path {
                moveTo(w * 0.50f, h * 0.22f)
                lineTo(w * 0.50f, h * 0.78f)
                moveTo(w * 0.22f, h * 0.50f)
                lineTo(w * 0.78f, h * 0.50f)
            }
            "minus" -> path {
                moveTo(w * 0.22f, h * 0.50f)
                lineTo(w * 0.78f, h * 0.50f)
            }
            "search" -> {
                drawCircle(tint, radius = minOf(w, h) * 0.28f, center = Offset(w * 0.44f, h * 0.44f), style = stroke)
                path {
                    moveTo(w * 0.65f, h * 0.65f)
                    lineTo(w * 0.82f, h * 0.82f)
                }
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
