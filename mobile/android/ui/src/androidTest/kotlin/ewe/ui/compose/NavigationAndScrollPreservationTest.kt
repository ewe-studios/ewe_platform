package ewe.ui.compose

import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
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
import ewe.ui.runtime.ActionCore
import ewe.ui.runtime.Cancel
import ewe.ui.runtime.EventBridge
import ewe.ui.runtime.EventInput
import ewe.ui.runtime.NodeStore
import ewe.ui.runtime.Property
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

/** Live Android checks for system back interception and scroll offset preservation. */
class NavigationAndScrollPreservationTest {
    @get:Rule val compose = createAndroidComposeRule<ComponentActivity>()

    @Test
    fun systemBackDispatchesInAppBackActionInsteadOfExitingActivity() {
        val events = mutableListOf<Pair<String, EventInput>>()
        val core = object : ActionCore {
            override fun hello(): ByteArray = byteArrayOf()
            override fun applyCapsFrame(frame: ByteArray) = Unit
            override suspend fun trigger(reference: String, event: EventInput): ByteArray? {
                events += reference to event
                return null
            }
        }
        val b = FlatBufferBuilder()
        val rows = mutableListOf<Int>()
        fun emit(type: UByte, payload: Int) {
            val op = Operation.createOperation(b, type, payload, 0u, 0, 0u, 0, 0)
            rows += Message.createMessage(b, op, 0, 0)
        }
        emit(UiOperation.CreateNode, CreateNode.createCreateNode(b, 2u, NodeKind.BUTTON))
        emit(UiOperation.AppendChild, AppendChild.createAppendChild(b, 1u, 2u))
        val body = FrameMessage.createFrameMessage(b, 0uL, FrameMessage.createMessagesVector(b, rows.toIntArray()))
        Frame.finishFrameBuffer(b, Frame.createFrame(b, 1u, 0u, 0uL, FrameKind.FrameMessage, body))

        val store = NodeStore({ _, _ -> Cancel {} })
        assertTrue(store.receive(b.sizedByteArray()))
        store.record(2u)!!.apply {
            props[PropId.ID] = Property.Text("panel-back")
            props[PropId.VALUE] = Property.Text("panel-back")
            text = "Back"
            actions[EventId.TAP] = "server:select_explorer_panel"
        }
        val bridge = EventBridge(store, core, CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate))

        compose.setContent {
            EweBackHandler(store = store, bridge = bridge)
            EweScreen(store = store, bridge = bridge)
        }
        compose.waitForIdle()

        compose.runOnUiThread {
            compose.activity.onBackPressedDispatcher.onBackPressed()
        }
        compose.waitForIdle()

        assertFalse("Activity must stay open when in-app back is handled", compose.activity.isFinishing)
        assertEquals(1, events.size)
        assertEquals("server:select_explorer_panel", events[0].first)
        assertEquals("panel-back", events[0].second.value)
    }

    @Test
    fun namedScrollContainerRestoresOffsetAfterHideAndReturn() {
        val core = object : ActionCore {
            override fun hello(): ByteArray = byteArrayOf()
            override fun applyCapsFrame(frame: ByteArray) = Unit
            override suspend fun trigger(reference: String, event: EventInput): ByteArray? = null
        }
        val b = FlatBufferBuilder()
        val rows = mutableListOf<Int>()
        fun emit(type: UByte, payload: Int) {
            val op = Operation.createOperation(b, type, payload, 0u, 0, 0u, 0, 0)
            rows += Message.createMessage(b, op, 0, 0)
        }
        emit(UiOperation.CreateNode, CreateNode.createCreateNode(b, 2u, NodeKind.SCROLL))
        emit(UiOperation.AppendChild, AppendChild.createAppendChild(b, 1u, 2u))
        for (i in 0 until 24) {
            val itemId = (10 + i).toUInt()
            emit(UiOperation.CreateNode, CreateNode.createCreateNode(b, itemId, NodeKind.TEXT))
            emit(UiOperation.AppendChild, AppendChild.createAppendChild(b, 2u, itemId))
        }
        val body = FrameMessage.createFrameMessage(b, 0uL, FrameMessage.createMessagesVector(b, rows.toIntArray()))
        Frame.finishFrameBuffer(b, Frame.createFrame(b, 1u, 0u, 0uL, FrameKind.FrameMessage, body))

        val store = NodeStore({ _, _ -> Cancel {} })
        assertTrue(store.receive(b.sizedByteArray()))
        store.record(2u)!!.props[PropId.ID] = Property.Text("component-results-scroll")
        for (i in 0 until 24) {
            store.record((10 + i).toUInt())!!.apply {
                text = "Catalog Item $i"
                props[PropId.HEIGHT] = Property.Length(72f, 0u)
            }
        }
        val bridge = EventBridge(store, core, CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate))
        val scrollStore = ScrollPositionStore()
        var showDetail by mutableStateOf(false)

        compose.setContent {
            CompositionLocalProvider(LocalScrollPositionStore provides scrollStore) {
                if (!showDetail) {
                    EweScreen(store = store, bridge = bridge)
                }
            }
        }
        compose.waitForIdle()

        compose.onNodeWithTag("component-results-scroll").performTouchInput {
            swipeUp()
            swipeUp()
        }
        compose.waitForIdle()

        val savedBeforeDetail = scrollStore.get("component-results-scroll:v")
        assertTrue("Expected positive scroll offset after swiping", savedBeforeDetail > 0)
        val scrollTopBefore = compose.onNodeWithTag("component-results-scroll")
            .getUnclippedBoundsInRoot().top.value
        val item0TopBefore = compose.onNodeWithText("Catalog Item 0")
            .getUnclippedBoundsInRoot().top.value
        assertTrue(
            "Expected Catalog Item 0 to be scrolled above viewport top before detail ($item0TopBefore < $scrollTopBefore)",
            item0TopBefore < scrollTopBefore,
        )

        compose.runOnUiThread { showDetail = true }
        compose.waitForIdle()

        compose.runOnUiThread { showDetail = false }
        compose.waitForIdle()

        val restoredAfterBack = scrollStore.get("component-results-scroll:v")
        assertEquals(savedBeforeDetail, restoredAfterBack)
        val item0TopAfter = compose.onNodeWithText("Catalog Item 0")
            .getUnclippedBoundsInRoot().top.value
        assertTrue(
            "Expected Catalog Item 0 rendered position to match pre-detail offset ($item0TopAfter vs $item0TopBefore)",
            kotlin.math.abs(item0TopAfter - item0TopBefore) < 2f,
        )
    }
}
