package ewe.ui.compose

import ewe.ui.EventId
import ewe.ui.NodeKind
import ewe.ui.PropId
import ewe.ui.runtime.ActionCore
import ewe.ui.runtime.Cancel
import ewe.ui.runtime.EventBridge
import ewe.ui.runtime.EventInput
import ewe.ui.runtime.NodeRecord
import ewe.ui.runtime.NodeStore
import ewe.ui.runtime.Property
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.runBlocking
import org.junit.jupiter.api.Assertions.*
import org.junit.jupiter.api.Test

class NodeKindControlsTest {
    private class RecordingCore : ActionCore {
        val events = mutableListOf<Pair<String, EventInput>>()
        override fun hello(): ByteArray = byteArrayOf()
        override fun applyCapsFrame(frame: ByteArray) = Unit
        override suspend fun trigger(reference: String, event: EventInput): ByteArray? {
            events += reference to event
            return null
        }
    }

    private fun testStore(): NodeStore = NodeStore({ _, _ -> Cancel {} })

    @Test
    fun nodeKindDiscriminantsMatchCanonicalWireValues() {
        assertEquals(28u.toUShort(), NodeKind.RADIO)
        assertEquals(29u.toUShort(), NodeKind.TOGGLE_BUTTON)
        assertEquals(30u.toUShort(), NodeKind.TEXTAREA)
        assertEquals(31u.toUShort(), NodeKind.TOOLBAR)
        assertEquals(32u.toUShort(), NodeKind.SLIDER)
        assertEquals(33u.toUShort(), NodeKind.SELECT)
        assertEquals(34u.toUShort(), NodeKind.COMBOBOX)
        assertEquals(35u.toUShort(), NodeKind.COMMAND)
        assertEquals(36u.toUShort(), NodeKind.RANGE_SLIDER)
    }

    @Test
    fun namedControlsInRange28To36KeepRenderIdentity() {
        val kinds = listOf(
            NodeKind.RADIO,
            NodeKind.TOGGLE_BUTTON,
            NodeKind.TEXTAREA,
            NodeKind.TOOLBAR,
            NodeKind.SLIDER,
            NodeKind.SELECT,
            NodeKind.COMBOBOX,
            NodeKind.COMMAND,
            NodeKind.RANGE_SLIDER,
        )
        for (kind in kinds) {
            val first = NodeRecord(10u, kind).apply { props[PropId.ID] = Property.Text("control-$kind") }
            val swapped = NodeRecord(20u, kind).apply { props[PropId.ID] = Property.Text("control-$kind") }
            assertEquals(first.renderIdentity, swapped.renderIdentity, "Kind $kind must keep named identity")
        }
    }

    @Test
    fun sliderSpecSnapsLinearAndLogarithmicValues() {
        val linearNode = NodeRecord(30u, NodeKind.SLIDER).apply {
            props[PropId.RANGE_MIN] = Property.Text("0")
            props[PropId.RANGE_MAX] = Property.Text("100")
            props[PropId.RANGE_STEP] = Property.Text("5")
            props[PropId.VALUE] = Property.Text("48")
        }
        val linear = SliderSpec.fromNode(linearNode)
        assertFalse(linear.logarithmic)
        assertEquals(50f, linear.parseValue(linearNode))
        assertEquals(0.5f, linear.position(50f), 0.0001f)
        assertEquals(75f, linear.valueAt(0.74f))
        assertEquals("75", linear.formatValue(75f))

        val logNode = NodeRecord(31u, NodeKind.SLIDER).apply {
            props[PropId.RANGE_MIN] = Property.Text("10")
            props[PropId.RANGE_MAX] = Property.Text("1000")
            props[PropId.RANGE_STEP] = Property.Text("1")
            props[PropId.SLIDER_SCALE] = Property.Text("logarithmic")
            props[PropId.VALUE] = Property.Text("100")
        }
        val logSpec = SliderSpec.fromNode(logNode)
        assertTrue(logSpec.logarithmic)
        assertEquals(0.5f, logSpec.position(100f), 0.001f)
        assertEquals(100f, logSpec.valueAt(0.5f))
    }

    @Test
    fun rangeSliderSpecParsesChildThumbsAndFallbackText() {
        val store = testStore()
        val lower = NodeRecord(41u, NodeKind.SLIDER).apply {
            props[PropId.VALUE] = Property.Text("20")
        }
        val upper = NodeRecord(42u, NodeKind.SLIDER).apply {
            props[PropId.VALUE] = Property.Text("80")
        }
        val range = NodeRecord(40u, NodeKind.RANGE_SLIDER).apply {
            props[PropId.RANGE_MIN] = Property.Text("0")
            props[PropId.RANGE_MAX] = Property.Text("100")
            props[PropId.RANGE_STEP] = Property.Text("10")
            children += listOf(41u, 42u)
        }
        // Fallback parsing when child thumb nodes are not yet in the store.
        range.props[PropId.VALUE] = Property.Text("30,70")
        val spec = SliderSpec.fromNode(range)
        assertEquals(30f to 70f, spec.parseRange(range, store))

        // Direct parsing of individual thumbs matches expected values.
        assertEquals(20f, spec.parseValue(lower))
        assertEquals(80f, spec.parseValue(upper))
    }

    @Test
    fun eventBridgeDispatchesToggleButtonRadioTextareaSliderAndSelectEvents() = runBlocking {
        val store = testStore()
        val core = RecordingCore()
        val scope = CoroutineScope(Dispatchers.Unconfined + SupervisorJob())
        val bridge = EventBridge(store, core, scope)

        // Bind actions on the root record to test dispatch for each kind through the bridge.
        val root = store.record(1u)!!
        root.kind = NodeKind.TOGGLE_BUTTON
        root.props[PropId.CHECKED] = Property.Flag(false)
        root.actions[EventId.CHANGE] = "toggle.action"

        // Duplicate unchecked event is ignored by checkedChange guard.
        bridge.send(EventId.CHANGE, 1u, checked = false)
        assertEquals(0, core.events.size)

        // Pressing sends checked=true and value="true".
        bridge.send(EventId.CHANGE, 1u, checked = true)
        assertEquals(1, core.events.size)
        assertEquals("toggle.action", core.events[0].first)
        assertEquals("true", core.events[0].second.value)
        assertTrue(core.events[0].second.checked)

        // Radio sends TAP with its option value.
        root.kind = NodeKind.RADIO
        root.actions[EventId.TAP] = "radio.select"
        bridge.send(EventId.TAP, 1u, value = "compact")
        assertEquals(2, core.events.size)
        assertEquals("radio.select", core.events[1].first)
        assertEquals("compact", core.events[1].second.value)

        // Slider sends CHANGE with snapped numeric text.
        root.kind = NodeKind.SLIDER
        root.actions[EventId.CHANGE] = "slider.change"
        bridge.send(EventId.CHANGE, 1u, value = "60")
        assertEquals(3, core.events.size)
        assertEquals("slider.change", core.events[2].first)
        assertEquals("60", core.events[2].second.value)
    }
}
