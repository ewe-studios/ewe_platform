package ewe.ui.compose

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.staticCompositionLocalOf
import ewe.ui.EventId
import ewe.ui.NodeKind
import ewe.ui.PropId
import ewe.ui.runtime.EventBridge
import ewe.ui.runtime.NodeRecord
import ewe.ui.runtime.NodeStore
import ewe.ui.runtime.Property
import kotlinx.coroutines.flow.distinctUntilChanged

/**
 * Stores bounded scroll offsets across route transitions within a host session.
 *
 * The default cap of 64 entries bounds in-memory state per session with least-recently-used
 * eviction.
 */
class ScrollPositionStore(val maxEntries: Int = 64) {
    private val offsets = LinkedHashMap<String, Int>(16, 0.75f, true)

    /** Return the saved pixel offset for [key], or 0 when absent. */
    fun get(key: String): Int = offsets[key] ?: 0

    /** Save a non-negative pixel offset for [key], evicting the oldest entry above [maxEntries]. */
    fun save(key: String, offset: Int) {
        if (maxEntries <= 0) {
            offsets.clear()
            return
        }
        offsets[key] = offset.coerceAtLeast(0)
        while (offsets.size > maxEntries) {
            val eldest = offsets.entries.iterator().next().key
            offsets.remove(eldest)
        }
    }

    /** Remove the saved pixel offset for [key]. */
    fun clear(key: String) {
        offsets.remove(key)
    }

    /** Remove all saved scroll positions. */
    fun clearAll() {
        offsets.clear()
    }
}

/** Provides the host-scoped scroll position store to scroll containers. */
val LocalScrollPositionStore = staticCompositionLocalOf<ScrollPositionStore?> { null }

/**
 * Remember a [ScrollState] that restores and persists its offset in [LocalScrollPositionStore]
 * when [storageKey] is non-null.
 *
 * Keys state creation on [storageKey] and waits until layout measures (`maxValue > 0`) before
 * restoring or overwriting saved offsets.
 */
@Composable
fun rememberPersistedScrollState(storageKey: String?): ScrollState {
    val store = LocalScrollPositionStore.current
    return key(storageKey) {
        val initial = if (storageKey != null && store != null) store.get(storageKey) else 0
        val state = rememberScrollState(initial = initial)
        var pendingRestore by remember(storageKey) { mutableStateOf(initial.takeIf { it > 0 }) }
        if (storageKey != null && store != null) {
            LaunchedEffect(storageKey, store, state) {
                snapshotFlow { Triple(state.value, state.maxValue, state.isScrollInProgress) }
                    .distinctUntilChanged()
                    .collect { (value, maxValue, scrolling) ->
                        val target = pendingRestore
                        if (target != null) {
                            if (scrolling) {
                                pendingRestore = null
                                if (maxValue > 0 || value > 0) {
                                    store.save(storageKey, value)
                                }
                            } else if (maxValue > 0) {
                                val clamped = target.coerceAtMost(maxValue)
                                if (value != clamped) {
                                    state.scrollTo(clamped)
                                }
                                if (maxValue >= target) {
                                    pendingRestore = null
                                }
                            }
                        } else if (maxValue > 0 || value > 0) {
                            store.save(storageKey, value)
                        }
                    }
            }
            DisposableEffect(storageKey, store, state) {
                onDispose {
                    if (pendingRestore == null && (state.maxValue > 0 || state.value > 0)) {
                        store.save(storageKey, state.value)
                    }
                }
            }
        }
        state
    }
}

private val IN_APP_BACK_IDS = setOf("panel-back", "mobile-detail-back", "show-catalog")

/**
 * Find the active, visible in-app back action node reachable from [rootId].
 *
 * Skips hidden subtrees and disabled nodes so root catalog screens return null.
 */
fun findInAppBackNode(store: NodeStore, rootId: UInt = 1u): NodeRecord? {
    val queue = ArrayDeque<UInt>()
    queue.addLast(rootId)
    while (queue.isNotEmpty()) {
        val current = store.record(queue.removeFirst()) ?: continue
        val hidden = (current.props[PropId.HIDDEN] as? Property.Flag)?.value == true
        if (hidden) continue
        val enabled = (current.props[PropId.ENABLED] as? Property.Flag)?.value ?: true
        val idName = current.props[PropId.ID]?.label
        if (
            enabled &&
            idName in IN_APP_BACK_IDS &&
            EventId.TAP in current.actions &&
            (current.kind == NodeKind.BUTTON || current.kind == NodeKind.TOOLBAR_BUTTON)
        ) {
            return current
        }
        for (childId in current.children) {
            queue.addLast(childId)
        }
    }
    return null
}

/**
 * Find an open visible overlay or bottom sheet reachable from [rootId].
 */
fun findOpenOverlayNode(store: NodeStore, rootId: UInt = 1u): NodeRecord? {
    val queue = ArrayDeque<UInt>()
    queue.addLast(rootId)
    var found: NodeRecord? = null
    while (queue.isNotEmpty()) {
        val current = store.record(queue.removeFirst()) ?: continue
        val hidden = (current.props[PropId.HIDDEN] as? Property.Flag)?.value == true
        if (hidden) continue
        if (current.kind == NodeKind.OVERLAY || current.kind == NodeKind.BOTTOM_SHEET) {
            found = current
        }
        for (childId in current.children) {
            queue.addLast(childId)
        }
    }
    return found
}

/**
 * Intercept the Android system back button with overlay-first priority.
 *
 * Order: non-modal overlay entries, open overlay or bottom sheet, then active in-app back node.
 * When none are active, disables itself so the system handles back.
 */
@Composable
fun EweBackHandler(
    store: NodeStore,
    bridge: EventBridge,
    rootId: UInt = 1u,
    enabled: Boolean = true,
    onBackDispatched: ((NodeRecord) -> Unit)? = null,
) {
    val overlayHost = LocalNonModalOverlayHost.current
    val hasNonModalOverlay = overlayHost != null && overlayHost.entries.isNotEmpty()
    val openOverlay = if (enabled && !hasNonModalOverlay) findOpenOverlayNode(store, rootId) else null
    val backNode = if (enabled && !hasNonModalOverlay && openOverlay == null) {
        findInAppBackNode(store, rootId)
    } else {
        null
    }
    BackHandler(enabled = enabled && (hasNonModalOverlay || openOverlay != null || backNode != null)) {
        if (hasNonModalOverlay && overlayHost != null) {
            overlayHost.entries.keys.lastOrNull()?.let { overlayHost.entries.remove(it) }
            return@BackHandler
        }
        if (openOverlay != null) {
            val cancel = findCancelAction(openOverlay, store::record)
            if (cancel != null) {
                bridge.send(EventId.TAP, cancel.id, cancel.props[PropId.VALUE]?.label.orEmpty())
            }
            return@BackHandler
        }
        val target = backNode ?: return@BackHandler
        onBackDispatched?.invoke(target)
        bridge.send(EventId.TAP, target.id, target.props[PropId.VALUE]?.label.orEmpty())
    }
}
