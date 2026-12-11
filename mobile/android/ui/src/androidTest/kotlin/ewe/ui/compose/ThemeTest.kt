package ewe.ui.compose

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import androidx.test.platform.app.InstrumentationRegistry

class ThemeTest {
    @Test
    fun readsThemeAssetsAndReportsMissingOrInvalidContent() {
        val assets = InstrumentationRegistry.getInstrumentation().context.assets
        val theme = EweTheme.fromAsset(assets, "theme-valid.json")
        assertEquals(mapOf("padding" to "8px"), theme.values("p-sm", false))
        assertTrue(runCatching { EweTheme.fromAsset(assets, "theme-missing.json") }.isFailure)
        assertTrue(runCatching { EweTheme.fromAsset(assets, "theme-invalid.json") }.isFailure)
    }

    @Test
    fun platformOverrideAndDarkAppearanceUseTheSharedManifest() {
        val theme = EweTheme.fromManifest("""{"text-primary":{"color":["#123456","#abcdef"]},
            "p-md":{"padding":["16px","16px"]},"p-sm":{"padding":["8px","8px"]},
            "p-relative":{"padding":["20%","20%"]}}""")
        val classes = "android-p-sm p-md text-primary ios-p-lg android-p-relative web-only"
        assertEquals(mapOf("color" to "#123456", "padding" to "8px"), theme.values(classes, false))
        assertEquals(mapOf("color" to "#abcdef", "padding" to "8px"), theme.values(classes, true))
    }
}
