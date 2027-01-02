package ewe.ui.compose

import ewe.ui.AppendChild
import ewe.ui.CreateNode
import ewe.ui.EventId
import ewe.ui.Frame
import ewe.ui.FrameKind
import ewe.ui.FrameMessage
import ewe.ui.Message
import ewe.ui.NodeKind
import ewe.ui.Operation
import ewe.ui.PropId
import ewe.ui.UiOperation
import ewe.ui.flatbuffers.FlatBufferBuilder
import ewe.ui.runtime.Cancel
import ewe.ui.runtime.NodeStore
import ewe.ui.runtime.Property
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertNotNull
import org.junit.jupiter.api.Assertions.assertNull
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Test

class NavigationStateTest {
    private fun storeWithNodes(nodes: List<Triple<UInt, UShort, UInt>>): NodeStore {
        val b = FlatBufferBuilder()
        val rows = mutableListOf<Int>()
        fun emit(type: UByte, payload: Int) {
            val op = Operation.createOperation(b, type, payload, 0u, 0, 0u, 0, 0)
            rows += Message.createMessage(b, op, 0, 0)
        }
        for ((id, kind, parentId) in nodes) {
            emit(UiOperation.CreateNode, CreateNode.createCreateNode(b, id, kind))
            emit(UiOperation.AppendChild, AppendChild.createAppendChild(b, parentId, id))
        }
        val body = FrameMessage.createFrameMessage(b, 0uL, FrameMessage.createMessagesVector(b, rows.toIntArray()))
        Frame.finishFrameBuffer(b, Frame.createFrame(b, 1u, 0u, 0uL, FrameKind.FrameMessage, body))

        val store = NodeStore({ _, _ -> Cancel {} })
        assertTrue(store.receive(b.sizedByteArray()))
        return store
    }

    @Test
    fun scrollPositionStorePreservesClampsEvictsAndClearsOffsets() {
        val store = ScrollPositionStore(maxEntries = 2)
        assertEquals(0, store.get("component-results-scroll:v"))

        store.save("a", 100)
        store.save("b", 200)
        assertEquals(100, store.get("a"))
        store.save("c", 300)
        // "a" was accessed after "b", so "b" is evicted by LRU.
        assertEquals(100, store.get("a"))
        assertEquals(0, store.get("b"))
        assertEquals(300, store.get("c"))

        store.save("c", -25)
        assertEquals(0, store.get("c"))

        store.clear("a")
        assertEquals(0, store.get("a"))

        store.clearAll()
        assertEquals(0, store.get("c"))
    }

    @Test
    fun findInAppBackNodeIgnoresNonBackSubstringButtonsAndReturnsNullAtRoot() {
        val store = storeWithNodes(
            listOf(
                Triple(2u, NodeKind.BUTTON, 1u),
                Triple(3u, NodeKind.BUTTON, 1u),
            ),
        )
        store.record(2u)!!.apply {
            props[PropId.ID] = Property.Text("background-option")
            text = "Background"
            actions[EventId.TAP] = "server:select_color"
        }
        store.record(3u)!!.apply {
            props[PropId.ID] = Property.Text("feedback-submit")
            text = "Send Feedback"
            actions[EventId.TAP] = "server:send_feedback"
        }

        assertNull(findInAppBackNode(store))
    }

    @Test
    fun findInAppBackNodeFindsVisiblePanelBackAndSkipsHiddenSubtrees() {
        val store = storeWithNodes(
            listOf(
                Triple(2u, NodeKind.STACK, 1u),
                Triple(3u, NodeKind.BUTTON, 2u),
            ),
        )
        store.record(2u)!!.props[PropId.HIDDEN] = Property.Flag(true)
        store.record(3u)!!.props[PropId.ID] = Property.Text("panel-back")
        store.record(3u)!!.actions[EventId.TAP] = "server:select_explorer_panel"

        assertNull(findInAppBackNode(store))

        store.record(2u)!!.props[PropId.HIDDEN] = Property.Flag(false)
        val found = findInAppBackNode(store)
        assertNotNull(found)
        assertEquals(3u, found!!.id)
    }

    @Test
    fun findInAppBackNodeFindsShowCatalogOnStoryScreensAndSkipsDisabled() {
        val store = storeWithNodes(
            listOf(Triple(2u, NodeKind.BUTTON, 1u)),
        )
        store.record(2u)!!.props[PropId.ID] = Property.Text("show-catalog")
        store.record(2u)!!.actions[EventId.TAP] = "server:component_catalog"
        store.record(2u)!!.props[PropId.ENABLED] = Property.Flag(false)

        assertNull(findInAppBackNode(store))

        store.record(2u)!!.props[PropId.ENABLED] = Property.Flag(true)
        val found = findInAppBackNode(store)
        assertNotNull(found)
        assertEquals(2u, found!!.id)
    }

    @Test
    fun findOpenOverlayNodeDetectsVisibleOverlayAndBottomSheet() {
        val store = storeWithNodes(
            listOf(
                Triple(2u, NodeKind.OVERLAY, 1u),
                Triple(3u, NodeKind.BOTTOM_SHEET, 1u),
            ),
        )
        store.record(2u)!!.props[PropId.HIDDEN] = Property.Flag(true)
        store.record(3u)!!.props[PropId.HIDDEN] = Property.Flag(true)
        assertNull(findOpenOverlayNode(store))

        store.record(2u)!!.props[PropId.HIDDEN] = Property.Flag(false)
        assertEquals(2u, findOpenOverlayNode(store)?.id)

        store.record(3u)!!.props[PropId.HIDDEN] = Property.Flag(false)
        assertEquals(3u, findOpenOverlayNode(store)?.id)
    }
}
