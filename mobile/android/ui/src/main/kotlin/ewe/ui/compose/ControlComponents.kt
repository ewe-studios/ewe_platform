package ewe.ui.compose

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.semantics.testTagsAsResourceId
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import ewe.ui.EventId
import ewe.ui.NodeKind
import ewe.ui.PropId
import ewe.ui.runtime.EventBridge
import ewe.ui.runtime.NodeRecord
import ewe.ui.runtime.NodeStore
import kotlin.math.ln
import kotlin.math.pow
import kotlin.math.round

/** Validated slider bounds, step size, and scale mapping. */
internal data class SliderSpec(
    val min: Float,
    val max: Float,
    val step: Float,
    val logarithmic: Boolean,
) {
    companion object {
        fun fromNode(record: NodeRecord): SliderSpec {
            val min = record.props[PropId.RANGE_MIN]?.label?.toFloatOrNull()
                ?.takeIf { it.isFinite() } ?: 0f
            val max = record.props[PropId.RANGE_MAX]?.label?.toFloatOrNull()
                ?.takeIf { it.isFinite() }?.coerceAtLeast(min) ?: maxOf(min, 100f)
            val step = record.props[PropId.RANGE_STEP]?.label?.toFloatOrNull()
                ?.takeIf { it.isFinite() && it > 0f } ?: 1f
            val scale = record.props[PropId.SLIDER_SCALE]?.label?.lowercase()
            val logarithmic = (scale == "log" || scale == "logarithmic") && min > 0f && max > min
            return SliderSpec(min, max, step, logarithmic)
        }
    }

    /** Snap one raw numeric value to the closest valid step in range. */
    fun snap(raw: Float): Float {
        if (max <= min) return min
        val clamped = raw.coerceIn(min, max)
        val stepsFromMin = round((clamped - min) / step)
        return (min + stepsFromMin * step).coerceIn(min, max)
    }

    /** Convert one domain value into a normalized track position in 0..1. */
    fun position(value: Float): Float {
        if (max <= min) return 0f
        val snapped = snap(value)
        return if (logarithmic) {
            ((ln(snapped.toDouble()) - ln(min.toDouble())) /
                (ln(max.toDouble()) - ln(min.toDouble()))).toFloat().coerceIn(0f, 1f)
        } else {
            ((snapped - min) / (max - min)).coerceIn(0f, 1f)
        }
    }

    /** Convert one normalized track position in 0..1 into a snapped domain value. */
    fun valueAt(position: Float): Float {
        if (max <= min) return min
        val clamped = position.coerceIn(0f, 1f)
        val raw = if (logarithmic) {
            (min * (max / min).toDouble().pow(clamped.toDouble())).toFloat()
        } else {
            min + clamped * (max - min)
        }
        return snap(raw)
    }

    /** Format a snapped value for wire event dispatch. */
    fun formatValue(value: Float): String {
        val snapped = snap(value)
        return if (snapped % 1f == 0f) snapped.toLong().toString() else snapped.toString()
    }

    /** Read the current snapped value from a slider node. */
    fun parseValue(record: NodeRecord): Float =
        snap(record.props[PropId.VALUE]?.label?.toFloatOrNull() ?: min)

    /** Read the current lower and upper bounds for a range slider node. */
    fun parseRange(record: NodeRecord, store: NodeStore): Pair<Float, Float> {
        val thumbs = record.children.mapNotNull(store::record)
        if (thumbs.size >= 2) {
            val lower = parseValue(thumbs[0])
            val upper = parseValue(thumbs[1]).coerceAtLeast(lower)
            return lower to upper
        }
        val text = record.props[PropId.VALUE]?.label.orEmpty()
        val parts = text.split(",", "..").mapNotNull { it.trim().toFloatOrNull() }
        if (parts.size >= 2) {
            val lower = snap(parts[0])
            val upper = snap(parts[1]).coerceAtLeast(lower)
            return lower to upper
        }
        return min to max
    }
}

@Composable
internal fun SegmentedControl(
    nodes: List<NodeRecord>, bridge: EventBridge, style: ScreenStyle, dark: Boolean, m: Modifier,
) {
    val isMaterial = LocalDesignStyle.current == EweDesignStyle.MATERIAL
    if (nodes.size > 3) {
        ScrollableTabsBar(nodes, bridge, style, dark, isMaterial, m)
        return
    }
    SingleChoiceSegmentedButtonRow(m.fillMaxWidth()) {
        nodes.forEachIndexed { index, child ->
            key(child.id) {
                val childSelected = child.flag(PropId.CHECKED)
                val childTagMod = child.props[PropId.ID]?.label?.let { tag ->
                    Modifier
                        .testTag(tag)
                        .semantics {
                            testTagsAsResourceId = true
                            selected = childSelected
                        }
                } ?: Modifier
                SegmentedButton(
                    selected = childSelected,
                    onClick = { bridge.send(EventId.TAP, child.id, child.props[PropId.VALUE]?.label.orEmpty()) },
                    modifier = childTagMod,
                    enabled = child.flag(PropId.ENABLED, true),
                    shape = SegmentedButtonDefaults.itemShape(index, nodes.size),
                ) { StyledLabel(child, NodeAppearance(child, style, dark), child.flag(PropId.ENABLED, true), singleLine = true) }
            }
        }
    }
}

@Composable
private fun ScrollableTabsBar(
    nodes: List<NodeRecord>,
    bridge: EventBridge,
    style: ScreenStyle,
    dark: Boolean,
    isMaterial: Boolean,
    modifier: Modifier,
) {
    val activeIndicatorColor = if (isMaterial) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface
    val activeTextColor = if (isMaterial) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface
    val inactiveTextColor = MaterialTheme.colorScheme.onSurfaceVariant
    val allClasses = nodes.flatMap { it.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty() }
    val isPill = "kit-tabs-gallery-pill" in allClasses
    val isOutline = "kit-tabs-gallery-outline" in allClasses
    val showUnderline = !isPill && !isOutline
    Column(modifier.fillMaxWidth().clipToBounds()) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(if (isPill || isOutline || !isMaterial) 6.dp else 0.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            nodes.forEach { child ->
                key(child.id) {
                    val selected = child.flag(PropId.CHECKED)
                    val enabled = child.flag(PropId.ENABLED, true)
                    val app = NodeAppearance(child, style, dark)
                    val tabShape = when {
                        isPill -> RoundedCornerShape(999.dp)
                        isOutline -> RoundedCornerShape(6.dp)
                        else -> RoundedCornerShape(0.dp)
                    }
                    val tabBg = when {
                        isPill && selected -> if (isMaterial) {
                            MaterialTheme.colorScheme.secondaryContainer
                        } else {
                            MaterialTheme.colorScheme.onSurface
                        }
                        isOutline && selected -> MaterialTheme.colorScheme.surface
                        else -> Color.Transparent
                    }
                    val labelColor = when {
                        !enabled -> inactiveTextColor.copy(alpha = 0.38f)
                        isPill && selected -> if (isMaterial) {
                            MaterialTheme.colorScheme.onSecondaryContainer
                        } else {
                            MaterialTheme.colorScheme.surface
                        }
                        selected -> activeTextColor
                        else -> inactiveTextColor
                    }
                    val childTagMod = child.props[PropId.ID]?.label?.let { tag ->
                        Modifier
                            .testTag(tag)
                            .semantics {
                                testTagsAsResourceId = true
                                this.selected = selected
                            }
                    } ?: Modifier
                    var tabMod: Modifier = childTagMod
                        .width(IntrinsicSize.Max)
                        .clip(tabShape)
                        .background(tabBg, tabShape)
                    if (isOutline && selected) {
                        tabMod = tabMod.border(1.dp, MaterialTheme.colorScheme.outlineVariant, tabShape)
                    }
                    tabMod = tabMod
                        .clickable(enabled = enabled) {
                            bridge.send(EventId.TAP, child.id, child.props[PropId.VALUE]?.label.orEmpty())
                        }
                        .padding(horizontal = 14.dp)
                    Column(
                        modifier = tabMod,
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        Box(
                            modifier = Modifier.padding(vertical = if (showUnderline) 10.dp else 7.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            StyledLabel(
                                record = child,
                                appearance = app,
                                enabled = enabled,
                                singleLine = true,
                                overrideColor = labelColor,
                            )
                        }
                        if (showUnderline) {
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .height(3.dp)
                                    .background(
                                        color = if (selected) activeIndicatorColor else Color.Transparent,
                                        shape = RoundedCornerShape(topStart = 3.dp, topEnd = 3.dp),
                                    ),
                            )
                        }
                    }
                }
            }
        }
        if (showUnderline) {
            HorizontalDivider(thickness = 1.dp, color = MaterialTheme.colorScheme.outlineVariant)
        }
    }
}

@Composable
internal fun ChecklistRow(
    record: NodeRecord, nodes: List<NodeRecord>, bridge: EventBridge, m: Modifier,
    child: @Composable (NodeRecord) -> Unit,
) {
    val toggle = nodes.firstOrNull { it.kind == NodeKind.CHECKMARK_BUTTON }
    val delete = nodes.firstOrNull { it.kind == NodeKind.DESTRUCTIVE_BUTTON }
    ListItem(
        modifier = m,
        leadingContent = toggle?.let { action -> {
            CheckmarkButton(action, record.flag(PropId.CHECKED)) {
                bridge.send(EventId.TAP, action.id, action.props[PropId.VALUE]?.label.orEmpty())
            }
        } },
        trailingContent = delete?.let { action -> { child(action) } },
    ) {
        Column { nodes.filter { it !== toggle && it !== delete }.forEach { child(it) } }
    }
}

@Composable
internal fun ConfirmationDialog(
    nodes: List<NodeRecord>, m: Modifier, dismiss: () -> Unit,
    child: @Composable (NodeRecord) -> Unit,
) {
    fun control(kind: UShort) = nodes.firstOrNull { it.kind == kind }
    val title = control(NodeKind.SHEET_TITLE)
    val cancel = control(NodeKind.CANCEL_BUTTON)
    val confirm = control(NodeKind.DESTRUCTIVE_BUTTON) ?: control(NodeKind.SUBMIT_BUTTON)
    val other = nodes.filter { it !== title && it !== cancel && it !== confirm }
    AlertDialog(
        onDismissRequest = dismiss,
        modifier = m,
        title = title?.let { node -> { child(node) } },
        text = if (other.isEmpty()) null else { {
            Column { other.forEach { child(it) } }
        } },
        confirmButton = { confirm?.let { child(it) } },
        dismissButton = cancel?.let { node -> { child(node) } },
    )
}

@Composable
internal fun CheckmarkButton(node: NodeRecord, checked: Boolean, onTap: () -> Unit) {
    Checkbox(
        checked = checked,
        onCheckedChange = { onTap() },
        enabled = node.flag(PropId.ENABLED, true),
        modifier = Modifier.semantics { contentDescription = node.props[PropId.A11Y_LABEL]?.label ?: node.text.orEmpty() },
    )
}

@Composable
internal fun DestructiveButton(onTap: () -> Unit, modifier: Modifier, enabled: Boolean, label: @Composable () -> Unit) {
    TextButton(
        onClick = onTap,
        modifier = modifier.defaultMinSize(minHeight = 38.dp),
        enabled = enabled,
        colors = ButtonDefaults.textButtonColors(contentColor = MaterialTheme.colorScheme.error),
        contentPadding = PaddingValues(horizontal = 14.dp, vertical = 8.dp),
    ) { label() }
}

@Composable
internal fun ToolbarButton(onTap: () -> Unit, modifier: Modifier, enabled: Boolean, label: @Composable () -> Unit) {
    FilledTonalButton(
        onClick = onTap,
        modifier = modifier.defaultMinSize(minHeight = 38.dp),
        enabled = enabled,
        contentPadding = PaddingValues(horizontal = 14.dp, vertical = 8.dp),
    ) { label() }
}

@Composable
internal fun CancelButton(onTap: () -> Unit, modifier: Modifier, enabled: Boolean, label: @Composable () -> Unit) {
    OutlinedButton(
        onClick = onTap,
        modifier = modifier.defaultMinSize(minHeight = 38.dp),
        enabled = enabled,
        contentPadding = PaddingValues(horizontal = 14.dp, vertical = 8.dp),
    ) { label() }
}

@Composable
internal fun SubmitButton(onTap: () -> Unit, modifier: Modifier, enabled: Boolean, label: @Composable () -> Unit) {
    Button(
        onClick = onTap,
        modifier = modifier.defaultMinSize(minHeight = 38.dp),
        enabled = enabled,
        contentPadding = PaddingValues(horizontal = 14.dp, vertical = 8.dp),
    ) { label() }
}

@OptIn(ExperimentalComposeUiApi::class)
@Composable
internal fun RadioControl(
    record: NodeRecord,
    bridge: EventBridge,
    appearance: NodeAppearance,
    enabled: Boolean,
    name: String?,
    label: String?,
    modifier: Modifier,
    children: @Composable () -> Unit,
) {
    val title = record.text
    val description = label ?: title
    var semanticsModifier: Modifier = Modifier.commandFocus(record, name, enabled)
    if (name != null) {
        semanticsModifier = semanticsModifier.testTag(name).semantics { testTagsAsResourceId = true }
    }
    if (description != null) {
        semanticsModifier = semanticsModifier.semantics { contentDescription = description }
    }
    val onSelect: () -> Unit = {
        bridge.send(EventId.TAP, record.id, record.props[PropId.VALUE]?.label.orEmpty())
    }
    val classes = record.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
    val isSelectOption = "select-option" in classes ||
        "kit-alert-choice" in classes ||
        appearance.menuCheckedSymbol != null
    if (isSelectOption) {
        val isMaterial = LocalDesignStyle.current == EweDesignStyle.MATERIAL
        val selected = record.flag(PropId.CHECKED)
        val rowShape = if (isMaterial) RoundedCornerShape(8.dp) else RoundedCornerShape(6.dp)
        val rowBg = when {
            selected && isMaterial -> MaterialTheme.colorScheme.secondaryContainer
            selected -> MaterialTheme.colorScheme.surfaceContainerHighest
            else -> Color.Transparent
        }
        val rowFg = when {
            !enabled -> MaterialTheme.colorScheme.onSurface.copy(alpha = 0.38f)
            selected && isMaterial -> MaterialTheme.colorScheme.onSecondaryContainer
            else -> MaterialTheme.colorScheme.onSurface
        }
        val rowSemantics = semanticsModifier.semantics(mergeDescendants = true) {
            this.selected = selected
            if (!enabled) disabled()
        }
        Row(
            modifier = modifier
                .then(rowSemantics)
                .fillMaxWidth()
                .defaultMinSize(minHeight = if (isMaterial) 44.dp else 34.dp)
                .clip(rowShape)
                .background(rowBg, rowShape)
                .clickable(enabled = enabled, onClick = onSelect)
                .padding(horizontal = 12.dp, vertical = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                CompositionLocalProvider(LocalContentColor provides rowFg) {
                    if (!title.isNullOrEmpty()) {
                        Text(
                            text = title,
                            color = rowFg,
                            style = MaterialTheme.typography.bodyMedium,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                        )
                    } else if (!description.isNullOrEmpty() && record.children.isEmpty()) {
                        Text(
                            text = description,
                            color = rowFg,
                            style = MaterialTheme.typography.bodyMedium,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                        )
                    } else {
                        children()
                    }
                }
            }
            if (selected) {
                CompositionLocalProvider(LocalContentColor provides rowFg) {
                    DefaultEweIcon("check", Modifier.size(16.dp))
                }
            }
        }
        return
    }
    Row(
        modifier,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(
            selected = record.flag(PropId.CHECKED),
            onClick = onSelect,
            modifier = semanticsModifier,
            enabled = enabled,
        )
        if (!title.isNullOrEmpty()) {
            ControlText(
                record,
                Modifier.clickable(enabled = enabled, onClick = onSelect).clearAndSetSemantics {},
                appearance,
                MaterialTheme.typography.bodyMedium,
            )
        }
        children()
    }
}

@Composable
internal fun ToggleButtonControl(
    record: NodeRecord,
    bridge: EventBridge,
    appearance: NodeAppearance,
    enabled: Boolean,
    modifier: Modifier,
    children: @Composable () -> Unit,
) {
    val pressed = record.flag(PropId.CHECKED)
    FilterChip(
        selected = pressed,
        onClick = { bridge.send(EventId.CHANGE, record.id, checked = !pressed) },
        label = {
            Row(
                horizontalArrangement = Arrangement.spacedBy(4.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                children()
                if (!record.text.isNullOrEmpty()) {
                    StyledLabel(record, appearance, enabled, singleLine = true)
                }
            }
        },
        modifier = modifier,
        enabled = enabled,
    )
}

internal fun isTextAreaReadOnly(classes: List<String>): Boolean = "input-read-only" in classes

@Composable
internal fun TextAreaControl(
    record: NodeRecord,
    bridge: EventBridge,
    formInputs: SheetInputs?,
    appearance: NodeAppearance,
    classes: List<String>,
    enabled: Boolean,
    modifier: Modifier,
) {
    if ("editor-code-surface" in classes) {
        CodeEditorControl(record, bridge, formInputs, appearance, classes, enabled, modifier)
        return
    }
    val name = record.props[PropId.ID]?.label
    val serverValue = record.props[PropId.VALUE]?.label.orEmpty()
    val placeholderText = record.props[PropId.PLACEHOLDER]?.label.orEmpty()
    val readOnly = isTextAreaReadOnly(classes)
    var value by remember(record.renderIdentity, serverValue) {
        mutableStateOf(formInputs?.draft(name) ?: serverValue)
    }
    DisposableEffect(formInputs, record, serverValue) {
        formInputs?.fields?.set(record) { value }
        onDispose { formInputs?.fields?.remove(record) }
    }
    val hasOwnChrome = (appearance.background != null && appearance.background.alpha > 0f) ||
        appearance.border != null || "kit-form-bio" in classes
    if (hasOwnChrome) {
        val inputColor = appearance.foreground ?: MaterialTheme.colorScheme.onSurface
        val hintColor = appearance.placeholderColor ?: MaterialTheme.colorScheme.onSurfaceVariant
        val textStyle = (appearance.font ?: MaterialTheme.typography.bodyMedium).copy(
            color = if (enabled) inputColor else inputColor.copy(alpha = 0.5f),
            fontSize = appearance.fontSize?.sp
                ?: (appearance.font ?: MaterialTheme.typography.bodyMedium).fontSize,
            fontFamily = appearance.fontFamily ?: (appearance.font ?: MaterialTheme.typography.bodyMedium).fontFamily,
        )
        val innerPad = if (appearance.paddingInsets.isNonZero) {
            appearance.paddingInsets.toPaddingValues()
        } else {
            PaddingValues(horizontal = 10.dp, vertical = 8.dp)
        }
        BasicTextField(
            value = value,
            onValueChange = {
                if (!readOnly) {
                    value = it
                    formInputs?.setDraft(name, it)
                    bridge.send(EventId.CHANGE, record.id, it)
                }
            },
            modifier = modifier.defaultMinSize(minHeight = (appearance.minHeight ?: 84f).dp),
            enabled = enabled,
            readOnly = readOnly,
            singleLine = false,
            minLines = 3,
            textStyle = textStyle,
            cursorBrush = SolidColor(MaterialTheme.colorScheme.primary),
            decorationBox = { innerTextField ->
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(innerPad),
                    contentAlignment = Alignment.TopStart,
                ) {
                    if (value.isEmpty() && placeholderText.isNotEmpty()) {
                        Text(placeholderText, style = textStyle.copy(color = hintColor))
                    }
                    innerTextField()
                }
            },
        )
    } else {
        OutlinedTextField(
            value = value,
            onValueChange = {
                if (!readOnly) {
                    value = it
                    formInputs?.setDraft(name, it)
                    bridge.send(EventId.CHANGE, record.id, it)
                }
            },
            modifier = modifier,
            enabled = enabled,
            readOnly = readOnly,
            singleLine = false,
            minLines = 3,
            placeholder = { Text(placeholderText) },
        )
    }
}

@Composable
internal fun ToolbarControl(
    record: NodeRecord,
    appearance: NodeAppearance,
    spacing: Arrangement.HorizontalOrVertical,
    modifier: Modifier,
    children: @Composable () -> Unit,
) {
    val vertical = record.props[PropId.AXIS]?.label == "Vertical" || appearance.layout == "vertical"
    Surface(modifier = modifier, shape = appearance.shape, tonalElevation = 1.dp) {
        if (vertical) {
            Column(
                verticalArrangement = spacing,
                horizontalAlignment = Alignment.CenterHorizontally,
            ) { children() }
        } else {
            Row(
                horizontalArrangement = spacing,
                verticalAlignment = Alignment.CenterVertically,
            ) { children() }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun SliderControl(
    record: NodeRecord,
    bridge: EventBridge,
    enabled: Boolean,
    modifier: Modifier,
) {
    val spec = remember(
        record.props[PropId.RANGE_MIN],
        record.props[PropId.RANGE_MAX],
        record.props[PropId.RANGE_STEP],
        record.props[PropId.SLIDER_SCALE],
    ) { SliderSpec.fromNode(record) }
    val serverValue = spec.parseValue(record)
    var lastSent by remember(record.renderIdentity) { mutableStateOf(spec.formatValue(serverValue)) }
    val sliderState = remember(record.renderIdentity, spec) {
        SliderState(
            value = spec.position(serverValue),
            trackRange = 0f..1f,
        )
    }
    LaunchedEffect(serverValue, spec) {
        val target = spec.position(serverValue)
        if (!sliderState.isDragging && sliderState.value != target) {
            sliderState.value = target
            lastSent = spec.formatValue(serverValue)
        }
    }
    val onSlide: (Float) -> Unit = { nextPosition ->
        sliderState.value = nextPosition
        val snapped = spec.valueAt(nextPosition)
        val formatted = spec.formatValue(snapped)
        if (formatted != lastSent) {
            lastSent = formatted
            bridge.send(EventId.CHANGE, record.id, formatted)
        }
    }
    val classes = record.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
    val hslaChannel = when {
        "picker-slider-hue" in classes -> HslaChannel.HUE
        "picker-slider-saturation" in classes -> HslaChannel.SATURATION
        "picker-slider-lightness" in classes -> HslaChannel.LIGHTNESS
        "picker-slider-alpha" in classes -> HslaChannel.ALPHA
        else -> null
    }
    if (hslaChannel != null) {
        val hue = classes.firstNotNullOfOrNull {
            if (it.startsWith("picker-hsla-h-")) it.removePrefix("picker-hsla-h-").toFloatOrNull() else null
        } ?: if (hslaChannel == HslaChannel.HUE) serverValue else 0f
        val sat = (classes.firstNotNullOfOrNull {
            if (it.startsWith("picker-hsla-s-")) it.removePrefix("picker-hsla-s-").toFloatOrNull() else null
        } ?: if (hslaChannel == HslaChannel.SATURATION) serverValue else 100f) / 100f
        val light = (classes.firstNotNullOfOrNull {
            if (it.startsWith("picker-hsla-l-")) it.removePrefix("picker-hsla-l-").toFloatOrNull() else null
        } ?: if (hslaChannel == HslaChannel.LIGHTNESS) serverValue else 50f) / 100f
        val thumbColor = when (hslaChannel) {
            HslaChannel.HUE -> hslToColor(sliderState.value * 360f, 1f, 0.5f)
            HslaChannel.SATURATION -> hslToColor(hue, sliderState.value, light)
            HslaChannel.LIGHTNESS -> hslToColor(hue, sat, sliderState.value)
            HslaChannel.ALPHA -> hslToColor(hue, sat, light, sliderState.value)
        }
        val outlineColor = MaterialTheme.colorScheme.outlineVariant
        Slider(
            state = sliderState,
            onValueChange = onSlide,
            modifier = modifier,
            enabled = enabled,
            thumb = {
                Box(
                    Modifier
                        .size(20.dp)
                        .background(Color.White, CircleShape)
                        .border(1.dp, outlineColor, CircleShape)
                        .padding(2.5.dp)
                        .background(thumbColor, CircleShape),
                )
            },
            track = {
                HslaSliderTrack(
                    channel = hslaChannel,
                    hue = hue,
                    saturation = sat,
                    lightness = light,
                    outlineColor = outlineColor,
                )
            },
        )
        return
    }
    val isMaterial = LocalDesignStyle.current == EweDesignStyle.MATERIAL
    val sliderColors = if (isMaterial) {
        SliderDefaults.colors()
    } else {
        SliderDefaults.colors(
            thumbColor = MaterialTheme.colorScheme.onSurface,
            activeTrackColor = MaterialTheme.colorScheme.onSurface,
            inactiveTrackColor = MaterialTheme.colorScheme.outlineVariant,
        )
    }
    Slider(
        state = sliderState,
        onValueChange = onSlide,
        modifier = modifier,
        enabled = enabled,
        colors = sliderColors,
    )
}

private enum class HslaChannel {
    HUE,
    SATURATION,
    LIGHTNESS,
    ALPHA,
}

internal fun hslToColor(hueDegrees: Float, saturation: Float, lightness: Float, alpha: Float = 1f): Color {
    val h = ((hueDegrees % 360f) + 360f) % 360f
    val s = saturation.coerceIn(0f, 1f)
    val l = lightness.coerceIn(0f, 1f)
    val c = (1f - kotlin.math.abs(2f * l - 1f)) * s
    val x = c * (1f - kotlin.math.abs((h / 60f) % 2f - 1f))
    val m = l - c / 2f
    val (r1, g1, b1) = when {
        h < 60f -> Triple(c, x, 0f)
        h < 120f -> Triple(x, c, 0f)
        h < 180f -> Triple(0f, c, x)
        h < 240f -> Triple(0f, x, c)
        h < 300f -> Triple(x, 0f, c)
        else -> Triple(c, 0f, x)
    }
    return Color(
        red = (r1 + m).coerceIn(0f, 1f),
        green = (g1 + m).coerceIn(0f, 1f),
        blue = (b1 + m).coerceIn(0f, 1f),
        alpha = alpha.coerceIn(0f, 1f),
    )
}

@Composable
private fun HslaSliderTrack(
    channel: HslaChannel,
    hue: Float,
    saturation: Float,
    lightness: Float,
    outlineColor: Color,
) {
    val colors = remember(channel, hue, saturation, lightness) {
        when (channel) {
            HslaChannel.HUE -> listOf(
                hslToColor(0f, 1f, 0.5f),
                hslToColor(60f, 1f, 0.5f),
                hslToColor(120f, 1f, 0.5f),
                hslToColor(180f, 1f, 0.5f),
                hslToColor(240f, 1f, 0.5f),
                hslToColor(300f, 1f, 0.5f),
                hslToColor(360f, 1f, 0.5f),
            )
            HslaChannel.SATURATION -> listOf(
                hslToColor(hue, 0f, lightness),
                hslToColor(hue, 1f, lightness),
            )
            HslaChannel.LIGHTNESS -> listOf(
                Color.Black,
                hslToColor(hue, saturation, 0.5f),
                Color.White,
            )
            HslaChannel.ALPHA -> listOf(
                hslToColor(hue, saturation, lightness, 0f),
                hslToColor(hue, saturation, lightness, 1f),
            )
        }
    }
    val shape = RoundedCornerShape(6.dp)
    Canvas(
        Modifier
            .fillMaxWidth()
            .height(12.dp)
            .clip(shape)
            .border(0.75.dp, outlineColor, shape),
    ) {
        if (channel == HslaChannel.ALPHA) {
            val cell = 4.dp.toPx()
            val cols = (size.width / cell).toInt() + 1
            val rows = (size.height / cell).toInt() + 1
            for (r in 0 until rows) {
                for (c in 0 until cols) {
                    val checker = if ((r + c) % 2 == 0) Color(0xFFFFFFFF) else Color(0xFFD4D4D4)
                    drawRect(
                        color = checker,
                        topLeft = Offset(c * cell, r * cell),
                        size = Size(cell, cell),
                    )
                }
            }
        }
        drawRect(brush = Brush.horizontalGradient(colors))
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun RangeSliderControl(
    record: NodeRecord,
    store: NodeStore,
    bridge: EventBridge,
    enabled: Boolean,
    modifier: Modifier,
) {
    val spec = remember(
        record.props[PropId.RANGE_MIN],
        record.props[PropId.RANGE_MAX],
        record.props[PropId.RANGE_STEP],
        record.props[PropId.SLIDER_SCALE],
    ) { SliderSpec.fromNode(record) }
    val thumbs = record.children.mapNotNull(store::record)
    val (serverLower, serverUpper) = spec.parseRange(record, store)
    var lastSentLower by remember(record.renderIdentity, serverLower) { mutableStateOf(spec.formatValue(serverLower)) }
    var lastSentUpper by remember(record.renderIdentity, serverUpper) { mutableStateOf(spec.formatValue(serverUpper)) }
    val rangeSliderState = remember(record.renderIdentity, spec) {
        RangeSliderState(
            startValue = spec.position(serverLower),
            endValue = spec.position(serverUpper),
            trackRange = 0f..1f,
        )
    }
    LaunchedEffect(serverLower, serverUpper, spec) {
        val targetStart = spec.position(serverLower)
        val targetEnd = spec.position(serverUpper)
        if (rangeSliderState.startValue != targetStart) {
            rangeSliderState.startValue = targetStart
        }
        if (rangeSliderState.endValue != targetEnd) {
            rangeSliderState.endValue = targetEnd
        }
    }
    val isMaterial = LocalDesignStyle.current == EweDesignStyle.MATERIAL
    val sliderColors = if (isMaterial) {
        SliderDefaults.colors()
    } else {
        SliderDefaults.colors(
            thumbColor = MaterialTheme.colorScheme.onSurface,
            activeTrackColor = MaterialTheme.colorScheme.onSurface,
            inactiveTrackColor = MaterialTheme.colorScheme.outlineVariant,
        )
    }
    RangeSlider(
        state = rangeSliderState,
        onValueChange = { nextRange ->
            rangeSliderState.startValue = nextRange.start
            rangeSliderState.endValue = nextRange.endInclusive
            val nextLower = spec.valueAt(nextRange.start)
            val nextUpper = spec.valueAt(nextRange.endInclusive).coerceAtLeast(nextLower)
            val lowerText = spec.formatValue(nextLower)
            val upperText = spec.formatValue(nextUpper)
            if (thumbs.size >= 2) {
                if (lowerText != lastSentLower) {
                    lastSentLower = lowerText
                    bridge.send(EventId.CHANGE, thumbs[0].id, lowerText)
                }
                if (upperText != lastSentUpper) {
                    lastSentUpper = upperText
                    bridge.send(EventId.CHANGE, thumbs[1].id, upperText)
                }
            } else {
                val combined = "$lowerText,$upperText"
                if (combined != "$lastSentLower,$lastSentUpper") {
                    lastSentLower = lowerText
                    lastSentUpper = upperText
                    bridge.send(EventId.CHANGE, record.id, combined)
                }
            }
        },
        modifier = modifier.semantics { if (!enabled) disabled() },
        enabled = enabled,
        colors = sliderColors,
    )
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun SelectControl(
    record: NodeRecord,
    bridge: EventBridge,
    enabled: Boolean,
    spacing: Arrangement.Vertical,
    modifier: Modifier,
    children: @Composable () -> Unit,
) {
    val expanded = record.flag(PropId.EXPANDED)
    val currentValue = record.props[PropId.VALUE]?.label.orEmpty()
    val stateModifier = modifier.semantics {
        stateDescription = if (expanded) "Expanded" else "Collapsed"
    }
    if (record.children.isNotEmpty()) {
        Column(stateModifier, verticalArrangement = spacing) { children() }
    } else {
        ExposedDropdownMenuBox(
            expanded = expanded,
            onExpandedChange = {
                if (enabled) bridge.send(EventId.TAP, record.id, currentValue)
            },
            modifier = stateModifier,
        ) {
            OutlinedTextField(
                value = currentValue,
                onValueChange = {},
                readOnly = true,
                enabled = enabled,
                singleLine = true,
                modifier = Modifier.menuAnchor(ExposedDropdownMenuAnchorType.PrimaryNotEditable, enabled),
                placeholder = { Text(record.props[PropId.PLACEHOLDER]?.label.orEmpty()) },
                trailingIcon = { ExposedDropdownMenuDefaults.TrailingIcon(expanded = expanded) },
            )
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun ComboboxControl(
    record: NodeRecord,
    bridge: EventBridge,
    formInputs: SheetInputs?,
    enabled: Boolean,
    spacing: Arrangement.Vertical,
    modifier: Modifier,
    children: @Composable () -> Unit,
) {
    val expanded = record.flag(PropId.EXPANDED)
    val name = record.props[PropId.ID]?.label
    val serverValue = record.props[PropId.VALUE]?.label.orEmpty()
    val stateModifier = modifier.semantics {
        stateDescription = if (expanded) "Expanded" else "Collapsed"
    }
    if (record.children.isNotEmpty()) {
        Column(stateModifier, verticalArrangement = spacing) {
            NamedForm(record) { children() }
        }
    } else {
        ExposedDropdownMenuBox(
            expanded = expanded,
            onExpandedChange = {
                if (enabled) bridge.send(EventId.TAP, record.id, serverValue)
            },
            modifier = stateModifier,
        ) {
            var value by remember(record.renderIdentity, serverValue) {
                mutableStateOf(formInputs?.draft(name) ?: serverValue)
            }
            DisposableEffect(formInputs, record, serverValue) {
                formInputs?.fields?.set(record) { value }
                onDispose { formInputs?.fields?.remove(record) }
            }
            OutlinedTextField(
                value = value,
                onValueChange = {
                    value = it
                    formInputs?.setDraft(name, it)
                    bridge.send(EventId.CHANGE, record.id, it)
                },
                modifier = Modifier.menuAnchor(ExposedDropdownMenuAnchorType.PrimaryEditable, enabled),
                enabled = enabled,
                singleLine = true,
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(onDone = { bridge.send(EventId.SUBMIT, record.id, value) }),
                placeholder = { Text(record.props[PropId.PLACEHOLDER]?.label.orEmpty()) },
                trailingIcon = { ExposedDropdownMenuDefaults.TrailingIcon(expanded = expanded) },
            )
        }
    }
}

@Composable
internal fun CommandControl(
    record: NodeRecord,
    bridge: EventBridge,
    appearance: NodeAppearance,
    enabled: Boolean,
    spacing: Arrangement.Vertical,
    modifier: Modifier,
    children: @Composable () -> Unit,
) {
    val expanded = record.flag(PropId.EXPANDED)
    val serverValue = record.props[PropId.VALUE]?.label.orEmpty()
    Surface(
        modifier = modifier.semantics {
            stateDescription = if (expanded) "Expanded" else "Collapsed"
        },
        shape = appearance.shape,
        tonalElevation = 2.dp,
    ) {
        if (record.children.isEmpty()) {
            var query by remember(record.renderIdentity, serverValue) { mutableStateOf(serverValue) }
            OutlinedTextField(
                value = query,
                onValueChange = {
                    query = it
                    bridge.send(EventId.CHANGE, record.id, it)
                },
                enabled = enabled,
                singleLine = true,
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                keyboardActions = KeyboardActions(onSearch = { bridge.send(EventId.SUBMIT, record.id, query) }),
                placeholder = { Text(record.props[PropId.PLACEHOLDER]?.label.orEmpty()) },
            )
        } else {
            Column(verticalArrangement = spacing) { children() }
        }
    }
}

@OptIn(ExperimentalComposeUiApi::class)
@Composable
internal fun ControlText(
    node: NodeRecord,
    modifier: Modifier,
    appearance: NodeAppearance,
    defaultStyle: TextStyle,
    decoration: TextDecoration? = null,
) {
    val nodeId = node.props[PropId.ID]?.label
    val taggedModifier = if (nodeId != null) {
        modifier.testTag(nodeId).semantics { testTagsAsResourceId = true }
    } else {
        modifier
    }
    val isMaterial = LocalDesignStyle.current == EweDesignStyle.MATERIAL
    val classes = node.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
    val keepColor = appearance.keepButtonPalette ||
        "keep-button-palette" in classes ||
        classes.any {
            it.startsWith("badge-") ||
                (it.startsWith("bubble-") && it != "bubble-muted" && it != "bubble-outline") ||
                it.startsWith("calendar-") ||
                it.startsWith("kit-carousel-")
        }
    val resolvedDecoration = decoration ?: if (appearance.underline == true) TextDecoration.Underline else null
    val resolvedColor = if (isMaterial && !keepColor && appearance.foreground != null && appearance.foreground.isNeutral()) {
        val lum = (appearance.foreground.red + appearance.foreground.green + appearance.foreground.blue) / 3f
        val isMuted = lum in 0.28f..0.72f
        if (isMuted) MaterialTheme.colorScheme.onSurfaceVariant
        else MaterialTheme.colorScheme.onSurface
    } else {
        appearance.foreground ?: LocalContentColor.current
    }
    val isCodeLine = "editor-diff-code" in classes || "diff-line" in classes
    val isSingleLineCalendarLabel = "kit-calendar-title" in classes ||
        "kit-calendar-weekday" in classes ||
        "calendar-month-day" in classes ||
        "kit-calendar-trigger" in classes
    val isDarkTheme = androidx.compose.foundation.isSystemInDarkTheme()
    val inheritedStyle = LocalTextStyle.current
    val resolvedStyle = appearance.font ?: inheritedStyle.takeIf {
        it.fontSize != TextUnit.Unspecified || it.lineHeight != TextUnit.Unspecified || it.fontWeight != null
    } ?: defaultStyle
    val centerInBox = appearance.centered ||
        appearance.alignItems == "center" ||
        "avatar-fallback" in classes ||
        "avatar" in classes
    val textContent: @Composable (Modifier) -> Unit = { textMod ->
        if (isCodeLine) {
            Text(
                text = highlightRustCode(node.text.orEmpty(), isDarkTheme),
                modifier = textMod,
                color = resolvedColor,
                fontSize = appearance.fontSize?.sp ?: 13.sp,
                fontWeight = appearance.fontWeight,
                fontFamily = androidx.compose.ui.text.font.FontFamily.Monospace,
                letterSpacing = appearance.letterSpacing?.sp ?: TextUnit.Unspecified,
                lineHeight = appearance.lineHeight?.sp ?: 20.sp,
                textAlign = appearance.textAlign ?: if (centerInBox) TextAlign.Center else null,
                textDecoration = resolvedDecoration,
                softWrap = false,
                overflow = appearance.textOverflow ?: TextOverflow.Clip,
                maxLines = 1,
                style = resolvedStyle,
            )
        } else {
            Text(
                node.text.orEmpty(),
                textMod,
                color = resolvedColor,
                fontSize = appearance.fontSize?.sp ?: TextUnit.Unspecified,
                fontWeight = appearance.fontWeight,
                fontFamily = appearance.fontFamily,
                letterSpacing = appearance.letterSpacing?.sp ?: TextUnit.Unspecified,
                lineHeight = appearance.lineHeight?.sp ?: TextUnit.Unspecified,
                textAlign = appearance.textAlign ?: if (centerInBox) TextAlign.Center else null,
                textDecoration = resolvedDecoration,
                softWrap = !isSingleLineCalendarLabel,
                overflow = appearance.textOverflow ?: TextOverflow.Clip,
                maxLines = if (appearance.textOverflow == TextOverflow.Ellipsis || isSingleLineCalendarLabel) 1 else Int.MAX_VALUE,
                style = resolvedStyle,
            )
        }
    }
    if (centerInBox) {
        Box(
            taggedModifier.semantics(mergeDescendants = true) {},
            contentAlignment = Alignment.Center,
        ) {
            textContent(Modifier)
        }
    } else {
        textContent(taggedModifier)
    }
}

@Composable
internal fun NavigationTitle(node: NodeRecord, modifier: Modifier, appearance: NodeAppearance) {
    ControlText(node, modifier.semantics { heading() }, appearance, MaterialTheme.typography.titleLarge)
}

@Composable
internal fun SheetTitle(node: NodeRecord, modifier: Modifier, appearance: NodeAppearance) {
    ControlText(node, modifier.semantics { heading() }, appearance, MaterialTheme.typography.titleLarge)
}

@Composable
internal fun ListFooter(node: NodeRecord, modifier: Modifier, appearance: NodeAppearance) {
    ControlText(node, modifier, appearance, MaterialTheme.typography.labelLarge)
}

@Composable
internal fun InsetList(
    children: List<UInt>, modifier: Modifier, spacing: Arrangement.Vertical,
    scroll: Boolean, child: @Composable (UInt) -> Unit,
) {
    if (LocalInsideVerticalScroll.current) {
        Column(modifier, verticalArrangement = spacing) {
            for (id in children) {
                key(id) { child(id) }
            }
        }
    } else {
        LazyColumn(modifier, verticalArrangement = spacing, userScrollEnabled = scroll) {
            items(children, key = { it.toLong() }) { child(it) }
        }
    }
}
