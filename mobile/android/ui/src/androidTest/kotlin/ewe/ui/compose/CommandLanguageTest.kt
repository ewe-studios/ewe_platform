package ewe.ui.compose

import android.accessibilityservice.AccessibilityServiceInfo
import android.text.Spanned
import android.view.View
import android.text.style.LocaleSpan
import android.view.accessibility.AccessibilityNodeInfo
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.test.*
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.test.platform.app.InstrumentationRegistry
import ewe.ui.EventId
import ewe.ui.NodeKind
import ewe.ui.PropId
import ewe.ui.runtime.*
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

class CommandLanguageTest {
    @get:Rule val compose = createComposeRule()

    private val store = NodeStore(GapTimer { _, _ -> Cancel {} })
    private val command = requireNotNull(store.record(1u))
    private val calls = mutableListOf<String>()

    private fun mount(language: String?, text: String, label: String) {
        command.kind = NodeKind.BUTTON
        command.props[PropId.ID] = Property.Text("file-command")
        command.actions[EventId.TAP] = "host:open_file"
        update(language, text, label)
        val core = object : ActionCore {
            override fun hello() = byteArrayOf()
            override fun applyCapsFrame(frame: ByteArray) = Unit
            override suspend fun trigger(reference: String, event: EventInput): ByteArray? {
                calls += reference
                return null
            }
        }
        compose.setContent {
            val scope = rememberCoroutineScope()
            EweScreen(store, remember { EventBridge(store, core, scope) })
        }
    }

    private fun update(language: String?, text: String, label: String) {
        if (language == null) command.props.remove(PropId.LANG)
        else command.props[PropId.LANG] = Property.Text(language)
        command.props[PropId.A11Y_LABEL] = Property.Text(label)
        command.text = text
    }

    // Inspect the same text and language that Android sends to an accessibility service.
    private fun AccessibilityNodeInfo.hasLanguage(text: String, language: String): Boolean {
        val value = this.text as? Spanned
        if (value?.toString() == text && value.getSpans(0, text.length, LocaleSpan::class.java).any {
                it.locale?.language == language && value.getSpanStart(it) == 0 && value.getSpanEnd(it) == text.length
            }) return true
        return (0 until childCount).any { getChild(it)?.hasLanguage(text, language) == true }
    }

    private fun AccessibilityNodeInfo.commandNode(): AccessibilityNodeInfo? {
        if (viewIdResourceName == "file-command") return this
        return (0 until childCount).firstNotNullOfOrNull { getChild(it)?.commandNode() }
    }

    @Test
    fun onlyTheAccessibilityFocusedCommandRequestsSpeechWhenItsNameChanges() {
        val automation = InstrumentationRegistry.getInstrumentation().uiAutomation
        val original = automation.serviceInfo
        try {
            automation.serviceInfo = automation.serviceInfo.apply {
                flags = flags or AccessibilityServiceInfo.FLAG_REQUEST_TOUCH_EXPLORATION_MODE
            }
            mount("en", "File", "File")
            compose.onNodeWithText("File").assertIsDisplayed()
            fun current() = automation.rootInActiveWindow?.commandNode()
            compose.waitUntil("Android exposes the command") { current() != null }
            compose.runOnIdle { update("fr", "Fichier", "Fichier") }
            compose.waitUntil("The unfocused command has a French name") {
                current()?.hasLanguage("Fichier", "fr") == true
            }
            assertEquals(View.ACCESSIBILITY_LIVE_REGION_NONE, current()?.liveRegion)
            assertTrue(requireNotNull(current()).performAction(AccessibilityNodeInfo.ACTION_ACCESSIBILITY_FOCUS))
            compose.waitUntil("The screen reader focuses the command") { current()?.isAccessibilityFocused == true }
            compose.runOnIdle { update("en", "File", "File") }
            compose.waitUntil("The focused command requests speech for its changed name") {
                current()?.let {
                    it.isAccessibilityFocused && it.hasLanguage("File", "en") &&
                        it.liveRegion == View.ACCESSIBILITY_LIVE_REGION_POLITE
                } == true
            }
            compose.runOnIdle { update("fr", "File", "File") }
            compose.waitUntil("A language change with the same name does not request speech") {
                current()?.let {
                    it.isAccessibilityFocused && it.hasLanguage("File", "fr") &&
                        it.liveRegion == View.ACCESSIBILITY_LIVE_REGION_NONE
                } == true
            }
        } finally {
            automation.serviceInfo = original
        }
    }

    @Test
    fun spokenTextFollowsTheCommandLanguageAndRetainsItsAction() {
        val automation = InstrumentationRegistry.getInstrumentation().uiAutomation
        mount("en", "File", "File")
        compose.onNodeWithText("File").assertIsDisplayed()
        compose.runOnIdle { update("fr", "Fichier", "Fichier") }
        val button = compose.onNodeWithText("Fichier").assertIsDisplayed()
        compose.waitUntil("The accessibility text Fichier must carry the French language") {
            automation.rootInActiveWindow?.hasLanguage("Fichier", "fr") == true
        }
        button.performTouchInput { click() }
        compose.runOnIdle {
            assertEquals(listOf("host:open_file"), calls)
            update("en", "File", "File")
        }
        compose.waitUntil("The command must restore its English language") {
            automation.rootInActiveWindow?.hasLanguage("File", "en") == true
        }
    }

    @Test
    fun differentAccessibleNamesAndUnmarkedCommandsKeepTheirDescriptions() {
        mount("fr", "Fichier", "Ouvrir le fichier")
        compose.onNodeWithContentDescription("Ouvrir le fichier").assertIsDisplayed()
        compose.runOnIdle { update(null, "File", "File") }
        compose.onNodeWithContentDescription("File").assertIsDisplayed()
    }
}
