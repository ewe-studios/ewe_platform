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
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.rememberScrollState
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
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.layout.layout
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
    imageLoader: @Composable (String, Modifier) -> Unit = { _, m -> Spacer(m) },
    webView: @Composable (WebViewSpec, Modifier) -> Unit = { _, m -> Spacer(m) },
    colors: ((UInt) -> Color)? = null,
    fonts: ((UInt) -> TextStyle)? = null,
    theme: EweTheme = EweTheme(),
    graphics: (() -> NativeGraphics)? = null,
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
    NodeView(store, bridge, 1u, style, modifier.fillMaxSize())
}

internal fun NodeRecord.flag(key: UShort, fallback: Boolean = false) =
    (props[key] as? Property.Flag)?.value ?: fallback

/** Keep a named control mounted when a swap changes its properties. */
internal val NodeRecord.renderIdentity: Any
    get() {
        val name = props[PropId.ID]?.label
        return if (name != null &&
            (kind == NodeKind.TEXT_INPUT || kind == NodeKind.SEARCH_INPUT || kind == NodeKind.TOGGLE ||
                kind == NodeKind.CHECKBOX ||
                kind == NodeKind.BUTTON || kind == NodeKind.STACK || kind == NodeKind.SCROLL)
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
private fun Modifier.commandFocus(record: NodeRecord, name: String?, enabled: Boolean): Modifier {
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

@OptIn(ExperimentalMaterial3Api::class, ExperimentalComposeUiApi::class)
@Composable
private fun RenderContent(
    store: NodeStore,
    bridge: EventBridge,
    record: NodeRecord,
    style: ScreenStyle,
    modifier: Modifier,
) {
    val id = record.id
    val bindings = record.behaviours.sorted().mapNotNull(style.behaviours::get)
    val hidden = record.flag(PropId.HIDDEN)
    if (hidden && bindings.none { it.transition }) return
    val enabled = record.flag(PropId.ENABLED, true)
    val scroll = bindings.all { it.scrollEnabled }
    val parent = record.parent?.let(store::record)
    val formInputs = FormInputs.current
    val dark = isSystemInDarkTheme()
    val appearance = NodeAppearance(record, style, dark)
    var m =
        modifier
            .limitSize(appearance.maxWidth, appearance.maxHeight)
            .sizeProp(record.props[PropId.WIDTH], true)
            .sizeProp(record.props[PropId.HEIGHT], false)
    val name = record.props[PropId.ID]?.label
    if (record.kind == NodeKind.BUTTON || record.kind == NodeKind.TEXT_INPUT ||
        record.kind == NodeKind.SEARCH_INPUT || record.kind == NodeKind.TOGGLE
    ) {
        m = m.commandFocus(record, name, enabled)
    }
    val label = record.props[PropId.A11Y_LABEL]?.label
    if (record.kind != NodeKind.TOGGLE && record.kind != NodeKind.CHECKBOX) {
        if (name != null) m = m.testTag(name).semantics { testTagsAsResourceId = true }
        // A duplicate plain description hides the language span on the spoken button text.
        val localizedTextNamesButton = record.kind == NodeKind.BUTTON && record.children.isEmpty() &&
            LocalRenderLanguage.current != null && !label.isNullOrEmpty() && label == record.text
        if (label != null && record.kind != NodeKind.DRAWING_SURFACE && !localizedTextNamesButton) {
            m = m.semantics { contentDescription = label }
        }
    }
    if (record.props[PropId.UTILITY_CLASSES]?.label?.split(' ')?.contains("animate-pulse") == true) {
        val opacity = if (ValueAnimator.areAnimatorsEnabled()) {
            val transition = rememberInfiniteTransition(label = "Pulse")
            transition.animateFloat(0.7f, 0.5f, infiniteRepeatable(tween(2000), RepeatMode.Reverse), label = "Opacity").value
        } else 0.7f
        m = m.alpha(opacity)
    }
    val shape = appearance.radius?.let { RoundedCornerShape(it.dp) } ?: RectangleShape
    appearance.background?.let { color -> m = m.background(color, shape) }
    appearance.border?.let { color -> m = m.border(2.dp, color, shape) }
    m = when (record.kind) {
        NodeKind.INSET_LIST -> m.fillMaxWidth()
        NodeKind.SEGMENTED_CONTROL -> m.selectableGroup()
        NodeKind.CHECKLIST_ROW -> m.fillMaxWidth().padding(vertical = 4.dp)
        else -> m
    }
    m = m.padding(appearance.padding.coerceAtLeast(0f).dp)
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
        val gap = record.length(PropId.SPACING).dp
        val spacing = Arrangement.spacedBy(gap)
        if (web != null) style.webView(web, m)
        else
            when (record.kind) {
                NodeKind.DRAWING_SURFACE -> EweDrawingSurface(record.props[PropId.ID]?.label ?: record.id.toString(),
                    { requireNotNull(style.graphics) { "This screen has no graphics provider" }.invoke() },
                    { store.onError?.invoke("Graphics", it.message ?: it.toString()) }, contentDescription = label, modifier = m)
                NodeKind.STACK, NodeKind.SEGMENTED_CONTROL, NodeKind.CHECKLIST_ROW -> {
                    val align = record.props[PropId.ALIGN]?.label
                    val nodes = record.children.mapNotNull(store::record)
                    val title = nodes.firstOrNull { it.kind == NodeKind.NAVIGATION_TITLE }
                    if (title != null) {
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
                    } else if (record.props[PropId.AXIS]?.label == "Horizontal") {
                        Row(
                            m,
                            horizontalArrangement =
                                if (appearance.centered) Arrangement.spacedBy(gap, Alignment.CenterHorizontally) else spacing,
                            verticalAlignment = when (align) {
                                "Center" -> Alignment.CenterVertically
                                "End" -> Alignment.Bottom
                                else -> Alignment.Top
                            },
                        ) { NamedForm(record) { children() } }
                    }
                    else if (record.children.lastOrNull()?.let(store::record)?.kind == NodeKind.BOTTOM_SHEET) {
                        val sheetId = record.children.last()
                        InlineSheetLayout(
                            m,
                            leading = {
                                Column(verticalArrangement = spacing) {
                                    record.children.dropLast(1).forEach { child ->
                                        key(store.record(child)?.renderIdentity ?: child) {
                                            RenderNode(store, bridge, child, style)
                                        }
                                    }
                                }
                            },
                            sheet = { key(sheetId) { RenderNode(store, bridge, sheetId, style) } },
                        )
                    } else
                        Column(
                            m,
                            verticalArrangement =
                                if (appearance.centered) Arrangement.spacedBy(gap, Alignment.CenterVertically) else spacing,
                            horizontalAlignment =
                                when (align) {
                                    "Center" -> Alignment.CenterHorizontally
                                    "End" -> Alignment.End
                                    else -> Alignment.Start
                                },
                        ) {
                            NamedForm(record) { children() }
                        }
                }
                NodeKind.TEXT -> ControlText(record, m, appearance, MaterialTheme.typography.bodyMedium,
                    if (parent?.kind == NodeKind.CHECKLIST_ROW && parent.flag(PropId.CHECKED)) TextDecoration.LineThrough else null)
                NodeKind.NAVIGATION_TITLE -> NavigationTitle(record, m, appearance)
                NodeKind.SHEET_TITLE -> SheetTitle(record, m, appearance)
                NodeKind.LIST_FOOTER -> ListFooter(record, m, appearance)
                NodeKind.IMAGE -> style.image(record.props[PropId.SOURCE]?.label.orEmpty(), m)
                NodeKind.BUTTON, NodeKind.TOOLBAR_BUTTON, NodeKind.SUBMIT_BUTTON, NodeKind.CANCEL_BUTTON, NodeKind.DESTRUCTIVE_BUTTON, NodeKind.CHECKMARK_BUTTON -> {
                    val onTap: () -> Unit = {
                        if (record.kind == NodeKind.SUBMIT_BUTTON && formInputs != null) {
                            formInputs.submit(record, parent, store::record, bridge)
                        } else {
                            bridge.send(EventId.TAP, id, record.props[PropId.VALUE]?.label.orEmpty())
                        }
                    }
                    val label: @Composable () -> Unit = {
                        StyledLabel(record, appearance, enabled)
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
                    } else when (record.kind) {
                        NodeKind.DESTRUCTIVE_BUTTON -> DestructiveButton(onTap, m, enabled, label)
                        NodeKind.TOOLBAR_BUTTON -> ToolbarButton(onTap, m, enabled, label)
                        NodeKind.CANCEL_BUTTON -> CancelButton(onTap, m, enabled, label)
                        NodeKind.SUBMIT_BUTTON -> SubmitButton(onTap, m, enabled, label)
                        NodeKind.CHECKMARK_BUTTON -> CheckmarkButton(record, record.flag(PropId.CHECKED), onTap)
                        else -> Button(onTap, m, enabled) { label() }
                    }
                }
                NodeKind.SEARCH_INPUT -> SearchInput(record, bridge, m, enabled)
                NodeKind.TEXT_INPUT -> {
                    val name = record.props[PropId.ID]?.label
                    val serverValue = record.props[PropId.VALUE]?.label.orEmpty()
                    var value by remember(record, serverValue) {
                        mutableStateOf(formInputs?.draft(name) ?: serverValue)
                    }
                    DisposableEffect(formInputs, record, serverValue) {
                        formInputs?.fields?.set(record) { value }
                        onDispose { formInputs?.fields?.remove(record) }
                    }
                    TextField(
                        value,
                        {
                            value = it
                            formInputs?.setDraft(name, it)
                            bridge.send(EventId.CHANGE, id, it)
                        },
                        m,
                        enabled = enabled,
                        singleLine = true,
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                        keyboardActions =
                            KeyboardActions(onDone = { bridge.send(EventId.SUBMIT, id, value) }),
                        placeholder = { Text(record.props[PropId.PLACEHOLDER]?.label.orEmpty()) },
                    )
                }
                NodeKind.TOGGLE -> {
                    val title = record.text ?: label
                    val description = label ?: title
                    var semantics: Modifier = Modifier
                    if (name != null) semantics = semantics.testTag(name).semantics { testTagsAsResourceId = true }
                    if (description != null) semantics = semantics.semantics { contentDescription = description }
                    Row(m, horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically) {
                        if (title != null) Text(title, Modifier.weight(1f, fill = false).clearAndSetSemantics {})
                        Switch(
                            checked = record.flag(PropId.CHECKED),
                            onCheckedChange = { bridge.send(EventId.CHANGE, id, checked = it) },
                            modifier = semantics,
                            enabled = enabled,
                        )
                    }
                }
                NodeKind.CHECKBOX -> {
                    val title = record.text
                    val description = label ?: title
                    val state = record.checkboxState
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
                            onClick = { bridge.send(EventId.CHANGE, id, checked = state != ToggleableState.On) },
                            modifier = semantics,
                            enabled = enabled,
                        )
                        if (title != null) Text(title, Modifier.clearAndSetSemantics {})
                    }
                }
                NodeKind.LIST, NodeKind.INSET_LIST ->
                    InsetList(record.children, m, spacing, scroll) { RenderNode(store, bridge, it, style) }
                NodeKind.SCROLL ->
                    Column(m.verticalScroll(rememberScrollState(), enabled = scroll)) { children() }
                NodeKind.SPACER -> Spacer(m)
                NodeKind.MODAL -> {
                    ModalComponent.Render(record, store, bridge, m, children)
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
        record.children.mapNotNull(store::record)
            .firstOrNull { it.kind == NodeKind.CANCEL_BUTTON }
            ?.let { bridge.send(EventId.TAP, it.id) }
        Unit
    }
    if (record.kind == NodeKind.CONFIRMATION_DIALOG) {
        ConfirmationDialog(record.children.mapNotNull(store::record), m, dismiss) { RenderNode(store, bridge, it.id, style) }
    } else if (bindings.any { it.dialog }) {
        var open by remember(record) { mutableStateOf(true) }
        if (open)
            Dialog(onDismissRequest = { if (bindings.any { it.dismiss }) open = false }) {
                display()
            }
    } else display()
}


@Composable
internal fun StyledLabel(record: NodeRecord, appearance: NodeAppearance, enabled: Boolean) {
    val language = LocalRenderLanguage.current
    val text = record.text.orEmpty()
    // Android reads the language from a span on the text, independent of the font style.
    val spokenText = remember(text, language) {
        if (language == null || text.isEmpty()) AnnotatedString(text)
        else AnnotatedString(text, SpanStyle(localeList = LocaleList(language)))
    }
    Text(
        spokenText,
        color = if (enabled) appearance.foreground ?: Color.Unspecified else Color.Unspecified,
        style = appearance.font ?: LocalTextStyle.current,
        fontSize = appearance.fontSize?.sp ?: androidx.compose.ui.unit.TextUnit.Unspecified,
        lineHeight = appearance.lineHeight?.sp ?: androidx.compose.ui.unit.TextUnit.Unspecified,
    )
}
