package ewe.ui.compose

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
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
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.semantics.testTagsAsResourceId
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.boundsInParent
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.layout.positionInParent
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.platform.LocalViewConfiguration
import androidx.compose.ui.platform.ViewConfiguration
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.DpSize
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
import kotlin.math.roundToInt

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

private enum class TabVisualStyle {
    STANDARD,
    UNDERLINE,
    PILL,
    OUTLINE,
    SEGMENTED,
    FOLDER,
    DYNAMIC,
}

private data class TabItemRecord(
    val raw: NodeRecord,
    val trigger: NodeRecord,
    val faces: List<NodeRecord>,
    val classes: Set<String>,
) {
    val selected: Boolean get() = trigger.flag(PropId.CHECKED)
    val enabled: Boolean get() = trigger.flag(PropId.ENABLED, true)
    val title: String get() = trigger.text ?: trigger.props[PropId.A11Y_LABEL]?.label.orEmpty()
    val a11yLabel: String get() = trigger.props[PropId.A11Y_LABEL]?.label ?: trigger.text.orEmpty()
    val isRich: Boolean get() = faces.isNotEmpty()
}

private fun unwrapTabItems(nodes: List<NodeRecord>, store: NodeStore): List<TabItemRecord> =
    nodes.map { child ->
        val childClasses = child.props[PropId.UTILITY_CLASSES]?.label
            ?.split(' ')?.filter { it.isNotEmpty() }?.toSet().orEmpty()
        if (child.kind == NodeKind.STACK && "button-with-content" in childClasses) {
            val sub = child.children.mapNotNull(store::record)
            val trigger = sub.firstOrNull { subNode ->
                subNode.kind == NodeKind.BUTTON &&
                    subNode.props[PropId.UTILITY_CLASSES]?.label
                        ?.split(' ')?.contains("button-with-content-trigger") == true
            } ?: sub.firstOrNull { it.kind == NodeKind.BUTTON } ?: child
            val faces = sub.filter { it !== trigger }
            val triggerClasses = trigger.props[PropId.UTILITY_CLASSES]?.label
                ?.split(' ')?.filter { it.isNotEmpty() }?.toSet().orEmpty()
            TabItemRecord(child, trigger, faces, triggerClasses)
        } else {
            TabItemRecord(child, child, emptyList(), childClasses)
        }
    }

private fun resolveTabVisualStyle(containerClasses: Set<String>, items: List<TabItemRecord>): TabVisualStyle {
    val allClasses = buildSet {
        addAll(containerClasses)
        items.forEach { addAll(it.classes) }
    }
    return when {
        "tab-editable" in allClasses -> TabVisualStyle.DYNAMIC
        "tab-underline" in allClasses || "kit-tabs-gallery-underline" in allClasses -> TabVisualStyle.UNDERLINE
        "tab-pill" in allClasses || "kit-tabs-gallery-pill" in allClasses -> TabVisualStyle.PILL
        "tab-outline" in allClasses || "kit-tabs-gallery-outline" in allClasses -> TabVisualStyle.OUTLINE
        "tab-folder" in allClasses -> TabVisualStyle.FOLDER
        "tab-segmented" in allClasses -> TabVisualStyle.SEGMENTED
        else -> TabVisualStyle.STANDARD
    }
}

private fun shouldUseScrollableTabs(
    containerClasses: Set<String>,
    items: List<TabItemRecord>,
    visualStyle: TabVisualStyle,
    isMaterial: Boolean,
): Boolean {
    if ("picker-tabs" in containerClasses) return false
    val hasFillClass = "tab-fill-strip" in containerClasses || items.any { "tab-fill" in it.classes }
    if (hasFillClass) return false
    if (isMaterial && visualStyle == TabVisualStyle.SEGMENTED && items.size <= 3) return false
    if (items.size > 3) return true
    if ("tab-scroll" in containerClasses || "tab-scroll-strip" in containerClasses) return true
    if (items.size == 3) {
        if (items.any { it.isRich }) return true
        if (items.any { it.title.length > 12 }) return true
        if (items.sumOf { maxOf(it.title.length, 4) } > 28) return true
    } else if (items.size == 2) {
        if (items.any { it.title.length > 18 }) return true
    }
    return false
}

@Composable
internal fun ResponsiveTabsGroup(
    record: NodeRecord,
    nodes: List<NodeRecord>,
    store: NodeStore,
    bridge: EventBridge,
    style: ScreenStyle,
    dark: Boolean,
    modifier: Modifier,
    renderChild: @Composable (UInt) -> Unit,
) {
    val isMaterial = LocalDesignStyle.current == EweDesignStyle.MATERIAL
    val stripNode = nodes.firstOrNull { it.kind == NodeKind.SEGMENTED_CONTROL }
    val moreNode = nodes.firstOrNull { child ->
        "tabs-responsive-more" in child.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
    }
    val overflowNode = nodes.firstOrNull { child ->
        "tabs-overflow" in child.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
    }
    val menuNode = nodes.firstOrNull { child ->
        "menu-entries" in child.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
    }
    val moreItem = moreNode?.let { unwrapTabItems(listOf(it), store).firstOrNull() }
    val moreTrigger = moreItem?.trigger
    val moreOpen = moreTrigger?.flag(PropId.CHECKED) == true
    val moreId = moreTrigger?.props?.get(PropId.ID)?.label
    val moreEnabled = moreTrigger?.flag(PropId.ENABLED, true) ?: true
    val moreLabel = moreTrigger?.text?.takeIf { it.isNotBlank() }
        ?: moreTrigger?.props?.get(PropId.A11Y_LABEL)?.label
        ?: "More"

    var anchorBounds by remember { mutableStateOf<Rect?>(null) }

    Row(
        modifier = modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (stripNode != null) {
            val stripNodes = stripNode.children.mapNotNull(store::record)
            Box(modifier = Modifier.weight(1f)) {
                SegmentedControl(
                    record = stripNode,
                    nodes = stripNodes,
                    store = store,
                    bridge = bridge,
                    style = style,
                    dark = dark,
                    m = Modifier,
                    renderChild = renderChild,
                )
            }
        }
        if (moreTrigger != null) {
            val onToggleMore: () -> Unit = {
                bridge.send(
                    EventId.TAP,
                    moreTrigger.id,
                    moreTrigger.props[PropId.VALUE]?.label.orEmpty(),
                )
            }
            Box(
                modifier = Modifier.onGloballyPositioned { coords ->
                    anchorBounds = coords.boundsInRoot()
                },
            ) {
                val moreTagMod = moreId?.let { tag ->
                    Modifier.testTag(tag).semantics {
                        testTagsAsResourceId = true
                        selected = moreOpen
                        if (!moreEnabled) disabled()
                    }
                } ?: Modifier
                if (isMaterial) {
                    val containerColor = if (moreOpen) {
                        MaterialTheme.colorScheme.secondaryContainer
                    } else {
                        MaterialTheme.colorScheme.surface
                    }
                    val contentColor = if (moreOpen) {
                        MaterialTheme.colorScheme.onSecondaryContainer
                    } else {
                        MaterialTheme.colorScheme.onSurface
                    }
                    val borderColor = if (moreOpen) {
                        MaterialTheme.colorScheme.secondaryContainer
                    } else {
                        MaterialTheme.colorScheme.outline
                    }
                    OutlinedButton(
                        onClick = onToggleMore,
                        modifier = moreTagMod.heightIn(min = 40.dp),
                        enabled = moreEnabled,
                        shape = RoundedCornerShape(20.dp),
                        colors = ButtonDefaults.outlinedButtonColors(
                            containerColor = containerColor,
                            contentColor = contentColor,
                        ),
                        border = BorderStroke(1.dp, borderColor),
                        contentPadding = PaddingValues(horizontal = 14.dp, vertical = 8.dp),
                    ) {
                        Row(
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                text = moreLabel,
                                style = MaterialTheme.typography.labelLarge,
                                maxLines = 1,
                                softWrap = false,
                            )
                            DefaultEweIcon(
                                if (moreOpen) "chevron-up" else "chevron-down",
                                Modifier.size(18.dp),
                            )
                        }
                    }
                } else {
                    moreNode?.let {
                        key(it.renderIdentity) {
                            renderChild(it.id)
                        }
                    }
                }
                val activePopupNode = menuNode ?: overflowNode
                val popupItems = activePopupNode?.children?.mapNotNull(store::record).orEmpty()
                val overlayLayers = LocalNotificationLayers.current
                if (moreOpen && activePopupNode != null && popupItems.isNotEmpty() && overlayLayers != null) {
                    val menuTag = activePopupNode.props[PropId.ID]?.label ?: "tabs-more-menu"
                    val menuContainerColor = if (isMaterial) {
                        MaterialTheme.colorScheme.surfaceContainer
                    } else {
                        MaterialTheme.colorScheme.surface
                    }
                    val context = currentCompositionLocalContext
                    val latestMenuOverlay by rememberUpdatedState<@Composable () -> Unit> {
                        CompositionLocalProvider(context) {
                            var overlayOrigin by remember { mutableStateOf(Offset.Zero) }
                            var menuBounds by remember { mutableStateOf<Rect?>(null) }
                            val cardInteraction = remember { MutableInteractionSource() }
                            Box(
                                modifier = Modifier
                                    .fillMaxSize()
                                    .onGloballyPositioned { coords ->
                                        overlayOrigin = coords.positionInRoot()
                                    }
                                    .pointerInput(onToggleMore) {
                                        awaitEachGesture {
                                            val down = awaitFirstDown(requireUnconsumed = false)
                                            val up = waitForUpOrCancellation()
                                            if (up != null) {
                                                val rect = menuBounds
                                                if (rect == null || (!rect.contains(down.position) && !rect.contains(up.position))) {
                                                    up.consume()
                                                    onToggleMore()
                                                }
                                            }
                                        }
                                    },
                            ) {
                                Surface(
                                    modifier = Modifier
                                        .layout { measurable, constraints ->
                                            val loose = constraints.copy(minWidth = 0, minHeight = 0)
                                            val placeable = measurable.measure(loose)
                                            val marginPx = 8.dp.roundToPx()
                                            val gapPx = 4.dp.roundToPx()
                                            val anchor = anchorBounds
                                            val (x, y) = if (anchor != null) {
                                                val relRight = (anchor.right - overlayOrigin.x).roundToInt()
                                                val relBottom = (anchor.bottom - overlayOrigin.y).roundToInt()
                                                val relTop = (anchor.top - overlayOrigin.y).roundToInt()
                                                val maxX = (constraints.maxWidth - placeable.width - marginPx)
                                                    .coerceAtLeast(marginPx)
                                                val posX = (relRight - placeable.width).coerceIn(marginPx, maxX)
                                                val fitsBelow = relBottom + gapPx + placeable.height <=
                                                    constraints.maxHeight - marginPx
                                                val posY = if (fitsBelow) {
                                                    relBottom + gapPx
                                                } else {
                                                    (relTop - gapPx - placeable.height).coerceAtLeast(marginPx)
                                                }
                                                posX to posY
                                            } else {
                                                (constraints.maxWidth - placeable.width - marginPx).coerceAtLeast(marginPx) to marginPx
                                            }
                                            layout(constraints.maxWidth, constraints.maxHeight) {
                                                placeable.placeRelative(x, y)
                                            }
                                        }
                                        .widthIn(min = 180.dp, max = 260.dp)
                                        .heightIn(max = 440.dp)
                                        .onGloballyPositioned { coords ->
                                            menuBounds = coords.boundsInParent()
                                        }
                                        .testTag(menuTag)
                                        .semantics { testTagsAsResourceId = true }
                                        .clickable(
                                            interactionSource = cardInteraction,
                                            indication = null,
                                            onClick = {},
                                        ),
                                    shape = RoundedCornerShape(12.dp),
                                    color = menuContainerColor,
                                    tonalElevation = if (isMaterial) 3.dp else 0.dp,
                                    shadowElevation = 6.dp,
                                    border = if (isMaterial) null else BorderStroke(
                                        1.dp,
                                        MaterialTheme.colorScheme.outlineVariant,
                                    ),
                                ) {
                                    Column(
                                        modifier = Modifier
                                            .verticalScroll(rememberScrollState())
                                            .padding(vertical = 8.dp),
                                    ) {
                                        popupItems.forEach { entry ->
                                            val entryItem = unwrapTabItems(listOf(entry), store).first()
                                            val entryTrigger = entryItem.trigger
                                            val entryId = entryTrigger.props[PropId.ID]?.label
                                            val entrySelected = entryTrigger.flag(PropId.CHECKED)
                                            val entryEnabled = entryTrigger.flag(PropId.ENABLED, true)
                                            val entryLabel = entryTrigger.text?.takeIf { it.isNotBlank() }
                                                ?: entryTrigger.props[PropId.A11Y_LABEL]?.label.orEmpty()
                                            val entryTagMod = entryId?.let { tag ->
                                                Modifier.testTag(tag).semantics {
                                                    testTagsAsResourceId = true
                                                    selected = entrySelected
                                                    if (!entryEnabled) disabled()
                                                }
                                            } ?: Modifier
                                            DropdownMenuItem(
                                                text = {
                                                    Text(
                                                        text = entryLabel,
                                                        style = MaterialTheme.typography.bodyLarge,
                                                        color = when {
                                                            !entryEnabled -> MaterialTheme.colorScheme.onSurface.copy(alpha = 0.38f)
                                                            entrySelected -> MaterialTheme.colorScheme.onSecondaryContainer
                                                            else -> MaterialTheme.colorScheme.onSurface
                                                        },
                                                        maxLines = 1,
                                                        overflow = TextOverflow.Ellipsis,
                                                    )
                                                },
                                                onClick = {
                                                    bridge.send(
                                                        EventId.TAP,
                                                        entryTrigger.id,
                                                        entryTrigger.props[PropId.VALUE]?.label.orEmpty(),
                                                    )
                                                },
                                                modifier = entryTagMod
                                                    .heightIn(min = 48.dp)
                                                    .let { base ->
                                                        if (entrySelected) {
                                                            base.background(MaterialTheme.colorScheme.secondaryContainer.copy(alpha = 0.65f))
                                                        } else {
                                                            base
                                                        }
                                                    },
                                                leadingIcon = if (entrySelected) {
                                                    {
                                                        CompositionLocalProvider(
                                                            LocalContentColor provides MaterialTheme.colorScheme.onSecondaryContainer,
                                                        ) {
                                                            DefaultEweIcon("check", Modifier.size(18.dp))
                                                        }
                                                    }
                                                } else null,
                                                enabled = entryEnabled,
                                                contentPadding = PaddingValues(horizontal = 16.dp, vertical = 12.dp),
                                            )
                                        }
                                    }
                                }
                            }
                        }
                    }
                    val overlayEntry = remember { @Composable { latestMenuOverlay() } }
                    DisposableEffect(overlayLayers, overlayEntry) {
                        overlayLayers.add(overlayEntry)
                        onDispose { overlayLayers.remove(overlayEntry) }
                    }
                }
            }
        }
    }
}

@Composable
internal fun SegmentedControl(
    record: NodeRecord,
    nodes: List<NodeRecord>,
    store: NodeStore,
    bridge: EventBridge,
    style: ScreenStyle,
    dark: Boolean,
    m: Modifier,
    renderChild: @Composable (UInt) -> Unit,
) {
    val isMaterial = LocalDesignStyle.current == EweDesignStyle.MATERIAL
    val containerClasses = record.props[PropId.UTILITY_CLASSES]?.label
        ?.split(' ')?.filter { it.isNotEmpty() }?.toSet().orEmpty()
    val items = unwrapTabItems(nodes, store)
    val visualStyle = resolveTabVisualStyle(containerClasses, items)
    if (shouldUseScrollableTabs(containerClasses, items, visualStyle, isMaterial)) {
        ScrollableTabsBar(items, visualStyle, bridge, style, dark, isMaterial, m, renderChild)
        return
    }
    if (items.none { it.isRich } || (isMaterial && visualStyle == TabVisualStyle.SEGMENTED)) {
        SingleChoiceSegmentedButtonRow(m.fillMaxWidth()) {
            items.forEachIndexed { index, item ->
                key(item.trigger.id) {
                    val childSelected = item.selected
                    val childTagMod = item.trigger.props[PropId.ID]?.label?.let { tag ->
                        Modifier
                            .testTag(tag)
                            .semantics {
                                testTagsAsResourceId = true
                                selected = childSelected
                            }
                    } ?: Modifier
                    val contentColor = when {
                        !item.enabled -> MaterialTheme.colorScheme.onSurface.copy(alpha = 0.38f)
                        childSelected -> MaterialTheme.colorScheme.onSecondaryContainer
                        else -> MaterialTheme.colorScheme.onSurface
                    }
                    SegmentedButton(
                        selected = childSelected,
                        onClick = {
                            bridge.send(
                                EventId.TAP,
                                item.trigger.id,
                                item.trigger.props[PropId.VALUE]?.label.orEmpty(),
                            )
                        },
                        modifier = childTagMod.heightIn(min = 48.dp),
                        enabled = item.enabled,
                        shape = SegmentedButtonDefaults.itemShape(index, items.size),
                        icon = {
                            if (!item.isRich) {
                                SegmentedButtonDefaults.Icon(active = childSelected)
                            }
                        },
                        contentPadding = if (item.isRich) {
                            PaddingValues(horizontal = 8.dp, vertical = 8.dp)
                        } else {
                            SegmentedButtonDefaults.ContentPadding
                        },
                    ) {
                        CompositionLocalProvider(LocalContentColor provides contentColor) {
                            if (item.isRich) {
                                Row(
                                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    item.faces.forEach { face ->
                                        key(face.renderIdentity) {
                                            renderChild(face.id)
                                        }
                                    }
                                }
                            } else {
                                StyledLabel(
                                    item.trigger,
                                    NodeAppearance(item.trigger, style, dark),
                                    item.enabled,
                                    singleLine = true,
                                    overrideColor = contentColor,
                                )
                            }
                        }
                    }
                }
            }
        }
        return
    }
    FixedRichTabsBar(items, visualStyle, bridge, style, dark, isMaterial, m, renderChild)
}

@Composable
private fun FixedRichTabsBar(
    items: List<TabItemRecord>,
    visualStyle: TabVisualStyle,
    bridge: EventBridge,
    style: ScreenStyle,
    dark: Boolean,
    isMaterial: Boolean,
    modifier: Modifier,
    renderChild: @Composable (UInt) -> Unit,
) {
    val showUnderline = visualStyle == TabVisualStyle.UNDERLINE || visualStyle == TabVisualStyle.FOLDER
    val trackBg = if (visualStyle == TabVisualStyle.SEGMENTED) {
        MaterialTheme.colorScheme.surfaceContainerHighest.copy(alpha = 0.65f)
    } else {
        Color.Transparent
    }
    Column(modifier.fillMaxWidth().clipToBounds()) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(10.dp))
                .background(trackBg)
                .padding(if (visualStyle == TabVisualStyle.SEGMENTED) 3.dp else 0.dp),
            horizontalArrangement = Arrangement.spacedBy(4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            items.forEach { item ->
                key(item.trigger.id) {
                    TabItemCell(
                        item = item,
                        visualStyle = visualStyle,
                        scrollable = false,
                        bridge = bridge,
                        style = style,
                        dark = dark,
                        isMaterial = isMaterial,
                        modifier = Modifier.weight(1f),
                        renderChild = renderChild,
                    )
                }
            }
        }
        if (showUnderline) {
            HorizontalDivider(thickness = 1.dp, color = MaterialTheme.colorScheme.outlineVariant)
        }
    }
}

@Composable
private fun ScrollableTabsBar(
    items: List<TabItemRecord>,
    visualStyle: TabVisualStyle,
    bridge: EventBridge,
    style: ScreenStyle,
    dark: Boolean,
    isMaterial: Boolean,
    modifier: Modifier,
    renderChild: @Composable (UInt) -> Unit,
) {
    val showBottomDivider = when {
        isMaterial -> visualStyle == TabVisualStyle.STANDARD || visualStyle == TabVisualStyle.UNDERLINE
        else -> visualStyle == TabVisualStyle.UNDERLINE || visualStyle == TabVisualStyle.FOLDER
    }
    val isMaterialSegmented = isMaterial && visualStyle == TabVisualStyle.SEGMENTED
    val containerSurfaceBg = when {
        !isMaterial -> if (visualStyle == TabVisualStyle.SEGMENTED || visualStyle == TabVisualStyle.DYNAMIC) {
            MaterialTheme.colorScheme.surfaceContainerHighest.copy(alpha = 0.65f)
        } else {
            Color.Transparent
        }
        visualStyle == TabVisualStyle.FOLDER -> MaterialTheme.colorScheme.surfaceContainerHigh
        visualStyle == TabVisualStyle.SEGMENTED || visualStyle == TabVisualStyle.PILL ||
            visualStyle == TabVisualStyle.OUTLINE || visualStyle == TabVisualStyle.DYNAMIC -> Color.Transparent
        else -> MaterialTheme.colorScheme.surface
    }
    val scrollState = rememberScrollState()
    var viewportWidth by remember { mutableIntStateOf(0) }
    val itemBounds = remember { mutableStateMapOf<UInt, Pair<Int, Int>>() }
    val selectedId = items.firstOrNull { it.selected }?.trigger?.id

    LaunchedEffect(selectedId, viewportWidth) {
        val targetId = selectedId ?: return@LaunchedEffect
        val bounds = itemBounds[targetId] ?: return@LaunchedEffect
        if (viewportWidth > 0 && scrollState.maxValue > 0) {
            val targetScroll = (bounds.first + bounds.second / 2 - viewportWidth / 2)
                .coerceIn(0, scrollState.maxValue)
            scrollState.animateScrollTo(targetScroll)
        }
    }

    val itemSpacing = when {
        isMaterialSegmented -> 0.dp
        isMaterial && (visualStyle == TabVisualStyle.STANDARD || visualStyle == TabVisualStyle.UNDERLINE || visualStyle == TabVisualStyle.FOLDER) -> 0.dp
        visualStyle == TabVisualStyle.PILL || visualStyle == TabVisualStyle.OUTLINE || visualStyle == TabVisualStyle.DYNAMIC -> 8.dp
        visualStyle == TabVisualStyle.SEGMENTED || visualStyle == TabVisualStyle.FOLDER -> 4.dp
        else -> 4.dp
    }

    Column(modifier.fillMaxWidth().clipToBounds().background(containerSurfaceBg)) {
        CompositionLocalProvider(LocalInsideHorizontalScroll provides true) {
            if (isMaterialSegmented) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .onSizeChanged { viewportWidth = it.width }
                        .horizontalScroll(scrollState)
                        .padding(vertical = 4.dp)
                        .padding(end = 24.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    val segShape = RoundedCornerShape(20.dp)
                    Row(
                        modifier = Modifier
                            .height(IntrinsicSize.Min)
                            .clip(segShape)
                            .background(MaterialTheme.colorScheme.surface, segShape)
                            .border(1.dp, MaterialTheme.colorScheme.outline, segShape),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        items.forEachIndexed { index, item ->
                            if (index > 0) {
                                Box(
                                    modifier = Modifier
                                        .width(1.dp)
                                        .fillMaxHeight()
                                        .background(MaterialTheme.colorScheme.outline),
                                )
                            }
                            key(item.trigger.id) {
                                TabItemCell(
                                    item = item,
                                    visualStyle = visualStyle,
                                    scrollable = true,
                                    bridge = bridge,
                                    style = style,
                                    dark = dark,
                                    isMaterial = isMaterial,
                                    modifier = Modifier.onGloballyPositioned { coords ->
                                        itemBounds[item.trigger.id] =
                                            coords.positionInParent().x.toInt() to coords.size.width
                                    },
                                    renderChild = renderChild,
                                )
                            }
                        }
                    }
                }
            } else {
                val trackShape = if (!isMaterial && (visualStyle == TabVisualStyle.SEGMENTED || visualStyle == TabVisualStyle.DYNAMIC)) {
                    RoundedCornerShape(10.dp)
                } else {
                    RoundedCornerShape(0.dp)
                }
                val verticalPad = if (isMaterial && (visualStyle == TabVisualStyle.PILL || visualStyle == TabVisualStyle.OUTLINE || visualStyle == TabVisualStyle.DYNAMIC)) {
                    4.dp
                } else if (!isMaterial && (visualStyle == TabVisualStyle.SEGMENTED || visualStyle == TabVisualStyle.DYNAMIC)) {
                    3.dp
                } else {
                    0.dp
                }
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .onSizeChanged { viewportWidth = it.width }
                        .clip(trackShape)
                        .horizontalScroll(scrollState)
                        .padding(
                            start = if (!isMaterial && (visualStyle == TabVisualStyle.SEGMENTED || visualStyle == TabVisualStyle.DYNAMIC)) 3.dp else if (isMaterial && visualStyle == TabVisualStyle.FOLDER) 6.dp else 0.dp,
                            top = if (isMaterial && visualStyle == TabVisualStyle.FOLDER) 6.dp else verticalPad,
                            bottom = verticalPad,
                            end = 24.dp,
                        ),
                    horizontalArrangement = Arrangement.spacedBy(itemSpacing),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    items.forEachIndexed { index, item ->
                        if (isMaterial && visualStyle == TabVisualStyle.FOLDER && index > 0 && !item.selected && !items[index - 1].selected) {
                            Box(
                                modifier = Modifier
                                    .width(1.dp)
                                    .height(18.dp)
                                    .background(MaterialTheme.colorScheme.outlineVariant),
                            )
                        }
                        key(item.trigger.id) {
                            TabItemCell(
                                item = item,
                                visualStyle = visualStyle,
                                scrollable = true,
                                bridge = bridge,
                                style = style,
                                dark = dark,
                                isMaterial = isMaterial,
                                modifier = Modifier.onGloballyPositioned { coords ->
                                    itemBounds[item.trigger.id] =
                                        coords.positionInParent().x.toInt() to coords.size.width
                                },
                                renderChild = renderChild,
                            )
                        }
                    }
                }
            }
        }
        if (showBottomDivider) {
            HorizontalDivider(thickness = 1.dp, color = MaterialTheme.colorScheme.outlineVariant)
        }
    }
}

@Composable
private fun TabItemCell(
    item: TabItemRecord,
    visualStyle: TabVisualStyle,
    scrollable: Boolean,
    bridge: EventBridge,
    style: ScreenStyle,
    dark: Boolean,
    isMaterial: Boolean,
    modifier: Modifier,
    renderChild: @Composable (UInt) -> Unit,
) {
    val activeIndicatorColor = if (isMaterial) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface
    val inactiveTextColor = MaterialTheme.colorScheme.onSurfaceVariant
    val selected = item.selected
    val enabled = item.enabled
    val app = NodeAppearance(item.trigger, style, dark)

    val isMaterialPrimary = isMaterial && visualStyle == TabVisualStyle.STANDARD
    val isMaterialSecondary = isMaterial && visualStyle == TabVisualStyle.UNDERLINE
    val isMaterialSegmented = isMaterial && visualStyle == TabVisualStyle.SEGMENTED
    val isMaterialFolder = isMaterial && visualStyle == TabVisualStyle.FOLDER
    val isMaterialDynamic = isMaterial && visualStyle == TabVisualStyle.DYNAMIC
    val showIndicator = isMaterialPrimary || isMaterialSecondary || (!isMaterial && visualStyle == TabVisualStyle.UNDERLINE)

    val tabShape = when {
        isMaterialSegmented -> RoundedCornerShape(0.dp)
        isMaterialPrimary || isMaterialSecondary -> RoundedCornerShape(0.dp)
        visualStyle == TabVisualStyle.PILL -> CircleShape
        isMaterialDynamic -> RoundedCornerShape(10.dp)
        visualStyle == TabVisualStyle.OUTLINE -> RoundedCornerShape(8.dp)
        visualStyle == TabVisualStyle.FOLDER -> RoundedCornerShape(topStart = 12.dp, topEnd = 12.dp)
        visualStyle == TabVisualStyle.SEGMENTED || visualStyle == TabVisualStyle.DYNAMIC || visualStyle == TabVisualStyle.STANDARD -> RoundedCornerShape(8.dp)
        else -> RoundedCornerShape(0.dp)
    }
    val tabBg = when {
        isMaterialPrimary || isMaterialSecondary -> Color.Transparent
        isMaterialSegmented -> if (selected) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.surface
        isMaterial && visualStyle == TabVisualStyle.PILL -> if (selected) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.surface
        isMaterial && (visualStyle == TabVisualStyle.OUTLINE || isMaterialDynamic) -> if (selected) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.surface
        isMaterialFolder -> if (selected) MaterialTheme.colorScheme.surface else Color.Transparent
        visualStyle == TabVisualStyle.PILL -> if (selected) MaterialTheme.colorScheme.onSurface else Color.Transparent
        visualStyle == TabVisualStyle.OUTLINE || visualStyle == TabVisualStyle.SEGMENTED || visualStyle == TabVisualStyle.DYNAMIC || visualStyle == TabVisualStyle.FOLDER ->
            if (selected) MaterialTheme.colorScheme.surface else Color.Transparent
        visualStyle == TabVisualStyle.STANDARD -> if (selected) MaterialTheme.colorScheme.surfaceContainerHigh else Color.Transparent
        else -> Color.Transparent
    }
    val labelColor = when {
        !enabled -> MaterialTheme.colorScheme.onSurface.copy(alpha = 0.38f)
        isMaterialPrimary -> if (selected) MaterialTheme.colorScheme.primary else inactiveTextColor
        isMaterialSecondary -> if (selected) MaterialTheme.colorScheme.primary else inactiveTextColor
        isMaterialSegmented -> if (selected) MaterialTheme.colorScheme.onSecondaryContainer else MaterialTheme.colorScheme.onSurface
        isMaterial && (visualStyle == TabVisualStyle.PILL || visualStyle == TabVisualStyle.OUTLINE || isMaterialDynamic) ->
            if (selected) MaterialTheme.colorScheme.onSecondaryContainer else MaterialTheme.colorScheme.onSurface
        isMaterialFolder -> if (selected) MaterialTheme.colorScheme.onSurface else inactiveTextColor
        visualStyle == TabVisualStyle.PILL && selected -> MaterialTheme.colorScheme.surface
        selected -> MaterialTheme.colorScheme.onSurface
        else -> inactiveTextColor
    }
    val childTagMod = item.trigger.props[PropId.ID]?.label?.let { tag ->
        Modifier
            .testTag(tag)
            .semantics {
                testTagsAsResourceId = true
                this.selected = selected
                if (item.a11yLabel.isNotBlank()) contentDescription = item.a11yLabel
                if (!enabled) disabled()
            }
    } ?: Modifier
    var tabMod: Modifier = modifier
        .then(childTagMod)
        .let { base ->
            if (scrollable) {
                base.width(IntrinsicSize.Max).widthIn(min = 90.dp)
            } else {
                base
            }
        }
        .heightIn(min = if (isMaterialSegmented) 40.dp else 44.dp)
        .clip(tabShape)
        .background(tabBg, tabShape)
    if (isMaterial && visualStyle == TabVisualStyle.PILL && !selected) {
        tabMod = tabMod.border(1.dp, MaterialTheme.colorScheme.outlineVariant, tabShape)
    } else if (isMaterial && visualStyle == TabVisualStyle.OUTLINE) {
        val borderColor = if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.outlineVariant
        tabMod = tabMod.border(1.dp, borderColor, tabShape)
    } else if (isMaterialDynamic && !selected) {
        tabMod = tabMod.border(1.dp, MaterialTheme.colorScheme.outlineVariant, tabShape)
    } else if (isMaterialFolder && selected) {
        tabMod = tabMod.eweBorder(
            BorderSpec(
                color = MaterialTheme.colorScheme.outlineVariant.copy(alpha = 0.55f),
                top = 1f,
                bottom = 0f,
                left = 1f,
                right = 1f,
                dashed = false,
            ),
            tabShape,
        )
    } else if (!isMaterial && (visualStyle == TabVisualStyle.OUTLINE || visualStyle == TabVisualStyle.FOLDER) && selected) {
        tabMod = tabMod.border(1.dp, MaterialTheme.colorScheme.outlineVariant, tabShape)
    } else if (!isMaterial && visualStyle == TabVisualStyle.OUTLINE) {
        tabMod = tabMod.border(1.dp, MaterialTheme.colorScheme.outlineVariant.copy(alpha = 0.45f), tabShape)
    }
    tabMod = tabMod.clickable(enabled = enabled) {
        bridge.send(
            EventId.TAP,
            item.trigger.id,
            item.trigger.props[PropId.VALUE]?.label.orEmpty(),
        )
    }
    Column(
        modifier = tabMod,
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.SpaceBetween,
    ) {
        Box(
            modifier = Modifier
                .weight(1f, fill = false)
                .padding(
                    horizontal = 16.dp,
                    vertical = if (showIndicator) 12.dp else 10.dp,
                ),
            contentAlignment = Alignment.Center,
        ) {
            if (item.isRich) {
                CompositionLocalProvider(LocalContentColor provides labelColor) {
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        item.faces.forEach { face ->
                            key(face.renderIdentity) {
                                renderChild(face.id)
                            }
                        }
                    }
                }
            } else {
                CompositionLocalProvider(LocalContentColor provides labelColor) {
                    StyledLabel(
                        record = item.trigger,
                        appearance = app,
                        enabled = enabled,
                        singleLine = true,
                        overrideColor = labelColor,
                    )
                }
            }
        }
        if (isMaterialPrimary) {
            // M3 Primary Tab indicator: 3.dp tall rounded-top bar matching label width.
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp)
                    .height(3.dp)
                    .background(
                        color = if (selected) activeIndicatorColor else Color.Transparent,
                        shape = RoundedCornerShape(topStart = 3.dp, topEnd = 3.dp),
                    ),
            )
        } else if (isMaterialSecondary) {
            // M3 Secondary Tab indicator: 2.dp tall full-tab-width bar.
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(2.dp)
                    .background(
                        color = if (selected) activeIndicatorColor else Color.Transparent,
                    ),
            )
        } else if (!isMaterial && visualStyle == TabVisualStyle.UNDERLINE) {
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 14.dp)
                    .height(3.dp)
                    .background(
                        color = if (selected) activeIndicatorColor else Color.Transparent,
                        shape = RoundedCornerShape(topStart = 3.dp, topEnd = 3.dp),
                    ),
            )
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
    if ("rating-star" in classes) {
        val selected = record.flag(PropId.CHECKED)
        val starSemantics = semanticsModifier.semantics(mergeDescendants = true) {
            if (!enabled) disabled()
        }
        val baseViewConfig = LocalViewConfiguration.current
        val exactTouchViewConfig = remember(baseViewConfig) {
            object : ViewConfiguration by baseViewConfig {
                override val minimumTouchTargetSize: DpSize = DpSize.Zero
            }
        }
        CompositionLocalProvider(LocalViewConfiguration provides exactTouchViewConfig) {
            Box(
                modifier = modifier
                    .then(starSemantics)
                    .selectable(
                        selected = selected,
                        enabled = enabled,
                        role = Role.RadioButton,
                        onClick = onSelect,
                    ),
                contentAlignment = Alignment.Center,
            ) {
                children()
            }
        }
        return
    }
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
        "kit-calendar-trigger" in classes ||
        "kit-tabs-segmented-label" in classes
    val isEllipsisLabel = appearance.textOverflow == TextOverflow.Ellipsis ||
        "kit-tabs-segmented-label" in classes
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
                overflow = if ("kit-tabs-segmented-label" in classes) TextOverflow.Ellipsis else appearance.textOverflow ?: TextOverflow.Clip,
                maxLines = if (isEllipsisLabel || isSingleLineCalendarLabel) 1 else Int.MAX_VALUE,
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
