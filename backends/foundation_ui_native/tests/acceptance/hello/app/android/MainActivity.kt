package ewe.fixture.framehost

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import ewe.fixture.framehost.hello.createHelloCore
import ewe.fixture.framehost.hello.initialHelloFrame
import ewe.ui.android.AndroidResourceSource
import ewe.ui.compose.EweTheme
import ewe.ui.compose.LocalEweScreen
import ewe.ui.compose.RemoteEweScreen
import io.github.ewe_studios.ewe.core.NativePlatform
import okhttp3.HttpUrl.Companion.toHttpUrl

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val endpoint = intent.getStringExtra("server")?.toHttpUrl()
        val theme = EweTheme.fromManifest(assets.open("theme.json").bufferedReader().use { it.readText() })
        if (endpoint == null) {
            System.setProperty("uniffi.component.foundation_ui_native.libraryOverride", "hello_android_app")
        }
        setContent {
            MaterialTheme {
                if (endpoint == null) {
                    LocalEweScreen(
                        createCore = {
                            createHelloCore(NativePlatform.ANDROID).also { core ->
                                core.installResources(AndroidResourceSource(assets))
                            }
                        },
                        initialFrame = ::initialHelloFrame,
                        theme = theme,
                    )
                } else {
                    RemoteEweScreen(endpoint, "initial", modifier = Modifier.fillMaxSize(), theme = theme)
                }
            }
        }
    }
}
