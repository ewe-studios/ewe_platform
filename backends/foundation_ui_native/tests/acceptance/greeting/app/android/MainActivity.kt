package ewe.fixture.greetinghost

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.ui.Modifier
import ewe.fixture.greetinghost.greeting.createGreetingCore
import ewe.fixture.greetinghost.greeting.initialGreetingFrame
import ewe.ui.android.AndroidResourceSource
import ewe.ui.compose.EweTheme
import ewe.ui.compose.LocalEweScreen
import ewe.ui.compose.RemoteEweScreen
import io.github.ewe_studios.ewe.core.NativeCore
import io.github.ewe_studios.ewe.core.NativePlatform
import okhttp3.HttpUrl.Companion.toHttpUrlOrNull

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val endpoint = intent.getStringExtra("server")?.toHttpUrlOrNull()
        val actions = intent.getStringExtra("actions").orEmpty()
            .split(",").filter(String::isNotBlank)
        val theme = EweTheme.fromAsset(assets, "theme.json")
        if (endpoint == null) {
            System.setProperty(
                "uniffi.component.foundation_ui_native.libraryOverride", "greeting_android_app")
        }
        setContent {
            MaterialTheme {
                when {
                    endpoint == null -> LocalEweScreen(
                        createCore = {
                            createGreetingCore(NativePlatform.ANDROID).also { core ->
                                core.installResources(AndroidResourceSource(assets))
                            }
                        },
                        initialFrame = ::initialGreetingFrame,
                        theme = theme,
                    )
                    actions.isEmpty() -> Text(
                        "The greeting host needs the greeting form action.",
                        modifier = Modifier.safeDrawingPadding(),
                    )
                    else -> RemoteEweScreen(
                        endpoint,
                        "/",
                        { transport ->
                            NativeCore.remote(NativePlatform.ANDROID, actions, transport).also { core ->
                                core.installResources(AndroidResourceSource(assets))
                            }
                        },
                        modifier = Modifier.fillMaxSize().safeDrawingPadding(),
                        theme = theme,
                    )
                }
            }
        }
    }
}
