package ewe.ui.compose

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.testTagsAsResourceId
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import ewe.ui.EventId
import ewe.ui.NodeKind
import ewe.ui.PropId
import ewe.ui.runtime.EventBridge
import ewe.ui.runtime.NodeRecord
import ewe.ui.runtime.NodeStore
import ewe.ui.runtime.Property
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/** Configurable layout and auto-dismiss timing for hoisted floating notifications. */
data class FloatingNotificationConfig(
    val topPaddingDp: Float = 12f,
    val bottomPaddingDp: Float = 16f,
    val horizontalMarginDp: Float = 16f,
    val maxWidthDp: Float = 360f,
    val autoDismissMs: Long = 4000L,
)

/** Active floating notification layout and timing configuration for the current screen. */
val LocalFloatingNotificationConfig = staticCompositionLocalOf { FloatingNotificationConfig() }

/** Each screen or modal owns its overlay entries and their drawing order. */
private val LocalLayers = compositionLocalOf<MutableList<@Composable () -> Unit>?> { null }
internal val LocalNotificationLayers = compositionLocalOf<MutableList<@Composable () -> Unit>?> { null }
private val LocalSheetWindow = compositionLocalOf { false }
private val LocalOverlayAlignment = compositionLocalOf<BoxScope?> { null }
private val LocalDismissedModals = compositionLocalOf<MutableMap<String, Boolean>?> { null }
private val LocalHostScope = compositionLocalOf<CoroutineScope?> { null }
internal val LocalInsideMaterialAlertDialog = compositionLocalOf { false }
internal val LocalMaterialAlertHasIcon = compositionLocalOf { false }

/**
 * Host floating notification overlays inside the caller's content bounds.
 *
 * Place this inside a `Scaffold` content container (with `padding`) so floating notifications
 * render strictly below the `TopAppBar`, stay pinned above scrolling content, and never block
 * navigation bar touches.
 */
@Composable
fun EweNotificationHost(
    modifier: Modifier = Modifier,
    config: FloatingNotificationConfig = LocalFloatingNotificationConfig.current,
    content: @Composable () -> Unit,
) {
    val notificationLayers = remember { mutableStateListOf<@Composable () -> Unit>() }
    CompositionLocalProvider(
        LocalNotificationLayers provides notificationLayers,
        LocalFloatingNotificationConfig provides config,
    ) {
        Box(modifier) {
            content()
            notificationLayers.forEach { entry ->
                key(entry) { Box(Modifier.matchParentSize()) { entry() } }
            }
        }
    }
}

/** Draw the supplied screen first. Overlay entries share the same bounds and input system. */
@OptIn(ExperimentalComposeUiApi::class)
@Composable
internal fun LayerHost(modifier: Modifier = Modifier, children: @Composable () -> Unit) {
    val layers = remember { mutableStateListOf<@Composable () -> Unit>() }
    val notificationLayers = LocalNotificationLayers.current ?: layers
    val dismissedModals = LocalDismissedModals.current ?: remember { mutableStateMapOf() }
    val hostScope = LocalHostScope.current ?: rememberCoroutineScope()
    CompositionLocalProvider(
        LocalLayers provides layers,
        LocalNotificationLayers provides notificationLayers,
        LocalDismissedModals provides dismissedModals,
        LocalHostScope provides hostScope,
    ) {
        Box(modifier.semantics { testTagsAsResourceId = true }) {
            children()
            layers.forEach { entry ->
                key(entry) { Box(Modifier.matchParentSize()) { entry() } }
            }
        }
    }
}

/** Place children above the current screen. Empty overlay space accepts no input. */
internal object OverlayComponent {
    @Composable
    fun Render(modifier: Modifier, children: @Composable () -> Unit) {
        val layers = checkNotNull(LocalLayers.current)
        val context = currentCompositionLocalContext
        val latest by rememberUpdatedState<@Composable () -> Unit> {
            CompositionLocalProvider(context) {
                Box(modifier.fillMaxSize()) {
                    CompositionLocalProvider(LocalOverlayAlignment provides this) { children() }
                }
            }
        }
        val entry = remember { @Composable { latest() } }
        DisposableEffect(layers, entry) {
            layers.add(entry)
            onDispose { layers.remove(entry) }
        }
    }
}

internal enum class SheetPlacement {
    CENTER,
    BOTTOM,
    TOP,
    LEFT,
    RIGHT,
}

/** The native window owns background input, focus, and the system back action. */
internal object ModalComponent {
    @Composable
    fun Render(
        record: NodeRecord,
        store: NodeStore,
        bridge: EventBridge,
        appearance: NodeAppearance? = null,
        modifier: Modifier,
        children: @Composable () -> Unit,
    ) {
        val sheet = record.children.singleOrNull()?.let(store::record)
        val classes = record.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
        val isAlertDialog = "alert-dialog" in classes
        val overlayLocked = "sheet-overlay-locked" in classes || isAlertDialog
        val noOverlay = "sheet-no-overlay" in classes
        val sheetPlacement = when {
            sheet?.kind == NodeKind.BOTTOM_SHEET || "sheet-bottom" in classes -> SheetPlacement.BOTTOM
            "sheet-top" in classes -> SheetPlacement.TOP
            "sheet-left" in classes -> SheetPlacement.LEFT
            "sheet-right" in classes -> SheetPlacement.RIGHT
            else -> SheetPlacement.CENTER
        }
        val flush = "kit-confirm-flush" in classes
        val explicitCancel = findExplicitCancelButton(record, store::record)
        val cancel = explicitCancel
            ?: findCancelAction(record, store::record)
            ?: if (!overlayLocked) findSingleActionFallback(record, store::record) else null
        val toastItems = findSiblingToastNodes(record, store::record)
        val modalKey = record.props[PropId.ID]?.label ?: record.id.toString()
        val dismissedModals = LocalDismissedModals.current
        val hostScope = LocalHostScope.current
        if (dismissedModals?.get(modalKey) == true) return
        val dismiss: (() -> Unit)? = if (overlayLocked && !(isAlertDialog && cancel != null)) {
            null
        } else {
            {
                if (cancel != null) {
                    bridge.send(EventId.TAP, cancel.id, cancel.props[PropId.VALUE]?.label.orEmpty())
                    hostScope?.launch {
                        delay(350)
                        val stillPresent = store.nodes.any {
                            it.kind == NodeKind.MODAL &&
                                (it.props[PropId.ID]?.label ?: it.id.toString()) == modalKey
                        }
                        if (stillPresent) {
                            dismissedModals?.set(modalKey, true)
                        }
                    }
                } else {
                    dismissedModals?.set(modalKey, true)
                }
            }
        }
        val isMaterial = LocalDesignStyle.current == EweDesignStyle.MATERIAL
        val isMaterialAlertDialog = isAlertDialog && isMaterial
        val hasCustomStyle = !isMaterialAlertDialog && (
            "kit-dialog-custom-style" in classes ||
                (appearance?.background != null && appearance.background.alpha > 0f && !appearance.background.isNeutral())
            )
        val customPadding = appearance?.paddingInsets?.takeIf { it.isNonZero }?.toPaddingValues()
        val maxDialogWidth = when {
            isMaterialAlertDialog -> 360.dp
            hasCustomStyle -> EweTheme.length(appearance?.width.orEmpty())?.coerceAtMost(400f)?.dp ?: 400.dp
            else -> 420.dp
        }
        val minDialogWidth = if (isMaterialAlertDialog) 280.dp else 0.dp
        Render(
            modifier = modifier,
            bottomSheet = sheetPlacement == SheetPlacement.BOTTOM,
            placement = sheetPlacement,
            dismiss = dismiss,
            allowBackDismiss = dismiss != null && explicitCancel != null,
            overlayLocked = overlayLocked,
            noOverlay = noOverlay,
            surfaceColor = when {
                hasCustomStyle -> appearance?.background?.takeIf { it.alpha > 0f }
                isMaterial -> MaterialTheme.colorScheme.surfaceContainerHigh
                else -> appearance?.background?.takeIf { it.alpha > 0f }
            },
            contentColor = if (hasCustomStyle) appearance?.foreground else null,
            borderColor = if (hasCustomStyle || !isMaterial) appearance?.border else null,
            dialogShape = when {
                hasCustomStyle && (appearance?.radius != null || appearance?.radiusTop != null) -> appearance.shape
                isMaterial -> RoundedCornerShape(28.dp)
                else -> RoundedCornerShape(8.dp)
            },
            tonalElevation = if (isMaterialAlertDialog) 0.dp else if (isMaterial && !hasCustomStyle) 6.dp else 0.dp,
            shadowElevation = if (isMaterialAlertDialog) 6.dp else if (isMaterial || hasCustomStyle) 12.dp else 0.dp,
            showBorder = if (hasCustomStyle) appearance?.border != null else !isMaterial,
            contentPadding = when {
                isMaterialAlertDialog -> PaddingValues(24.dp)
                flush -> PaddingValues(0.dp)
                hasCustomStyle && customPadding != null -> customPadding
                isMaterial -> PaddingValues(24.dp)
                else -> PaddingValues(20.dp)
            },
            minDialogWidth = minDialogWidth,
            maxDialogWidth = maxDialogWidth,
            isMaterialAlertDialog = isMaterialAlertDialog,
            toastItems = toastItems,
            children = children,
        )
    }

    @OptIn(ExperimentalMaterial3Api::class, ExperimentalComposeUiApi::class)
    @Composable
    fun Render(
        modifier: Modifier,
        bottomSheet: Boolean,
        dismiss: (() -> Unit)?,
        allowBackDismiss: Boolean = dismiss != null,
        overlayLocked: Boolean = false,
        noOverlay: Boolean = false,
        placement: SheetPlacement = if (bottomSheet) SheetPlacement.BOTTOM else SheetPlacement.CENTER,
        surfaceColor: Color? = null,
        contentColor: Color? = null,
        borderColor: Color? = null,
        dialogShape: androidx.compose.ui.graphics.Shape = RoundedCornerShape(28.dp),
        tonalElevation: androidx.compose.ui.unit.Dp = 6.dp,
        shadowElevation: androidx.compose.ui.unit.Dp = 12.dp,
        showBorder: Boolean = false,
        contentPadding: PaddingValues = PaddingValues(24.dp),
        minDialogWidth: androidx.compose.ui.unit.Dp = 0.dp,
        maxDialogWidth: androidx.compose.ui.unit.Dp = 420.dp,
        isMaterialAlertDialog: Boolean = false,
        toastItems: List<Pair<String?, String>> = emptyList(),
        children: @Composable () -> Unit,
    ) {
        val isMaterial = LocalDesignStyle.current == EweDesignStyle.MATERIAL
        if (bottomSheet || placement == SheetPlacement.BOTTOM) {
            val bottomShape = if (isMaterial) {
                RoundedCornerShape(topStart = 28.dp, topEnd = 28.dp)
            } else {
                RoundedCornerShape(topStart = 8.dp, topEnd = 8.dp)
            }
            ModalBottomSheet(
                onDismissRequest = { dismiss?.invoke() },
                shape = bottomShape,
                containerColor = surfaceColor ?: MaterialTheme.colorScheme.surfaceContainerLow,
                scrimColor = if (noOverlay) Color.Transparent else BottomSheetDefaults.ScrimColor,
                dragHandle = if (isMaterial) {
                    { BottomSheetDefaults.DragHandle() }
                } else {
                    null
                },
                sheetGesturesEnabled = dismiss != null && !overlayLocked,
                properties = ModalBottomSheetProperties(
                    shouldDismissOnBackPress = allowBackDismiss,
                    shouldDismissOnClickOutside = dismiss != null && !overlayLocked,
                ),
            ) {
                CompositionLocalProvider(
                    LocalSheetWindow provides true,
                    LocalInsideVerticalScroll provides true,
                ) {
                    LayerHost(
                        modifier
                            .fillMaxWidth()
                            .verticalScroll(rememberScrollState())
                            .navigationBarsPadding()
                            .padding(horizontal = 16.dp, vertical = 12.dp),
                        children,
                    )
                }
            }
        } else if (placement != SheetPlacement.CENTER) {
            val edgeAlignment = when (placement) {
                SheetPlacement.LEFT -> Alignment.CenterStart
                SheetPlacement.RIGHT -> Alignment.CenterEnd
                SheetPlacement.TOP -> Alignment.TopCenter
                else -> Alignment.Center
            }
            val edgeShape = when (placement) {
                SheetPlacement.LEFT -> if (isMaterial) RoundedCornerShape(topEnd = 16.dp, bottomEnd = 16.dp) else RoundedCornerShape(0.dp)
                SheetPlacement.RIGHT -> if (isMaterial) RoundedCornerShape(topStart = 16.dp, bottomStart = 16.dp) else RoundedCornerShape(0.dp)
                SheetPlacement.TOP -> if (isMaterial) RoundedCornerShape(bottomStart = 28.dp, bottomEnd = 28.dp) else RoundedCornerShape(bottomStart = 8.dp, bottomEnd = 8.dp)
                else -> dialogShape
            }
            val panelModifier = when (placement) {
                SheetPlacement.LEFT, SheetPlacement.RIGHT ->
                    Modifier.fillMaxHeight().fillMaxWidth(0.80f).widthIn(min = 280.dp, max = 300.dp)
                SheetPlacement.TOP -> Modifier.fillMaxWidth()
                else -> Modifier.fillMaxWidth()
            }
            val edgePadding = when (placement) {
                SheetPlacement.LEFT, SheetPlacement.RIGHT ->
                    if (isMaterial) PaddingValues(horizontal = 12.dp, vertical = 16.dp)
                    else PaddingValues(horizontal = 12.dp, vertical = 12.dp)
                else -> contentPadding
            }
            Dialog(
                onDismissRequest = { dismiss?.invoke() },
                properties = DialogProperties(
                    usePlatformDefaultWidth = false,
                    dismissOnBackPress = allowBackDismiss,
                    dismissOnClickOutside = dismiss != null && !overlayLocked,
                ),
            ) {
                val scrimInteraction = remember { MutableInteractionSource() }
                val cardInteraction = remember { MutableInteractionSource() }
                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .background(if (noOverlay) Color.Transparent else Color.Black.copy(alpha = 0.32f))
                        .testTag("ewe-modal-backdrop")
                        .semantics { testTagsAsResourceId = true }
                        .clickable(
                            enabled = dismiss != null && !overlayLocked,
                            interactionSource = scrimInteraction,
                            indication = null,
                            onClick = { dismiss?.invoke() },
                        ),
                    contentAlignment = edgeAlignment,
                ) {
                    Surface(
                        modifier = panelModifier
                            .then(modifier)
                            .clickable(
                                interactionSource = cardInteraction,
                                indication = null,
                                onClick = {},
                            ),
                        shape = edgeShape,
                        color = surfaceColor ?: MaterialTheme.colorScheme.surfaceContainerLow,
                        contentColor = contentColor ?: contentColorFor(surfaceColor ?: MaterialTheme.colorScheme.surfaceContainerLow),
                        tonalElevation = if (isMaterial) 6.dp else 0.dp,
                        shadowElevation = if (isMaterial) 12.dp else 0.dp,
                        border = if (showBorder) {
                            BorderStroke(1.dp, borderColor ?: MaterialTheme.colorScheme.outlineVariant)
                        } else {
                            null
                        },
                    ) {
                        LayerHost {
                            val resolvedContentColor = contentColor ?: LocalContentColor.current
                            CompositionLocalProvider(
                                LocalContentColor provides resolvedContentColor,
                                LocalInsideVerticalScroll provides true,
                            ) {
                                Column(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .verticalScroll(rememberScrollState())
                                        .padding(edgePadding),
                                    verticalArrangement = Arrangement.spacedBy(8.dp),
                                ) { children() }
                            }
                        }
                    }
                    if (toastItems.isNotEmpty()) {
                        Column(
                            modifier = Modifier
                                .align(Alignment.TopCenter)
                                .padding(top = 16.dp, start = 16.dp, end = 16.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            toastItems.forEach { (itemId, itemText) ->
                                Surface(
                                    shape = RoundedCornerShape(12.dp),
                                    color = MaterialTheme.colorScheme.inverseSurface,
                                    shadowElevation = 6.dp,
                                ) {
                                    val textMod = itemId?.let {
                                        Modifier.testTag(it).semantics { testTagsAsResourceId = true }
                                    } ?: Modifier
                                    Text(
                                        text = itemText,
                                        color = MaterialTheme.colorScheme.inverseOnSurface,
                                        style = MaterialTheme.typography.bodyMedium,
                                        modifier = textMod.padding(horizontal = 16.dp, vertical = 10.dp),
                                    )
                                }
                            }
                        }
                    }
                }
            }
        } else {
            Dialog(
                onDismissRequest = { dismiss?.invoke() },
                properties = DialogProperties(
                    usePlatformDefaultWidth = false,
                    dismissOnBackPress = allowBackDismiss,
                    dismissOnClickOutside = dismiss != null && !overlayLocked,
                ),
            ) {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 24.dp)
                        .widthIn(min = minDialogWidth, max = maxDialogWidth),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Surface(
                        modifier = modifier.fillMaxWidth(),
                        shape = dialogShape,
                        color = surfaceColor ?: MaterialTheme.colorScheme.surfaceContainerHigh,
                        contentColor = contentColor ?: contentColorFor(surfaceColor ?: MaterialTheme.colorScheme.surfaceContainerHigh),
                        tonalElevation = tonalElevation,
                        shadowElevation = shadowElevation,
                        border = if (showBorder) {
                            BorderStroke(1.dp, borderColor ?: MaterialTheme.colorScheme.outlineVariant)
                        } else {
                            null
                        },
                    ) {
                        LayerHost {
                            val resolvedContentColor = contentColor ?: LocalContentColor.current
                            CompositionLocalProvider(
                                LocalContentColor provides resolvedContentColor,
                                LocalInsideVerticalScroll provides false,
                                LocalInsideMaterialAlertDialog provides isMaterialAlertDialog,
                            ) {
                                Column(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .padding(contentPadding),
                                    verticalArrangement = Arrangement.spacedBy(if (isMaterialAlertDialog) 0.dp else 12.dp),
                                ) { children() }
                            }
                        }
                    }
                    if (toastItems.isNotEmpty()) {
                        Column(
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            toastItems.forEach { (itemId, itemText) ->
                                Surface(
                                    modifier = Modifier
                                        .testTag("ewe-notification-card")
                                        .semantics { testTagsAsResourceId = true },
                                    shape = RoundedCornerShape(12.dp),
                                    color = MaterialTheme.colorScheme.inverseSurface,
                                    shadowElevation = 6.dp,
                                ) {
                                    val textMod = itemId?.let {
                                        Modifier.testTag(it).semantics { testTagsAsResourceId = true }
                                    } ?: Modifier
                                    Text(
                                        text = itemText,
                                        color = MaterialTheme.colorScheme.inverseOnSurface,
                                        style = MaterialTheme.typography.bodyMedium,
                                        modifier = textMod.padding(horizontal = 16.dp, vertical = 10.dp),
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

/** Measure the panel from its children. A modal parent can supply the Material sheet surface. */
internal object BottomSheetComponent {
    @Composable
    fun Children(nodes: List<NodeRecord>, child: @Composable (NodeRecord) -> Unit) {
        val pair = nodes.zipWithNext().firstOrNull { (first, second) ->
            setOf(first.kind, second.kind) ==
                setOf(NodeKind.CANCEL_BUTTON, NodeKind.SUBMIT_BUTTON)
        }
        for (node in nodes) key(node.renderIdentity) {
            when (node) {
                pair?.first -> {
                    val cancelFirst = node.kind == NodeKind.CANCEL_BUTTON
                    val cancel = if (cancelFirst) node else pair.second
                    val submit = if (cancelFirst) pair.second else node
                    FlowRow(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End),
                    ) {
                        child(cancel)
                        child(submit)
                    }
                }
                pair?.second -> Unit
                else -> child(node)
            }
        }
    }

    @Composable
    fun Render(modifier: Modifier, children: @Composable () -> Unit) {
        val anchor = LocalOverlayAlignment.current?.let { scope ->
            with(scope) { Modifier.align(Alignment.BottomCenter) }
        } ?: Modifier
        val content: @Composable () -> Unit = {
            Column(
                Modifier.fillMaxWidth().padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) { FormScope(children) }
        }
        if (LocalSheetWindow.current) {
            CompositionLocalProvider(LocalSheetWindow provides false) { Box(anchor.then(modifier)) { content() } }
        } else {
            CompositionLocalProvider(LocalOverlayAlignment provides null) {
                Surface(
                    anchor.then(modifier).fillMaxWidth()
                        .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom)),
                    shape = MaterialTheme.shapes.large,
                    content = content,
                )
            }
        }
    }
}

/** Measure a trailing sheet first. The preceding children receive the remaining height. */
@Composable
internal fun InlineSheetLayout(
    modifier: Modifier,
    leading: @Composable () -> Unit,
    sheet: @Composable () -> Unit,
) {
    Layout(modifier = modifier, content = {
        Box { leading() }
        Box { sheet() }
    }) { children, constraints ->
        val loose = constraints.copy(minWidth = 0, minHeight = 0)
        val panel = children[1].measure(loose)
        val available = if (constraints.hasBoundedHeight) loose.maxHeight - panel.height else loose.maxHeight
        val body = children[0].measure(loose.copy(maxHeight = available))
        val height = if (constraints.hasBoundedHeight) constraints.maxHeight else body.height + panel.height
        val placedHeight = height.coerceAtLeast(constraints.minHeight)
        layout(maxOf(constraints.minWidth, body.width, panel.width), placedHeight) {
            body.placeRelative(0, 0)
            panel.placeRelative(0, placedHeight - panel.height)
        }
    }
}

/** Find an explicit cancel button (`NodeKind.CANCEL_BUTTON`) inside this modal without entering another modal. */
private fun findExplicitCancelButton(root: NodeRecord, lookup: (UInt) -> NodeRecord?): NodeRecord? {
    fun search(node: NodeRecord): NodeRecord? {
        for (id in node.children) {
            val child = lookup(id) ?: continue
            if (child.kind == NodeKind.MODAL) continue
            if (!child.disabled && EventId.TAP in child.actions && child.kind == NodeKind.CANCEL_BUTTON) {
                return child
            }
            search(child)?.let { return it }
        }
        return null
    }
    return search(root)
}

/** Find the cancel or close action inside this modal without entering another modal. */
internal fun findCancelAction(root: NodeRecord, lookup: (UInt) -> NodeRecord?): NodeRecord? {
    var fallback: NodeRecord? = null
    fun search(node: NodeRecord): NodeRecord? {
        for (id in node.children) {
            val child = lookup(id) ?: continue
            if (child.kind == NodeKind.MODAL) continue
            if (!child.disabled && EventId.TAP in child.actions) {
                if (child.kind == NodeKind.CANCEL_BUTTON) return child
                if (fallback == null && child.kind == NodeKind.BUTTON) {
                    val name = child.props[PropId.ID]?.label.orEmpty()
                    if (name.contains("close", ignoreCase = true) ||
                        name.contains("cancel", ignoreCase = true) ||
                        name.contains("dismiss", ignoreCase = true)
                    ) {
                        fallback = child
                    }
                }
            }
            search(child)?.let { return it }
        }
        return null
    }
    return search(root) ?: fallback
}

/** Return the single tap button inside a modal when no explicit cancel button exists. */
private fun findSingleActionFallback(root: NodeRecord, lookup: (UInt) -> NodeRecord?): NodeRecord? {
    val buttons = mutableListOf<NodeRecord>()
    fun collect(node: NodeRecord) {
        for (id in node.children) {
            val child = lookup(id) ?: continue
            if (child.kind == NodeKind.MODAL) continue
            if (!child.disabled && EventId.TAP in child.actions &&
                (child.kind == NodeKind.BUTTON || child.kind == NodeKind.SUBMIT_BUTTON ||
                    child.kind == NodeKind.DESTRUCTIVE_BUTTON)
            ) {
                buttons += child
                if (buttons.size > 1) return
            }
            collect(child)
            if (buttons.size > 1) return
        }
    }
    collect(root)
    return buttons.singleOrNull()
}

/** Read visible toast items from sibling notification nodes so they stay visible above the modal scrim. */
private fun findSiblingToastNodes(modal: NodeRecord, lookup: (UInt) -> NodeRecord?): List<Pair<String?, String>> {
    val parent = modal.parent?.let(lookup) ?: return emptyList()
    val items = mutableListOf<Pair<String?, String>>()
    for (siblingId in parent.children) {
        if (siblingId == modal.id) continue
        val sibling = lookup(siblingId) ?: continue
        val classes = sibling.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
        val idName = sibling.props[PropId.ID]?.label.orEmpty()
        val isToastSibling = "kit-confirm-toast" in classes ||
            "kit-dialog-status-row" in classes ||
            idName.contains("notification", ignoreCase = true) ||
            idName == "sheet-selection-report"
        if (!isToastSibling) continue
        fun gather(node: NodeRecord) {
            node.text?.trim()?.takeIf { it.isNotEmpty() }?.let { text ->
                items += node.props[PropId.ID]?.label to text
            }
            for (childId in node.children) lookup(childId)?.let(::gather)
        }
        gather(sibling)
    }
    return items
}

private val NodeRecord.disabled: Boolean
    get() = props[PropId.ENABLED] == Property.Flag(false)

/** Read an input from its original control. Keep each form's active fields separate. */
internal class SheetInputs {
    val fields = mutableMapOf<NodeRecord, () -> String>()
    private val drafts = mutableMapOf<String, String>()

    /** A named field keeps its draft across a named swap of its record. */
    fun draft(name: String?): String? = name?.let(drafts::get)

    fun setDraft(name: String?, value: String) {
        if (name != null) drafts[name] = value
    }

    fun submit(button: NodeRecord, parent: NodeRecord?, lookup: (UInt) -> NodeRecord?, bridge: EventBridge) {
        val field = parent?.children?.mapNotNull(lookup)?.singleOrNull {
            it in fields && !it.disabled && EventId.SUBMIT in it.actions
        }
        val value = field?.let { fields.getValue(it)() }.orEmpty()
        if (EventId.TAP in button.actions) bridge.send(EventId.TAP, button.id, value)
        else if (field != null) bridge.send(EventId.SUBMIT, field.id, value)
    }
}

internal val FormInputs = compositionLocalOf<SheetInputs?> { null }

@Composable
internal fun FormScope(children: @Composable () -> Unit) {
    val inputs = remember { SheetInputs() }
    CompositionLocalProvider(FormInputs provides inputs, content = children)
}

/** A named stack is a form. Its field and submit button share one input scope. */
@Composable
internal fun NamedForm(record: NodeRecord, content: @Composable () -> Unit) {
    if (record.kind == NodeKind.STACK && record.props[PropId.ID] != null) FormScope(content)
    else content()
}
