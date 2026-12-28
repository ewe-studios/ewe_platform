package ewe.ui.compose

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import ewe.ui.*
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
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

/** Verify sliders and custom borders render on an Android device. */
class ControlsAndBordersTest {
    @get:Rule val compose = createComposeRule()

    private class NoopCore : ActionCore {
        override fun hello(): ByteArray = byteArrayOf()
        override fun applyCapsFrame(frame: ByteArray) = Unit
        override suspend fun trigger(reference: String, event: EventInput): ByteArray? = null
    }

    @Test
    fun rendersSlidersPerEdgeBordersAndDashedBorders() {
        val theme = EweTheme.fromManifest(
            """
            {
              "screen": {
                "background": ["#F8FAFC", "#0F172A"],
                "padding": ["20", "20"],
                "gap": ["16", "16"],
                "fill-width": ["true", "true"]
              },
              "title": {
                "color": ["#0F172A", "#F8FAFC"],
                "font-size": ["20", "20"],
                "font-weight": ["700", "700"]
              },
              "divider-card": {
                "background": ["#FFFFFF", "#1E293B"],
                "padding": ["14", "14"],
                "border-color": ["#2563EB", "#60A5FA"],
                "border-bottom-width": ["3", "3"],
                "border-left-width": ["4", "4"],
                "fill-width": ["true", "true"]
              },
              "dashed-card": {
                "background": ["#FFFFFF", "#1E293B"],
                "padding": ["14", "14"],
                "border-color": ["#059669", "#34D399"],
                "border-width": ["2", "2"],
                "border-style": ["dashed", "dashed"],
                "border-radius": ["12", "12"],
                "fill-width": ["true", "true"]
              },
              "label": {
                "color": ["#334155", "#E2E8F0"],
                "font-size": ["14", "14"],
                "font-weight": ["600", "600"]
              }
            }
            """.trimIndent(),
        )
        val store = NodeStore({ _, _ -> Cancel {} })
        assertTrue(store.receive(controlsFrame()))
        val bridge = EventBridge(store, NoopCore(), CoroutineScope(Dispatchers.Main + SupervisorJob()))

        store.record(1u)!!.props[PropId.UTILITY_CLASSES] = Property.Text("screen")
        store.record(2u)!!.props[PropId.UTILITY_CLASSES] = Property.Text("title")
        store.record(3u)!!.apply {
            props[PropId.ID] = Property.Text("divider-card")
            props[PropId.UTILITY_CLASSES] = Property.Text("divider-card")
        }
        store.record(4u)!!.props[PropId.UTILITY_CLASSES] = Property.Text("label")
        store.record(5u)!!.apply {
            props[PropId.ID] = Property.Text("volume-slider")
            props[PropId.RANGE_MIN] = Property.Text("0")
            props[PropId.RANGE_MAX] = Property.Text("100")
            props[PropId.RANGE_STEP] = Property.Text("5")
            props[PropId.VALUE] = Property.Text("65")
        }
        store.record(6u)!!.apply {
            props[PropId.ID] = Property.Text("dashed-card")
            props[PropId.UTILITY_CLASSES] = Property.Text("dashed-card")
        }
        store.record(7u)!!.props[PropId.UTILITY_CLASSES] = Property.Text("label")
        store.record(8u)!!.apply {
            props[PropId.ID] = Property.Text("price-range")
            props[PropId.RANGE_MIN] = Property.Text("0")
            props[PropId.RANGE_MAX] = Property.Text("100")
            props[PropId.RANGE_STEP] = Property.Text("10")
            props[PropId.VALUE] = Property.Text("20,80")
        }

        compose.setContent {
            EweScreen(store = store, bridge = bridge, theme = theme)
        }

        compose.onNodeWithText("Android Wave P1 Verification").assertIsDisplayed()
        compose.onNodeWithTag("divider-card").assertIsDisplayed()
        compose.onNodeWithTag("volume-slider").assertIsDisplayed()
        compose.onNodeWithTag("dashed-card").assertIsDisplayed()
        compose.onNodeWithTag("price-range").assertIsDisplayed()

        // Allow an external adb screencap when invoked in capture mode.
        val holdMs = androidx.test.platform.app.InstrumentationRegistry.getArguments()
            .getString("eweCaptureHoldMs")?.toLongOrNull() ?: 0L
        if (holdMs > 0L) {
            Thread.sleep(holdMs)
        }
    }

    private fun controlsFrame(): ByteArray {
        val b = FlatBufferBuilder()
        val rows = mutableListOf<Int>()
        fun emit(type: UByte, payload: Int) {
            val op = Operation.createOperation(b, type, payload, 0u, 0, 0u, 0, 0)
            rows += Message.createMessage(b, op, 0, 0)
        }
        fun add(parent: UInt, id: UInt, kind: UShort) {
            emit(UiOperation.CreateNode, CreateNode.createCreateNode(b, id, kind))
            emit(UiOperation.AppendChild, AppendChild.createAppendChild(b, parent, id))
        }
        add(1u, 2u, NodeKind.TEXT)
        emit(UiOperation.SetText, SetText.createSetText(b, 2u, b.createString("Android Wave P1 Verification")))
        add(1u, 3u, NodeKind.STACK)
        add(3u, 4u, NodeKind.TEXT)
        emit(UiOperation.SetText, SetText.createSetText(b, 4u, b.createString("Per-Edge Border + Slider")))
        add(3u, 5u, NodeKind.SLIDER)
        add(1u, 6u, NodeKind.STACK)
        add(6u, 7u, NodeKind.TEXT)
        emit(UiOperation.SetText, SetText.createSetText(b, 7u, b.createString("Dashed Border + Range Slider")))
        add(6u, 8u, NodeKind.RANGE_SLIDER)
        val body = FrameMessage.createFrameMessage(b, 0uL, FrameMessage.createMessagesVector(b, rows.toIntArray()))
        Frame.finishFrameBuffer(b, Frame.createFrame(b, 1u, 0u, 0uL, FrameKind.FrameMessage, body))
        return b.sizedByteArray()
    }

    @Test
    fun insetListInsideScrollRendersWithoutCrashing() {
        val store = NodeStore({ _, _ -> Cancel {} })
        assertTrue(store.receive(scrollWithInsetListFrame()))
        val bridge = EventBridge(store, NoopCore(), CoroutineScope(Dispatchers.Main + SupervisorJob()))

        compose.setContent {
            EweScreen(store = store, bridge = bridge)
        }

        compose.onNodeWithText("First list item").assertIsDisplayed()
        compose.onNodeWithText("Second list item").assertIsDisplayed()
    }

    private fun scrollWithInsetListFrame(): ByteArray {
        val b = FlatBufferBuilder()
        val rows = mutableListOf<Int>()
        fun emit(type: UByte, payload: Int) {
            val op = Operation.createOperation(b, type, payload, 0u, 0, 0u, 0, 0)
            rows += Message.createMessage(b, op, 0, 0)
        }
        fun add(parent: UInt, id: UInt, kind: UShort) {
            emit(UiOperation.CreateNode, CreateNode.createCreateNode(b, id, kind))
            emit(UiOperation.AppendChild, AppendChild.createAppendChild(b, parent, id))
        }
        add(1u, 2u, NodeKind.SCROLL)
        add(2u, 3u, NodeKind.INSET_LIST)
        add(3u, 4u, NodeKind.TEXT)
        emit(UiOperation.SetText, SetText.createSetText(b, 4u, b.createString("First list item")))
        add(3u, 5u, NodeKind.TEXT)
        emit(UiOperation.SetText, SetText.createSetText(b, 5u, b.createString("Second list item")))
        val body = FrameMessage.createFrameMessage(b, 0uL, FrameMessage.createMessagesVector(b, rows.toIntArray()))
        Frame.finishFrameBuffer(b, Frame.createFrame(b, 1u, 0u, 0uL, FrameKind.FrameMessage, body))
        return b.sizedByteArray()
    }
}
