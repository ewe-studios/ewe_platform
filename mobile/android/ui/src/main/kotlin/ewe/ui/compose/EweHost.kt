package ewe.ui.compose

import android.content.pm.ApplicationInfo
import android.util.Base64
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex
import ewe.ui.android.CoreBinding
import ewe.ui.android.HttpActionConnection
import ewe.ui.android.MainGapTimer
import ewe.ui.android.OkHttpChannelFactory
import ewe.ui.android.OkHttpRpcClient
import ewe.ui.android.SocketActionConnection
import ewe.ui.android.SystemCommandHost
import ewe.ui.compose.behaviours.BehaviourRegistry
import ewe.ui.runtime.*
import io.github.ewe_studios.ewe.core.ConnectSender
import io.github.ewe_studios.ewe.core.HostTransport
import io.github.ewe_studios.ewe.core.NativeCore
import io.github.ewe_studios.ewe.core.NativeHttpClient
import io.github.ewe_studios.ewe.core.NativePlatform
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.*
import okhttp3.HttpUrl
import okhttp3.OkHttpClient

/** Selects the sender for server actions. */
sealed interface ActionTransport {
    data object Http : ActionTransport
    data class Connect(val base: HttpUrl) : ActionTransport
    data class WebSocket(val path: String) : ActionTransport
}

internal data class NonModalOverlayEntry(
    val anchorOffset: IntOffset,
    val content: @Composable () -> Unit,
)

internal class NonModalOverlayHost {
    val entries = mutableStateMapOf<UInt, NonModalOverlayEntry>()
}

internal val LocalNonModalOverlayHost = staticCompositionLocalOf<NonModalOverlayHost?> { null }

@Composable
private fun NonModalOverlayLayer(overlayHost: NonModalOverlayHost) {
    for ((overlayId, entry) in overlayHost.entries) {
        key(overlayId) {
            Box(
                Modifier
                    .offset { entry.anchorOffset }
                    .zIndex(10f),
            ) {
                entry.content()
            }
        }
    }
}

/** Build the default Android reconnect policy, enabling the dev strip in debuggable builds. */
@Composable
private fun rememberDefaultReconnectConfig(explicit: ReconnectConfig?): ReconnectConfig {
    val context = LocalContext.current
    return remember(context, explicit) {
        explicit ?: ReconnectConfig(
            showReconnectingStrip = (context.applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE) != 0,
        )
    }
}

/** Render a server screen. The factory creates a core for this screen's action connection. */
@Composable
fun RemoteEweScreen(
    endpoint: HttpUrl,
    initialPath: String,
    createCore: (HostTransport) -> NativeCore,
    modifier: Modifier = Modifier,
    actionPath: String = "action",
    theme: EweTheme = EweTheme(),
    transport: ActionTransport = ActionTransport.Http,
    connections: ConnectionManager? = null,
    viewDataAction: String? = null,
    reconnectConfig: ReconnectConfig? = null,
    onAttached: (NativeCore, NodeStore) -> Unit = { _, _ -> },
    onViewReady: (EventBridge) -> Unit = {},
    content: (@Composable (NodeStore, EventBridge, @Composable (UInt, Modifier) -> Unit) -> Unit)? = null,
) {
    val resolvedReconnect = rememberDefaultReconnectConfig(reconnectConfig)
    EweHost(
        listOf(endpoint, initialPath, actionPath, transport, connections ?: "", resolvedReconnect),
        "Connecting…",
        modifier,
        theme,
        resolvedReconnect,
        content,
    ) { host ->
        val client = OkHttpClient.Builder()
            .pingInterval(resolvedReconnect.pingIntervalMs, TimeUnit.MILLISECONDS)
            .readTimeout(resolvedReconnect.idleTimeoutMs, TimeUnit.MILLISECONDS)
            .build()
        host.onClose {
            client.dispatcher.cancelAll()
            client.connectionPool.evictAll()
            client.dispatcher.executorService.shutdown()
        }
        val connection = HttpActionConnection(client, endpoint, actionPath)
        val factory = OkHttpChannelFactory(client, endpoint, reconnectConfig = resolvedReconnect)
        val manager = connections ?: factory.connectionManager().also { host.onClose(it::close) }
        val socket = (transport as? ActionTransport.WebSocket)?.let { socketTransport ->
            SocketActionConnection(
                manager,
                socketTransport.path,
                { host.apply(it, "action reply") },
                {},
                handshakeTimeoutMillis = resolvedReconnect.handshakeTimeoutMs,
                actionTimeoutMillis = resolvedReconnect.actionTimeoutMs,
                onRecovered = { host.markConnected() },
            ).also {
                host.onClose(it::close)
                host.awaitActionConnection = it::awaitReady
            }
        }
        if (socket != null) {
            host.usesManagedTransport = true
            host.retryManagedTransport = { manager.retryAll() }
            manager.onDisconnected = { host.handleManagedDisconnect() }
            manager.onRecovered = { host.markConnected() }
            host.onClose {
                manager.onDisconnected = null
                manager.onRecovered = null
            }
        } else if (connections != null) {
            host.retryManagedTransport = { connections.retryAll() }
        }
        val sender = if (transport !is ActionTransport.Connect) socket ?: connection else {
            val network = NativeHttpClient(OkHttpRpcClient(client))
            host.onClose(network::close)
            val rpc = ConnectSender(network, transport.base.toString(), NativePlatform.ANDROID, host.store.maxFrameBytes.toUInt(), 16_384u)
            host.onClose(rpc::close)
            object : HostTransport {
                override suspend fun send(request: ByteArray): ByteArray? = rpc.exchange(request)
            }
        }
        val core = createCore(sender)
        val binding = host.attach(core, factory, manager, viewDataAction, webSocketClient = client)
        onAttached(core, host.store)
        val hello = socket?.let { binding.helloFor(it.requestTag) } ?: binding.hello()
        connection.configure(hello)
        if (socket == null) {
            host.probeConnection = {
                val caps = requireNotNull(sender.send(hello)) { "Missing server capabilities" }
                host.apply(caps, "capabilities")
            }
        }
        host.apply(requireNotNull(sender.send(hello)) { "Missing server capabilities" }, "capabilities")
        host.loadView(onInstalled = { onViewReady(checkNotNull(host.bridge)) }) {
            connection.initial(initialPath)
        }
    }
}

/** Load a complete native view and attach the declared streams without an action connection. */
@Composable
fun RemoteEweScreen(
    endpoint: HttpUrl,
    initialPath: String,
    modifier: Modifier = Modifier,
    theme: EweTheme = EweTheme(),
    reconnectConfig: ReconnectConfig? = null,
) {
    val resolvedReconnect = rememberDefaultReconnectConfig(reconnectConfig)
    EweHost(listOf(endpoint, initialPath, resolvedReconnect), "Connecting…", modifier, theme, resolvedReconnect) { host ->
        val hello = SubscriptionFrames.hello(0u)
        val header = Base64.encodeToString(hello, Base64.URL_SAFE or Base64.NO_PADDING or Base64.NO_WRAP)
        val client = OkHttpClient.Builder()
            .pingInterval(resolvedReconnect.pingIntervalMs, TimeUnit.MILLISECONDS)
            .readTimeout(resolvedReconnect.idleTimeoutMs, TimeUnit.MILLISECONDS)
            .addInterceptor { chain ->
                val request = chain.request().newBuilder().header("X-Ewe-Hello", header).build()
                chain.proceed(request)
            }.build()
        host.onClose {
            client.dispatcher.cancelAll()
            client.connectionPool.evictAll()
            client.dispatcher.executorService.shutdown()
        }
        val initial = HttpActionConnection(client, endpoint, maxFrameBytes = host.store.maxFrameBytes)
        initial.configure(hello)
        host.probeConnection = { initial.initial(initialPath) }
        host.attachReadOnly(OkHttpChannelFactory(client, endpoint, reconnectConfig = resolvedReconnect))
        host.loadView(onInstalled = {}) { initial.initial(initialPath) }
    }
}

/** Render a local screen. The factory transfers ownership of the new core to this host. */
@Composable
fun LocalEweScreen(
    createCore: () -> NativeCore,
    initialFrame: suspend (NativeCore) -> ByteArray,
    modifier: Modifier = Modifier,
    theme: EweTheme = EweTheme(),
    viewDataAction: String? = null,
    onAttached: (NativeCore, NodeStore) -> Unit = { _, _ -> },
    onViewReady: (EventBridge) -> Unit = {},
    content: (@Composable (NodeStore, EventBridge, @Composable (UInt, Modifier) -> Unit) -> Unit)? = null,
) {
    EweHost(emptyList(), "Loading…", modifier, theme, ReconnectConfig(showReconnectingStrip = false), content) { host ->
        val core = createCore()
        host.attach(core, null, viewDataAction = viewDataAction)
        onAttached(core, host.store)
        host.applyInitial(initialFrame(core))
        onViewReady(checkNotNull(host.bridge))
    }
}

/** Display a startup message and an optional recovery action. */
@Composable
fun EweStartupView(
    message: String,
    modifier: Modifier = Modifier,
    actionLabel: String = "Retry",
    onAction: (() -> Unit)? = null,
) {
    Surface(modifier.fillMaxSize()) {
        Column(
            Modifier.fillMaxSize().padding(24.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(12.dp, Alignment.CenterVertically),
        ) {
            if (onAction == null) CircularProgressIndicator()
            Text(message)
            if (onAction != null) TextButton(onClick = onAction) { Text(actionLabel) }
        }
    }
}

/** Slim top strip shown only in dev/debug mode while automatic reconnection runs. */
@Composable
internal fun EweReconnectingStrip(modifier: Modifier = Modifier) {
    val dark = LocalDarkTheme.current ?: isSystemInDarkTheme()
    val background = if (dark) Color(0xFFEF4444).copy(alpha = 0.15f) else Color(0xFFFDE8E8)
    val foreground = if (dark) Color(0xFFFCA5A5) else Color(0xFFB91C1C)
    Surface(
        modifier = modifier
            .fillMaxWidth()
            .statusBarsPadding()
            .testTag("ewe-reconnecting-strip"),
        color = background,
    ) {
        Text(
            text = "Attempting reconnection...",
            color = foreground,
            style = MaterialTheme.typography.labelMedium,
            fontWeight = FontWeight.Medium,
            textAlign = TextAlign.Center,
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 12.dp, vertical = 6.dp),
        )
    }
}

/** Last-resort floating modal shown only after all silent reconnect attempts fail. */
@Composable
internal fun EweReconnectModal(
    message: String,
    onRetry: () -> Unit,
) {
    val watermarkColor = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.20f)
    val iconColor = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.80f)
    AlertDialog(
        onDismissRequest = {},
        modifier = Modifier.testTag("ewe-reconnect-modal"),
        icon = {
            Column(
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(2.dp),
            ) {
                Box(
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = "404",
                        style = MaterialTheme.typography.displayLarge,
                        fontWeight = FontWeight.Black,
                        color = watermarkColor,
                    )
                    Canvas(modifier = Modifier.size(26.dp)) {
                        val w = size.width
                        val h = size.height
                        val stroke = Stroke(
                            width = w * 0.09f,
                            cap = StrokeCap.Round,
                            join = StrokeJoin.Round,
                        )
                        val cloud = Path().apply {
                            moveTo(w * 0.25f, h * 0.72f)
                            lineTo(w * 0.76f, h * 0.72f)
                            cubicTo(w * 0.90f, h * 0.72f, w * 0.94f, h * 0.56f, w * 0.84f, h * 0.47f)
                            cubicTo(w * 0.83f, h * 0.30f, w * 0.65f, h * 0.22f, w * 0.52f, h * 0.30f)
                            cubicTo(w * 0.44f, h * 0.22f, w * 0.26f, h * 0.28f, w * 0.25f, h * 0.44f)
                            cubicTo(w * 0.12f, h * 0.47f, w * 0.12f, h * 0.72f, w * 0.25f, h * 0.72f)
                        }
                        drawPath(cloud, color = iconColor, style = stroke)
                        drawLine(
                            color = iconColor,
                            start = Offset(w * 0.18f, h * 0.18f),
                            end = Offset(w * 0.82f, h * 0.82f),
                            strokeWidth = w * 0.095f,
                            cap = StrokeCap.Round,
                        )
                    }
                }
            }
        },
        text = {
            Text(
                text = message,
                style = MaterialTheme.typography.bodyMedium,
                textAlign = TextAlign.Center,
                modifier = Modifier.fillMaxWidth(),
            )
        },
        confirmButton = {
            Box(
                modifier = Modifier.fillMaxWidth(),
                contentAlignment = Alignment.Center,
            ) {
                Button(
                    onClick = onRetry,
                    modifier = Modifier.testTag("ewe-reconnect-retry"),
                ) {
                    Text("Retry")
                }
            }
        },
    )
}

@Composable
private fun EweHost(
    config: List<Any>,
    loading: String,
    modifier: Modifier,
    theme: EweTheme,
    reconnectConfig: ReconnectConfig,
    content: (@Composable (NodeStore, EventBridge, @Composable (UInt, Modifier) -> Unit) -> Unit)? = null,
    start: suspend (ScreenHost) -> Unit,
) {
    val view = LocalView.current
    val registry = remember { BehaviourRegistry.standard }
    val setup by rememberUpdatedState(start)
    var current by remember { mutableStateOf<ScreenHost?>(null) }
    DisposableEffect(view, config) {
        val store = NodeStore(
            MainGapTimer(), commands = SystemCommandHost(view), supportsBehaviour = registry::supports,
        )
        val host = ScreenHost(store, loading, reconnectConfig)
        current = host
        host.start(setup)
        onDispose { host.close() }
    }
    val host = current
    val bridge = host?.bridge
    val reconnectState = host?.reconnectState ?: ReconnectState.Connected
    val overlayHost = remember { NonModalOverlayHost() }
    val scrollPositionStore = remember(host) { ScrollPositionStore() }
    CompositionLocalProvider(
        LocalNonModalOverlayHost provides overlayHost,
        LocalScrollPositionStore provides scrollPositionStore,
    ) {
        Box(modifier.fillMaxSize()) {
            if (host == null || bridge == null || !host.ready) {
                EweStartupView(loading, Modifier.fillMaxSize())
            } else {
                Surface(Modifier.fillMaxSize()) {
                    if (content != null) {
                        content(host.store, bridge) { rootId, nodeModifier ->
                            EweScreen(
                                host.store,
                                bridge,
                                modifier = nodeModifier,
                                behaviours = registry,
                                theme = theme,
                                graphics = host.graphics,
                                rootId = rootId,
                            )
                        }
                    } else {
                        EweBackHandler(host.store, bridge)
                        EweScreen(host.store, bridge, behaviours = registry, theme = theme, graphics = host.graphics)
                    }
                }
            }
            NonModalOverlayLayer(overlayHost)
            if (reconnectConfig.showReconnectingStrip && reconnectState is ReconnectState.Reconnecting) {
                EweReconnectingStrip(Modifier.align(Alignment.TopCenter))
            }
            if (reconnectState is ReconnectState.Exhausted && host != null) {
                EweReconnectModal(
                    message = reconnectState.message,
                    onRetry = { host.manualRetry() },
                )
            }
        }
    }
}

private class ScreenHost(
    val store: NodeStore,
    private val loading: String,
    reconnectConfig: ReconnectConfig,
) : AutoCloseable {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val cleanup = mutableListOf<() -> Unit>(store::close)
    private val reconnect = ReconnectController(reconnectConfig)
    private var setupBlock: (suspend (ScreenHost) -> Unit)? = null
    private var startupJob: Job? = null
    private var probeJob: Job? = null

    var awaitActionConnection: suspend () -> Unit = {}
    var probeConnection: (suspend () -> Unit)? = null
    var usesManagedTransport: Boolean = false
    var retryManagedTransport: (() -> Unit)? = null
    var ready by mutableStateOf(false)
        private set
    var reconnectState by mutableStateOf<ReconnectState>(ReconnectState.Connected)
        private set
    var graphics: (() -> io.github.ewe_studios.ewe.core.NativeGraphics)? = null
        private set
    var bridge by mutableStateOf<EventBridge?>(null)
        private set

    init {
        store.onError = { code, _ ->
            if (ready && !usesManagedTransport && isTransportErrorCode(code)) {
                handleTransportDisconnect()
            }
        }
        store.onTransportRecovered = { markConnected() }
    }

    fun start(setup: suspend (ScreenHost) -> Unit) {
        setupBlock = setup
        launchStartupAttempt()
    }

    private fun launchStartupAttempt() {
        val setup = setupBlock ?: return
        startupJob?.cancel()
        startupJob = scope.launch {
            while (isActive && !ready) {
                try {
                    setup(this@ScreenHost)
                    if (ready) {
                        markConnected()
                        return@launch
                    }
                    return@launch
                } catch (cancel: CancellationException) {
                    throw cancel
                } catch (_: Exception) {
                    resetTransientSetupState()
                    val delayMs = reconnect.recordFailure()
                    reconnectState = reconnect.state
                    if (delayMs == null) {
                        return@launch
                    }
                    delay(delayMs)
                }
            }
        }
    }

    private fun resetTransientSetupState() {
        val previous = cleanup.drop(1)
        while (cleanup.size > 1) cleanup.removeAt(cleanup.lastIndex)
        previous.asReversed().forEach { close ->
            runCatching { close() }
        }
        probeConnection = null
        usesManagedTransport = false
        retryManagedTransport = null
        awaitActionConnection = {}
    }

    fun handleManagedDisconnect() {
        if (!ready) return
        reconnect.recordFailure()
        reconnectState = reconnect.state
    }

    fun handleTransportDisconnect() {
        val delayMs = reconnect.recordFailure()
        reconnectState = reconnect.state
        if (ready && delayMs != null && probeJob?.isActive != true) {
            scheduleBackgroundProbe(delayMs)
        }
    }

    private fun scheduleBackgroundProbe(initialDelayMs: Long) {
        val probe = probeConnection ?: store.recovery?.let { rec -> suspend { rec.retry() } }
        if (probe == null) {
            while (reconnect.recordFailure() != null) { /* exhaust immediately when no probe exists */ }
            reconnectState = reconnect.state
            return
        }
        probeJob?.cancel()
        probeJob = scope.launch {
            var waitMs: Long? = initialDelayMs
            while (isActive && reconnectState != ReconnectState.Connected) {
                val currentWait = waitMs ?: return@launch
                if (currentWait > 0L) delay(currentWait)
                try {
                    probe()
                    markConnected()
                    return@launch
                } catch (cancel: CancellationException) {
                    throw cancel
                } catch (_: Exception) {
                    waitMs = reconnect.recordFailure()
                    reconnectState = reconnect.state
                }
            }
        }
    }

    fun markConnected() {
        probeJob?.cancel()
        probeJob = null
        reconnect.markConnected()
        reconnectState = reconnect.state
    }

    fun manualRetry() {
        reconnect.beginManualRetry()
        reconnectState = reconnect.state
        if (!ready) {
            retryManagedTransport?.invoke()
            launchStartupAttempt()
            return
        }
        val managedRetry = retryManagedTransport
        if (managedRetry != null && usesManagedTransport) {
            managedRetry()
            return
        }
        val probe = probeConnection ?: store.recovery?.let { rec -> suspend { rec.retry() } }
        if (probe == null) {
            while (reconnect.recordFailure() != null) { /* exhaust immediately when no probe exists */ }
            reconnectState = reconnect.state
            return
        }
        probeJob?.cancel()
        probeJob = scope.launch {
            try {
                probe()
                markConnected()
            } catch (cancel: CancellationException) {
                throw cancel
            } catch (_: Exception) {
                val delayMs = reconnect.recordFailure()
                reconnectState = reconnect.state
                if (delayMs != null) {
                    scheduleBackgroundProbe(delayMs)
                }
            }
        }
    }

    fun onClose(clean: () -> Unit) {
        cleanup.add(clean)
    }

    fun attach(
        core: NativeCore,
        channels: ChannelFactory?,
        manager: ConnectionManager? = null,
        viewDataAction: String? = null,
        webSocketClient: OkHttpClient? = null,
    ): CoreBinding {
        val ownedWsClient = if (webSocketClient == null) OkHttpClient() else null
        if (ownedWsClient != null) {
            onClose {
                ownedWsClient.dispatcher.cancelAll()
                ownedWsClient.connectionPool.evictAll()
                ownedWsClient.dispatcher.executorService.shutdown()
            }
        }
        val binding = try {
            core.installWebSockets(ewe.ui.android.AppWebSockets(webSocketClient ?: requireNotNull(ownedWsClient)))
            CoreBinding(core, store, scope)
        } catch (error: Exception) {
            core.close()
            throw error
        }
        if (viewDataAction != null) {
            require(viewDataAction.startsWith("host:"))
            val queue = kotlinx.coroutines.channels.Channel<Pair<UInt, ByteArray>>(kotlinx.coroutines.channels.Channel.BUFFERED)
            store.onData = { id, message ->
                message.msgpack?.let { packet ->
                    val json = (0 until packet.bytesLength).joinToString(",", "[", "]") { packet.bytes(it).toString() }
                    queue.trySend(id to json.toByteArray()).getOrThrow()
                }
            }
            onClose { store.onData = null; queue.close() }
            scope.launch {
                for ((id, json) in queue) {
                    try {
                        val event = EventInput(id, "data", "", false, 0u, byteArrayOf(), json)
                        binding.trigger(viewDataAction, event)?.let { check(store.receive(it, id)) { "Invalid view data reply" } }
                    } catch (cancel: CancellationException) { throw cancel }
                    catch (error: Exception) { store.onError?.invoke("ViewData", error.message.orEmpty()) }
                }
            }
        }
        graphics = core::graphics
        onClose(binding::close)
        val factory = channels ?: object : ChannelFactory {
            override fun open(
                endpoint: String,
                transport: UByte,
                streamId: ULong,
                resumeFrom: ULong,
                onFrame: (ByteArray) -> Unit,
                onClose: (Throwable?) -> Unit,
            ): Channel = error("A local screen cannot open a remote channel")
        }
        attachMounts(binding, factory, manager)
        return binding
    }

    fun attachReadOnly(factory: ChannelFactory) {
        val core = object : ActionCore {
            override fun hello(): ByteArray = error("This screen has no action connection.")
            override fun applyCapsFrame(frame: ByteArray): Unit = error("This screen has no action connection.")
            override suspend fun trigger(reference: String, event: EventInput): ByteArray? =
                error("This screen has no action connection.")
        }
        attachMounts(core, factory, null)
    }

    private fun attachMounts(core: ActionCore, factory: ChannelFactory, manager: ConnectionManager?) {
        bridge = EventBridge(store, core, scope)
        val mounts = LiveMountHost(store, factory, manager)
        onClose(mounts::close)
    }

    fun apply(frame: ByteArray, name: String) {
        check(store.receive(frame)) { "Invalid $name frame: ${store.reports.lastOrNull()}" }
    }

    suspend fun loadView(onInstalled: () -> Unit, load: suspend () -> ByteArray) {
        val loader = store.registerLoader(scope, maxAttempts = reconnect.config.maxSilentAttempts) {
            awaitActionConnection()
            load()
        }
        loader.onInstalled = {
            ready = true
            markConnected()
            onInstalled()
        }
        loader.open()
    }

    fun applyInitial(frame: ByteArray) {
        apply(frame, "initial")
        ready = true
        markConnected()
    }

    override fun close() {
        startupJob?.cancel()
        probeJob?.cancel()
        scope.cancel()
        var failure: Exception? = null
        cleanup.asReversed().forEach { close ->
            try {
                close()
            } catch (error: Exception) {
                if (failure == null) failure = error else failure.addSuppressed(error)
            }
        }
        cleanup.clear()
        failure?.let { throw it }
    }
}
