package ewe.ui.compose

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.click
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import ewe.ui.*
import ewe.ui.flatbuffers.FlatBufferBuilder
import ewe.ui.runtime.*
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

/** Verify vertical scroll gestures over interactive controls do not steal scroll or fire taps. */
class ScrollAndClickGestureTest {
    @get:Rule val compose = createComposeRule()

    @Test
    fun verticalScrollStartingOnCatalogButtonScrollsWithoutFiringTap() {
        val events = mutableListOf<Pair<String, EventInput>>()
        val core = recordingCore(events)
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
        for (i in 0 until 12) {
            val cardId = (10 + i * 2).toUInt()
            val btnId = (11 + i * 2).toUInt()
            add(2u, cardId, NodeKind.STACK)
            add(cardId, btnId, NodeKind.BUTTON)
            emit(UiOperation.SetText, SetText.createSetText(b, btnId, b.createString("Open Component $i")))
            emit(UiOperation.BindAction, BindAction.createBindAction(b, btnId, EventId.TAP, b.createString("local:open_$i")))
        }
        val body = FrameMessage.createFrameMessage(b, 0uL, FrameMessage.createMessagesVector(b, rows.toIntArray()))
        Frame.finishFrameBuffer(b, Frame.createFrame(b, 1u, 0u, 0uL, FrameKind.FrameMessage, body))

        val store = NodeStore({ _, _ -> Cancel {} })
        assertTrue(store.receive(b.sizedByteArray()))
        store.record(2u)!!.props[PropId.ID] = Property.Text("catalog-scroll")
        for (i in 0 until 12) {
            val btnId = (11 + i * 2).toUInt()
            store.record(btnId)!!.apply {
                props[PropId.ID] = Property.Text("catalog-btn-$i")
                props[PropId.VALUE] = Property.Text("item-$i")
            }
        }
        val theme = EweTheme.fromManifest(
            """
            {
              "card": { "padding": ["16", "16"], "height": ["140", "140"], "fill-width": ["true", "true"] },
              "btn": { "background": ["#2563EB", "#2563EB"], "color": ["#FFFFFF", "#FFFFFF"], "height": ["72", "72"], "fill-width": ["true", "true"] }
            }
            """.trimIndent(),
        )
        for (i in 0 until 12) {
            store.record((10 + i * 2).toUInt())!!.props[PropId.UTILITY_CLASSES] = Property.Text("card")
            store.record((11 + i * 2).toUInt())!!.props[PropId.UTILITY_CLASSES] = Property.Text("btn")
        }

        val bridge = EventBridge(store, core, CoroutineScope(Dispatchers.Main.immediate + SupervisorJob()))
        compose.setContent { EweScreen(store = store, bridge = bridge, theme = theme) }

        val target = compose.onNodeWithTag("catalog-btn-1")
        val initialTop = target.getUnclippedBoundsInRoot().top.value
        target.performTouchInput {
            swipeUp(startY = centerY, endY = centerY - 300f, durationMillis = 300)
        }
        compose.waitForIdle()

        val afterTop = target.getUnclippedBoundsInRoot().top.value
        assertTrue("List must scroll upward (before=$initialTop, after=$afterTop)", afterTop < initialTop - 50f)
        assertEquals("Scrolling on button must fire zero tap events", 0, events.size)

        assertTrue("store.reports=${store.reports}", store.reports.isEmpty())
        assertEquals("local:open_3", store.record(17u)?.actions?.get(EventId.TAP))
        compose.onNodeWithTag("catalog-btn-3").performTouchInput { click() }
        compose.waitForIdle()
        assertEquals(listOf("local:open_3"), events.map { it.first })
    }

    @Test
    fun verticalScrollStartingOnColorWheelCanvasScrollsContainerWithoutSelectingColor() {
        val events = mutableListOf<Pair<String, EventInput>>()
        val core = recordingCore(events)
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
        add(2u, 3u, NodeKind.DRAWING_SURFACE)
        emit(UiOperation.BindAction, BindAction.createBindAction(b, 3u, EventId.CHANGE, b.createString("local:pick_color")))
        add(2u, 4u, NodeKind.TEXT)
        emit(UiOperation.SetText, SetText.createSetText(b, 4u, b.createString("Below color wheel")))
        add(2u, 5u, NodeKind.STACK)
        val body = FrameMessage.createFrameMessage(b, 0uL, FrameMessage.createMessagesVector(b, rows.toIntArray()))
        Frame.finishFrameBuffer(b, Frame.createFrame(b, 1u, 0u, 0uL, FrameKind.FrameMessage, body))

        val store = NodeStore({ _, _ -> Cancel {} })
        assertTrue(store.receive(b.sizedByteArray()))
        val theme = EweTheme.fromManifest(
            """
            {
              "wheel": { "width": ["240", "240"], "height": ["240", "240"] },
              "spacer": { "height": ["1200", "1200"], "fill-width": ["true", "true"] }
            }
            """.trimIndent(),
        )
        store.record(3u)!!.apply {
            props[PropId.ID] = Property.Text("wheel-under-finger")
            props[PropId.UTILITY_CLASSES] = Property.Text("color-sheet-wheel wheel")
            props[PropId.DRAWING] = Property.Drawing(DrawingSpec(DrawingFit.Contain, emptyList()))
            props[PropId.VALUE] = Property.Text("0,0")
        }
        store.record(4u)!!.props[PropId.ID] = Property.Text("below-wheel-label")
        store.record(5u)!!.props[PropId.UTILITY_CLASSES] = Property.Text("spacer")

        val bridge = EventBridge(store, core, CoroutineScope(Dispatchers.Main.immediate + SupervisorJob()))
        compose.setContent { EweScreen(store = store, bridge = bridge, theme = theme) }

        val wheel = compose.onNodeWithTag("wheel-under-finger")
        val label = compose.onNodeWithTag("below-wheel-label")
        val initialTop = label.getUnclippedBoundsInRoot().top.value

        wheel.performTouchInput {
            swipeUp(startY = centerY, endY = centerY - 300f, durationMillis = 250)
        }
        compose.waitForIdle()

        val afterTop = label.getUnclippedBoundsInRoot().top.value
        assertTrue(
            "Vertical drag on color wheel inside scroll view must scroll container (before=$initialTop, after=$afterTop)",
            afterTop < initialTop - 50f,
        )
        assertEquals("Vertical scroll gesture on color wheel must fire zero color change events", 0, events.size)

        wheel.performTouchInput {
            click(Offset(width * 0.7f, height * 0.5f))
        }
        compose.waitForIdle()
        assertTrue("Tap on color wheel must still select color", events.isNotEmpty())
    }

    @Test
    fun verticalScrollStartingOnDrawingCanvasScrollsWithoutSelectingMark() {
        val events = mutableListOf<Pair<String, EventInput>>()
        val core = recordingCore(events)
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
        add(2u, 3u, NodeKind.DRAWING_SURFACE)
        add(2u, 4u, NodeKind.TEXT)
        emit(UiOperation.SetText, SetText.createSetText(b, 4u, b.createString("Below chart")))
        add(2u, 5u, NodeKind.STACK)
        val body = FrameMessage.createFrameMessage(b, 0uL, FrameMessage.createMessagesVector(b, rows.toIntArray()))
        Frame.finishFrameBuffer(b, Frame.createFrame(b, 1u, 0u, 0uL, FrameKind.FrameMessage, body))

        val store = NodeStore({ _, _ -> Cancel {} })
        assertTrue(store.receive(b.sizedByteArray()))
        val theme = EweTheme.fromManifest(
            """
            {
              "chart": { "width": ["300", "300"], "height": ["240", "240"] },
              "spacer": { "height": ["1200", "1200"], "fill-width": ["true", "true"] }
            }
            """.trimIndent(),
        )
        val marks = listOf(
            DrawingMarkSpec("bar-jan", 0xFF2563EBu, 0f, listOf(DrawingStep.Move(0.1f, 0.2f), DrawingStep.Line(0.3f, 0.8f))),
            DrawingMarkSpec("bar-feb", 0xFF16A34Au, 0f, listOf(DrawingStep.Move(0.5f, 0.3f), DrawingStep.Line(0.7f, 0.8f))),
        )
        store.record(3u)!!.apply {
            props[PropId.ID] = Property.Text("chart-under-finger")
            props[PropId.UTILITY_CLASSES] = Property.Text("shared-x-guide chart")
            props[PropId.DRAWING] = Property.Drawing(DrawingSpec(DrawingFit.Stretch, marks))
        }
        store.record(4u)!!.props[PropId.ID] = Property.Text("below-chart-label")
        store.record(5u)!!.props[PropId.UTILITY_CLASSES] = Property.Text("spacer")

        val bridge = EventBridge(store, core, CoroutineScope(Dispatchers.Main.immediate + SupervisorJob()))
        compose.setContent { EweScreen(store = store, bridge = bridge, theme = theme) }

        val chart = compose.onNodeWithTag("chart-under-finger")
        val label = compose.onNodeWithTag("below-chart-label")
        val initialTop = label.getUnclippedBoundsInRoot().top.value

        chart.performTouchInput {
            swipeUp(startY = centerY, endY = centerY - 300f, durationMillis = 250)
        }
        compose.waitForIdle()

        val afterTop = label.getUnclippedBoundsInRoot().top.value
        assertTrue(
            "Vertical drag on chart canvas must scroll container (before=$initialTop, after=$afterTop)",
            afterTop < initialTop - 50f,
        )
        compose.onNodeWithText("bar-jan").assertDoesNotExist()
        compose.onNodeWithText("bar-feb").assertDoesNotExist()
    }

    @Test
    fun nestedBothScrollInsideScrollContainerStillScrollsOuterPage() {
        val events = mutableListOf<Pair<String, EventInput>>()
        val core = recordingCore(events)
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
        add(2u, 3u, NodeKind.SCROLL)
        add(3u, 4u, NodeKind.TEXT)
        emit(UiOperation.SetText, SetText.createSetText(b, 4u, b.createString("Nested wide row")))
        add(2u, 5u, NodeKind.TEXT)
        emit(UiOperation.SetText, SetText.createSetText(b, 5u, b.createString("Below nested scroll")))
        add(2u, 6u, NodeKind.STACK)
        val body = FrameMessage.createFrameMessage(b, 0uL, FrameMessage.createMessagesVector(b, rows.toIntArray()))
        Frame.finishFrameBuffer(b, Frame.createFrame(b, 1u, 0u, 0uL, FrameKind.FrameMessage, body))

        val store = NodeStore({ _, _ -> Cancel {} })
        assertTrue(store.receive(b.sizedByteArray()))
        val theme = EweTheme.fromManifest(
            """
            {
              "nested": { "height": ["220", "220"], "fill-width": ["true", "true"] },
              "wide": { "width": ["700", "700"], "height": ["200", "200"] },
              "spacer": { "height": ["1200", "1200"], "fill-width": ["true", "true"] }
            }
            """.trimIndent(),
        )
        store.record(3u)!!.apply {
            props[PropId.ID] = Property.Text("nested-both-scroll")
            props[PropId.UTILITY_CLASSES] = Property.Text("scrollbar-both nested")
        }
        store.record(4u)!!.apply {
            props[PropId.ID] = Property.Text("nested-wide-row")
            props[PropId.UTILITY_CLASSES] = Property.Text("wide")
        }
        store.record(5u)!!.props[PropId.ID] = Property.Text("below-nested-label")
        store.record(6u)!!.props[PropId.UTILITY_CLASSES] = Property.Text("spacer")

        val bridge = EventBridge(store, core, CoroutineScope(Dispatchers.Main.immediate + SupervisorJob()))
        compose.setContent { EweScreen(store = store, bridge = bridge, theme = theme) }

        val nested = compose.onNodeWithTag("nested-both-scroll")
        val below = compose.onNodeWithTag("below-nested-label")
        val initialTop = below.getUnclippedBoundsInRoot().top.value

        nested.performTouchInput {
            swipeUp(startY = centerY, endY = centerY - 260f, durationMillis = 250)
        }
        compose.waitForIdle()

        val afterTop = below.getUnclippedBoundsInRoot().top.value
        assertTrue(
            "Vertical drag on nested scrollbar-both child must scroll outer container (before=$initialTop, after=$afterTop)",
            afterTop < initialTop - 50f,
        )
    }

    private fun recordingCore(events: MutableList<Pair<String, EventInput>>): ActionCore = object : ActionCore {
        override fun hello(): ByteArray = byteArrayOf()
        override fun applyCapsFrame(frame: ByteArray) = Unit
        override suspend fun trigger(reference: String, event: EventInput): ByteArray? {
            events += reference to event
            return null
        }
    }
}
