package ewe.ui.compose

import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import ewe.ui.NodeKind
import ewe.ui.PropId
import ewe.ui.runtime.NodeRecord
import ewe.ui.compose.behaviours.BehaviourRegistry
import ewe.ui.runtime.Property
import org.junit.jupiter.api.Assertions.*
import org.junit.jupiter.api.Test

class PropMappingTest {
    @Test
    fun onlyTheLastMountedCommandCanRestoreFocusAfterALanguageChange() {
        val focus = CommandFocus()
        assertFalse(focus.changed("file", "fr"))
        focus.remember("file", "en")
        assertFalse(focus.changed("file", "en"))
        assertFalse(focus.changed("other", "fr"))
        assertTrue(focus.changed("file", "fr"))
        assertFalse(focus.changed("file", "fr"))
        focus.remember("other", "fr")
        assertFalse(focus.changed("file", "ja"))
        focus.forget("other")
        assertFalse(focus.changed("other", "ja"))
        focus.remember("file", "en")
        focus.remember(null, null)
        assertFalse(focus.changed("file", "fr"))
    }

    @Test
    fun localizedCommandRetainsIdentityAndInheritsMissingDirection() {
        val first = NodeRecord(4u, NodeKind.BUTTON)
        val next = NodeRecord(7u, NodeKind.BUTTON)
        first.props[PropId.ID] = Property.Text("file-command")
        assertNotEquals(first.renderIdentity, next.renderIdentity)
        next.props[PropId.ID] = Property.Text("file-command")
        next.props[PropId.A11Y_LABEL] = Property.Text("Fichier")
        assertEquals(first.renderIdentity, next.renderIdentity)
        assertNull(next.renderDirection)
        next.props[PropId.DIR] = Property.Text("rtl")
        assertEquals(LayoutDirection.Rtl, next.renderDirection)
        next.props[PropId.DIR] = Property.Text("ltr")
        assertEquals(LayoutDirection.Ltr, next.renderDirection)
        next.props[PropId.DIR] = Property.Text("auto")
        assertNull(next.renderDirection)
    }

    // WHY: A named Checkbox must keep its identity as its selected files change.
    // WHAT: Map mixed, checked, and clear states to the native control.
    @Test
    fun namedCheckboxKeepsItsIdentityAcrossMixedStateChanges() {
        val mixed = NodeRecord(4u, NodeKind.CHECKBOX)
        val next = NodeRecord(7u, NodeKind.CHECKBOX)
        mixed.props[PropId.ID] = Property.Text("all-files")
        mixed.props[PropId.CHECKED] = Property.Flag(true)
        mixed.props[PropId.INDETERMINATE] = Property.Flag(true)
        next.props[PropId.ID] = Property.Text("all-files")
        next.props[PropId.CHECKED] = Property.Flag(true)

        assertEquals(mixed.renderIdentity, next.renderIdentity)
        assertEquals(ToggleableState.Indeterminate, mixed.checkboxState)
        assertEquals(ToggleableState.On, next.checkboxState)
        next.props[PropId.CHECKED] = Property.Flag(false)
        assertEquals(ToggleableState.Off, next.checkboxState)
    }

    @Test
    fun lengthMapsUnitsAndRejectsInvalidNumbers() {
        assertEquals(8.dp, lengthToDp(Property.Length(8f, 0u)))
        assertNull(lengthToDp(Property.Length(Float.NaN, 0u)))
        assertEquals(.25f, fractionOf(Property.Length(25f, 1u)))
        assertEquals(1f, fractionOf(Property.Length(200f, 1u)))
        assertNull(fractionOf(Property.Length(1f, 2u)))
    }

    @Test
    fun standardBehavioursReachCompose() {
        val registry = BehaviourRegistry.standard
        assertFalse(registry["SCROLL_LOCK"]!!.scrollEnabled)
        assertTrue(registry["DIALOG"]!!.dialog)
        assertTrue(registry["DISMISS"]!!.dismiss)
        assertTrue(registry["TRANSITION"]!!.transition)
        assertFalse(registry.supports("absent"))
    }
}
