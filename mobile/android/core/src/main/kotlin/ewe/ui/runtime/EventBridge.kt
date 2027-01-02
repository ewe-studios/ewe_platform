package ewe.ui.runtime

import ewe.ui.EventId
import ewe.ui.NodeKind
import ewe.ui.PropId
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

data class EventInput(
    val nodeId: UInt,
    val eventName: String,
    val value: String,
    val checked: Boolean,
    val parentNode: UInt,
    val state: ByteArray,
    val json: ByteArray? = null,
)

interface ActionCore {
    fun hello(): ByteArray

    fun applyCapsFrame(frame: ByteArray)

    suspend fun trigger(reference: String, event: EventInput): ByteArray?
}

class EventBridge(
    private val store: NodeStore,
    private val core: ActionCore,
    private val scope: CoroutineScope,
) {
    private val pendingChanges = mutableSetOf<UInt>()
    private val dispatchMutex = Mutex()
    private val latestTextChangeSeq = mutableMapOf<String, Long>()
    private val pendingTextCounts = mutableMapOf<String, Int>()
    private var nextTextChangeSeq = 0L

    /** Optional callback invoked when all queued text changes for an element finish. */
    var onTextChangeSettled: (() -> Unit)? = null

    /** Return true while a text change event for `elementId` is queued or in flight. */
    fun hasPendingTextChange(elementId: String?): Boolean =
        elementId != null && (pendingTextCounts[elementId] ?: 0) > 0

    init {
        store.onCaps = { frame ->
            try {
                core.applyCapsFrame(frame)
            } catch (error: Exception) {
                store.onError?.invoke("ActionFailed", error.message.orEmpty())
            }
        }
    }

    fun send(
        event: UShort,
        node: UInt,
        value: String = "",
        checked: Boolean = false,
        onAccepted: (() -> Unit)? = null,
    ) {
        submit(event, node, value, checked, null, onAccepted)
    }

    /** Find a named element in the view without exposing its renderer handle. */
    fun containsElement(name: String, view: String): Boolean =
        store.viewStore(view)?.nodes?.any { it.props[PropId.ID] == Property.Text(name) } == true

    /** Send typed input to a host action in a named view. */
    suspend fun <T> triggerStructured(reference: String, view: String, value: T, encode: (T) -> String) {
        val destination = requireNotNull(store.viewStore(view)) { "Unknown view: $view" }
        val input = EventInput(0u, "host", "", false, 0u, byteArrayOf(), encode(value).encodeToByteArray())
        core.trigger(reference, input)?.let {
            check(destination.receive(it)) { "Invalid frame for view: $view" }
        }
    }

    fun reportError(code: String, message: String) {
        store.onError?.invoke(code, message)
    }

    /** Encode one application value with the serializer supplied by the form author. */
    fun <T> sendStructured(event: UShort, node: UInt, value: T, encode: (T) -> String) {
        submit(event, node, "", false, encode(value).encodeToByteArray())
    }

    private fun submit(
        event: UShort,
        node: UInt,
        value: String,
        checked: Boolean,
        json: ByteArray?,
        onAccepted: (() -> Unit)? = null,
    ) {
        val record = store.record(node) ?: return
        val reference = record.actions[event] ?: return
        val name = Names.eventId[event]?.lowercase() ?: return
        val isCheckbox = record.kind == NodeKind.CHECKBOX
        val checkedChange =
            (record.kind == NodeKind.TOGGLE || isCheckbox || record.kind == NodeKind.TOGGLE_BUTTON) &&
                event == EventId.CHANGE && json == null
        if (checkedChange) {
            val mixed = isCheckbox && record.props[PropId.INDETERMINATE] == Property.Flag(true)
            val current = record.props[PropId.CHECKED] == Property.Flag(true)
            if (record.props[PropId.ENABLED] == Property.Flag(false) ||
                record.props[PropId.HIDDEN] == Property.Flag(true) ||
                (!mixed && current == checked) ||
                !pendingChanges.add(node)
            ) return
        }
        val elementId = record.props[PropId.ID]?.label
        val isTextChange = (
            record.kind == NodeKind.TEXT_INPUT ||
                record.kind == NodeKind.SEARCH_INPUT ||
                record.kind == NodeKind.TEXTAREA
            ) && event == EventId.CHANGE && json == null && elementId != null
        val mySeq = if (isTextChange) {
            val seq = ++nextTextChangeSeq
            latestTextChangeSeq[elementId] = seq
            pendingTextCounts[elementId] = (pendingTextCounts[elementId] ?: 0) + 1
            seq
        } else {
            0L
        }
        scope.launch {
            if (isTextChange) {
                delay(150)
            }
            dispatchMutex.withLock {
                try {
                    if (isTextChange && latestTextChangeSeq[elementId] != mySeq) {
                        return@withLock
                    }
                    val activeRecord = store.record(node)
                        ?: elementId?.let { target ->
                            store.nodes.firstOrNull { it.props[PropId.ID] == Property.Text(target) }
                        }
                        ?: return@withLock
                    val activeRef = activeRecord.actions[event] ?: reference
                    val input = EventInput(
                        activeRecord.id,
                        name,
                        if (checkedChange) checked.toString() else value,
                        checked,
                        activeRecord.parent ?: 0u,
                        activeRecord.state,
                        json,
                    )
                    val errorCountBefore = store.errors.size
                    val reply = core.trigger(activeRef, input)
                    store.notifyTransportRecovered()
                    if (reply == null) {
                        onAccepted?.invoke()
                    } else {
                        val applied = store.receive(reply)
                        if (applied && store.errors.size == errorCountBefore) {
                            onAccepted?.invoke()
                        }
                    }
                } catch (cancel: CancellationException) {
                    throw cancel
                } catch (error: Exception) {
                    val code = if (isTransportThrowable(error)) "Transport" else "ActionFailed"
                    store.onError?.invoke(code, error.message.orEmpty())
                } finally {
                    if (checkedChange) pendingChanges.remove(node)
                    if (isTextChange) {
                        val remaining = (pendingTextCounts[elementId] ?: 1) - 1
                        if (remaining <= 0) {
                            pendingTextCounts.remove(elementId)
                            onTextChangeSettled?.invoke()
                        } else {
                            pendingTextCounts[elementId] = remaining
                        }
                    }
                }
            }
        }
    }
}
