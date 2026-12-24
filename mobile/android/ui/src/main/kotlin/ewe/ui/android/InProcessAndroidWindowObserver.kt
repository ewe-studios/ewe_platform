package ewe.ui.android

import android.graphics.Bitmap
import android.os.Handler
import android.os.Looper
import android.text.InputType
import android.text.method.PasswordTransformationMethod
import android.util.Base64
import android.view.Choreographer
import android.view.PixelCopy
import android.view.View
import android.view.ViewGroup
import android.view.Window
import android.widget.Checkable
import android.widget.CompoundButton
import android.widget.EditText
import android.widget.ScrollView
import android.widget.TextView
import java.io.ByteArrayOutputStream
import java.lang.ref.WeakReference
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicReference
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.doubleOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put

/** Raster encoding for one captured Android window frame. */
enum class AndroidFrameEncoding(val wireName: String) {
    LOSSLESS_PNG("lossless-png"),
    LOSSY_OBSERVATION_STREAM("lossy-observation-stream"),
    ;

    /** Return true only when this encoding satisfies the lossless PNG visual assertion invariant. */
    val assertionEligible: Boolean
        get() = this == LOSSLESS_PNG
}

/** Configuration limits for in-process Android window capture and live streaming. */
data class AndroidInProcessCaptureConfig(
    val maxPngBytes: Int = 16 * 1024 * 1024,
    val maxStreamFps: Double = 10.0,
    val maxBufferedFrames: Int = 4,
    val jpegObservationQuality: Int = 75,
) {
    init {
        require(maxPngBytes > 0) { "maxPngBytes must be positive" }
        require(maxStreamFps.isFinite() && maxStreamFps > 0.0) { "maxStreamFps must be positive" }
        require(maxBufferedFrames > 0) { "maxBufferedFrames must be positive" }
        require(jpegObservationQuality in 1..100) { "jpegObservationQuality must be in 1..100" }
    }
}

/** Control action supported by an in-process Android control node. */
enum class AndroidControlActionKind(val wireName: String) {
    CLICK("click"),
    TYPE_TEXT("type-text"),
    SCROLL("scroll"),
    TOGGLE("toggle"),
    ACTIVATE("activate"),
}

/** Control bounds in Android window pixel coordinates. */
data class AndroidControlBounds(
    val x: Double,
    val y: Double,
    val width: Double,
    val height: Double,
) {
    /** Encode these bounds as a JavaScript Object Notation (JSON) object. */
    fun json(): JsonObject = buildJsonObject {
        put("x", x)
        put("y", y)
        put("width", width)
        put("height", height)
    }
}

/** One discovered control node matching the MobileControlTree JSON schema. */
data class AndroidControlNode(
    val id: String,
    val parentId: String? = null,
    val authorId: String? = null,
    val accessibleLabel: String? = null,
    val role: String,
    val enabled: Boolean? = null,
    val selected: Boolean? = null,
    val checked: Boolean? = null,
    val expanded: Boolean? = null,
    val focused: Boolean? = null,
    val hidden: Boolean = false,
    val sensitive: Boolean = false,
    val value: String? = null,
    val redactedValue: Boolean = false,
    val bounds: AndroidControlBounds? = null,
    val supportedActions: List<AndroidControlActionKind> = emptyList(),
) {
    /** Encode this node as a JSON object matching foundation_mobile. */
    fun json(): JsonObject {
        val isSensitive = sensitive || isSensitiveAndroidRole(role)
        return buildJsonObject {
            put("id", id)
            parentId?.takeIf { it.isNotBlank() }?.let { put("parent_id", it) }
            authorId?.takeIf { it.isNotBlank() }?.let { put("author_id", it) }
            accessibleLabel?.takeIf { it.isNotBlank() }?.let { put("accessible_label", it) }
            put("role", role)
            enabled?.let { put("enabled", it) }
            selected?.let { put("selected", it) }
            checked?.let { put("checked", it) }
            expanded?.let { put("expanded", it) }
            focused?.let { put("focused", it) }
            if (hidden) {
                put("hidden", true)
            }
            if (isSensitive) {
                put("sensitive", true)
                put("redacted_value", true)
            } else {
                value?.let { put("value", it) }
                if (redactedValue) {
                    put("redacted_value", true)
                }
            }
            bounds?.let { put("bounds", it.json()) }
            if (supportedActions.isNotEmpty()) {
                put(
                    "supported_actions",
                    JsonArray(supportedActions.map { JsonPrimitive(it.wireName) }),
                )
            }
        }
    }
}

/** Complete Android control hierarchy matching the MobileControlTree JSON schema. */
data class AndroidControlTree(
    val device: String = "android",
    val window: String,
    val scaleFactor: Double = 1.0,
    val nodes: List<AndroidControlNode>,
    val focusOrder: List<String> = emptyList(),
) {
    /** Encode this control tree as a JSON object. */
    fun json(): JsonObject {
        val safeScale = if (scaleFactor.isFinite() && scaleFactor > 0.0) scaleFactor else 1.0
        return buildJsonObject {
            put("device", device)
            put("window", window)
            put("scale_factor", safeScale)
            put("nodes", JsonArray(nodes.map(AndroidControlNode::json)))
            if (focusOrder.isNotEmpty()) {
                put("focus_order", JsonArray(focusOrder.map(::JsonPrimitive)))
            }
        }
    }
}

/** Synchronized Android control tree and lossless Portable Network Graphics (PNG) frame. */
data class SynchronizedAndroidFrame(
    val device: String = "android",
    val window: String,
    val revision: Long,
    val scaleFactor: Double,
    val width: Int,
    val height: Int,
    val encoding: AndroidFrameEncoding = AndroidFrameEncoding.LOSSLESS_PNG,
    val controlTree: AndroidControlTree,
    val pngBytes: ByteArray,
) {
    val assertionEligible: Boolean = encoding.assertionEligible

    /** Encode this synchronized frame as a JSON object with Base64 PNG bytes. */
    fun json(): JsonObject {
        val safeScale = if (scaleFactor.isFinite() && scaleFactor > 0.0) scaleFactor else 1.0
        return buildJsonObject {
            put("device", device)
            put("window", window)
            put("revision", revision)
            put("scale_factor", safeScale)
            put("width", width)
            put("height", height)
            put("encoding", encoding.wireName)
            put("assertion_eligible", assertionEligible)
            put("control_tree", controlTree.json())
            put("png_base64", Base64.encodeToString(pngBytes, Base64.NO_WRAP))
        }
    }
}

/** One throttled live observation frame emitted without MediaProjection consent dialogs. */
data class AndroidLiveObservationFrame(
    val sequence: Long,
    val timestampMillis: Long,
    val width: Int,
    val height: Int,
    val scaleFactor: Double,
    val payloadBytes: ByteArray,
    val droppedFrames: Long,
) {
    val encoding: AndroidFrameEncoding = AndroidFrameEncoding.LOSSY_OBSERVATION_STREAM
    val assertionEligible: Boolean = false
}

/** Request payload for one in-process Android control action. */
@Serializable
data class AndroidInProcessActionRequest(
    @SerialName("target_id") val targetId: String,
    @SerialName("action") val action: String,
    @SerialName("text") val text: String? = null,
    @SerialName("scroll_dx") val scrollDx: Double? = null,
    @SerialName("scroll_dy") val scrollDy: Double? = null,
) {
    companion object {
        /** Parse one JSON string into an AndroidInProcessActionRequest. */
        fun fromJson(requestJson: String): AndroidInProcessActionRequest {
            val root = Json.parseToJsonElement(requestJson).jsonObject
            val targetId = root["target_id"]
                ?.takeIf { it !is JsonNull }
                ?.jsonPrimitive
                ?.contentOrNull
                ?: throw IllegalArgumentException("Missing required field 'target_id'")
            val action = root["action"]
                ?.takeIf { it !is JsonNull }
                ?.jsonPrimitive
                ?.contentOrNull
                ?: throw IllegalArgumentException("Missing required field 'action'")
            val text = root["text"]
                ?.takeIf { it !is JsonNull }
                ?.jsonPrimitive
                ?.contentOrNull
            val scrollDx = root["scroll_dx"]
                ?.takeIf { it !is JsonNull }
                ?.jsonPrimitive
                ?.doubleOrNull
            val scrollDy = root["scroll_dy"]
                ?.takeIf { it !is JsonNull }
                ?.jsonPrimitive
                ?.doubleOrNull
            return AndroidInProcessActionRequest(
                targetId = targetId,
                action = action,
                text = text,
                scrollDx = scrollDx,
                scrollDy = scrollDy,
            )
        }
    }
}

/** Receipt returned after executing one in-process Android control action.
 * Receipts never echo typed text or password values.
 */
@Serializable
data class AndroidInProcessActionReceipt(
    @SerialName("device") val device: String = "android",
    @SerialName("target_id") val targetId: String,
    @SerialName("action") val action: String,
    @SerialName("applied") val applied: Boolean,
    @SerialName("revision") val revision: Long,
    @SerialName("focus_preserved") val focusPreserved: Boolean,
    @SerialName("error") val error: String? = null,
) {
    /** Encode this action receipt as a JSON object matching the shared mobile wire contract. */
    fun json(): JsonObject = buildJsonObject {
        put("device", device)
        put("target_id", targetId)
        put("action", action)
        put("applied", applied)
        put("revision", revision)
        put("focus_preserved", focusPreserved)
        error?.let { put("error", it) }
    }

    /** Encode this action receipt as a JSON string. */
    fun encodeJson(): String = json().toString()
}

/** In-process Android observer that walks Window.decorView and captures lossless PNG via PixelCopy. */
class InProcessAndroidWindowObserver(
    val config: AndroidInProcessCaptureConfig = AndroidInProcessCaptureConfig(),
) {
    internal var liveStreamer: InProcessAndroidFrameStreamer? = null
    /** Walk Window.decorView into a normalized AndroidControlTree matching MobileControlTree JSON. */
    fun captureControlTree(window: Window, name: String): AndroidControlTree {
        val decorView = window.decorView
        val nodes = mutableListOf<AndroidControlNode>()
        val focusOrder = mutableListOf<String>()
        val scale = displayScale(decorView)
        appendView(
            view = decorView,
            parentId = null,
            nodes = nodes,
            focusOrder = focusOrder,
        )
        return AndroidControlTree(
            device = "android",
            window = name,
            scaleFactor = scale,
            nodes = nodes,
            focusOrder = focusOrder,
        )
    }

    /** Capture lossless PNG bytes from the live Window using PixelCopy.request (API 26+). */
    fun captureLosslessPng(
        window: Window,
        handler: Handler = Handler(Looper.getMainLooper()),
        onResult: (Result<ByteArray>) -> Unit,
    ) {
        val decorView = window.decorView
        val width = decorView.width
        val height = decorView.height
        if (width <= 0 || height <= 0) {
            onResult(Result.failure(IllegalStateException("Android window bounds are empty")))
            return
        }
        val bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
        try {
            PixelCopy.request(
                window,
                bitmap,
                { copyResult ->
                    try {
                        if (copyResult != PixelCopy.SUCCESS) {
                            onResult(
                                Result.failure(
                                    IllegalStateException("PixelCopy failed with code $copyResult"),
                                ),
                            )
                            return@request
                        }
                        val stream = ByteArrayOutputStream()
                        val compressed = bitmap.compress(Bitmap.CompressFormat.PNG, 100, stream)
                        if (!compressed) {
                            onResult(Result.failure(IllegalStateException("PNG compression failed")))
                            return@request
                        }
                        val bytes = stream.toByteArray()
                        if (bytes.size > config.maxPngBytes) {
                            onResult(
                                Result.failure(
                                    IllegalStateException(
                                        "PNG frame size ${bytes.size} exceeds limit ${config.maxPngBytes}",
                                    ),
                                ),
                            )
                            return@request
                        }
                        onResult(Result.success(bytes))
                    } finally {
                        bitmap.recycle()
                    }
                },
                handler,
            )
        } catch (cause: RuntimeException) {
            bitmap.recycle()
            onResult(Result.failure(cause))
        }
    }

    /** Capture both the control tree and lossless PNG frame from the same main-thread turn. */
    fun captureSynchronizedFrame(
        window: Window,
        name: String,
        revision: Long,
        handler: Handler = Handler(Looper.getMainLooper()),
        onResult: (Result<SynchronizedAndroidFrame>) -> Unit,
    ) {
        val decorView = window.decorView
        val width = decorView.width
        val height = decorView.height
        val scale = displayScale(decorView)
        val controlTree = captureControlTree(window, name)
        captureLosslessPng(window, handler) { pngResult ->
            onResult(
                pngResult.map { pngBytes ->
                    SynchronizedAndroidFrame(
                        device = "android",
                        window = name,
                        revision = revision,
                        scaleFactor = scale,
                        width = width,
                        height = height,
                        encoding = AndroidFrameEncoding.LOSSLESS_PNG,
                        controlTree = controlTree,
                        pngBytes = pngBytes,
                    )
                },
            )
        }
    }

    private fun appendView(
        view: View,
        parentId: String?,
        nodes: MutableList<AndroidControlNode>,
        focusOrder: MutableList<String>,
    ) {
        val nodeId = "node-${nodes.size}"
        val role = view.accessibilityClassName?.toString()?.takeIf { it.isNotBlank() }
            ?: view.javaClass.name
        val isPassword = isPasswordInput(view)
        val isSensitive = isPassword || isSensitiveAndroidRole(role)
        val authorId = resolveAuthorId(view)
        val contentDesc = view.contentDescription?.toString()?.takeIf { it.isNotBlank() }
        val rawText = (view as? TextView)?.text?.toString()?.takeIf { it.isNotBlank() }
        val accessibleLabel = contentDesc ?: if (isSensitive) null else rawText
        val editable = view is EditText
        val value = if (isSensitive || !editable) null else rawText
        val enabled = view.isEnabled
        val selected = view.isSelected
        val checked = (view as? Checkable)?.isChecked
        val focused = view.isFocused
        val hidden = view.visibility != View.VISIBLE || !view.isShown
        val bounds = resolveBounds(view)
        val actions = deriveSupportedActions(view, editable, enabled)

        nodes.add(
            AndroidControlNode(
                id = nodeId,
                parentId = parentId,
                authorId = authorId,
                accessibleLabel = accessibleLabel,
                role = role,
                enabled = enabled,
                selected = selected,
                checked = checked,
                expanded = null,
                focused = focused,
                hidden = hidden,
                sensitive = isSensitive,
                value = value,
                redactedValue = isSensitive,
                bounds = bounds,
                supportedActions = actions,
            ),
        )
        if (!hidden && enabled && (focused || view.isFocusable)) {
            focusOrder.add(nodeId)
        }
        if (view is ViewGroup) {
            for (index in 0 until view.childCount) {
                val child = view.getChildAt(index) ?: continue
                appendView(
                    view = child,
                    parentId = nodeId,
                    nodes = nodes,
                    focusOrder = focusOrder,
                )
            }
        }
    }

    private fun resolveAuthorId(view: View): String? {
        val tagText = view.tag?.toString()?.takeIf { it.isNotBlank() }
        if (tagText != null) return tagText
        if (view.id == View.NO_ID) return null
        return runCatching { view.resources.getResourceEntryName(view.id) }
            .getOrNull()
            ?.takeIf { it.isNotBlank() }
    }

    private fun resolveBounds(view: View): AndroidControlBounds? {
        val width = view.width
        val height = view.height
        if (width < 0 || height < 0) return null
        val location = IntArray(2)
        view.getLocationInWindow(location)
        return AndroidControlBounds(
            x = location[0].toDouble(),
            y = location[1].toDouble(),
            width = width.toDouble(),
            height = height.toDouble(),
        )
    }

    private fun deriveSupportedActions(
        view: View,
        editable: Boolean,
        enabled: Boolean,
    ): List<AndroidControlActionKind> {
        if (!enabled) return emptyList()
        val actions = mutableListOf<AndroidControlActionKind>()
        if (view.isClickable) actions.add(AndroidControlActionKind.CLICK)
        if (editable) actions.add(AndroidControlActionKind.TYPE_TEXT)
        if (view is ScrollView || view.canScrollVertically(1) || view.canScrollVertically(-1) ||
            view.canScrollHorizontally(1) || view.canScrollHorizontally(-1)
        ) {
            actions.add(AndroidControlActionKind.SCROLL)
        }
        if (view is Checkable) actions.add(AndroidControlActionKind.TOGGLE)
        if (view.isClickable && view.isFocusable) actions.add(AndroidControlActionKind.ACTIVATE)
        return actions
    }

    /** Dispatch one control action directly against a View in Window.decorView.
     * Never copies typed text or password values into the returned receipt.
     */
    fun performAction(
        window: Window,
        request: AndroidInProcessActionRequest,
        nextRevision: Long,
    ): AndroidInProcessActionReceipt {
        val previousFocus = window.currentFocus
        val trimmedTarget = request.targetId.trim()
        if (trimmedTarget.isEmpty()) {
            return AndroidInProcessActionReceipt(
                device = "android",
                targetId = request.targetId,
                action = request.action,
                applied = false,
                revision = nextRevision,
                focusPreserved = true,
                error = "target_id must not be empty",
            )
        }

        val targetView = findViewByTargetId(window.decorView, trimmedTarget)
        if (targetView == null) {
            return AndroidInProcessActionReceipt(
                device = "android",
                targetId = request.targetId,
                action = request.action,
                applied = false,
                revision = nextRevision,
                focusPreserved = window.currentFocus === previousFocus,
                error = "Target view '$trimmedTarget' not found",
            )
        }

        if (targetView.visibility != View.VISIBLE || !targetView.isShown) {
            return AndroidInProcessActionReceipt(
                device = "android",
                targetId = request.targetId,
                action = request.action,
                applied = false,
                revision = nextRevision,
                focusPreserved = window.currentFocus === previousFocus,
                error = "Target view '$trimmedTarget' is hidden",
            )
        }

        if (!targetView.isEnabled) {
            return AndroidInProcessActionReceipt(
                device = "android",
                targetId = request.targetId,
                action = request.action,
                applied = false,
                revision = nextRevision,
                focusPreserved = window.currentFocus === previousFocus,
                error = "Target view '$trimmedTarget' is disabled",
            )
        }

        var dispatchError: String? = null
        when (request.action) {
            "click", "activate" -> {
                targetView.performClick()
            }
            "toggle" -> {
                when (targetView) {
                    is CompoundButton -> targetView.toggle()
                    is Checkable -> targetView.toggle()
                    else -> targetView.performClick()
                }
            }
            "type-text" -> {
                val textValue = request.text
                if (textValue == null) {
                    dispatchError = "Action 'type-text' requires a text payload"
                } else if (targetView is EditText) {
                    targetView.setText(textValue)
                } else {
                    dispatchError = "Target view '$trimmedTarget' does not support type-text"
                }
            }
            "scroll" -> {
                val dx = request.scrollDx?.takeIf { it.isFinite() } ?: 0.0
                val dy = request.scrollDy?.takeIf { it.isFinite() } ?: 0.0
                targetView.scrollBy(dx.toInt(), dy.toInt())
            }
            else -> {
                dispatchError = "Unsupported action '${request.action}'"
            }
        }

        val focusPreserved = window.currentFocus === previousFocus
        return AndroidInProcessActionReceipt(
            device = "android",
            targetId = request.targetId,
            action = request.action,
            applied = dispatchError == null,
            revision = nextRevision,
            focusPreserved = focusPreserved,
            error = dispatchError,
        )
    }

    /** Decode one JSON action request, execute it against Window, and return a JSON receipt. */
    fun performActionJson(
        window: Window,
        requestJson: String,
        nextRevision: Long,
    ): String {
        val parsed = runCatching { AndroidInProcessActionRequest.fromJson(requestJson) }
        val request = parsed.getOrElse {
            return AndroidInProcessActionReceipt(
                device = "android",
                targetId = "",
                action = "click",
                applied = false,
                revision = nextRevision,
                focusPreserved = true,
                error = "Invalid action request JSON",
            ).encodeJson()
        }
        return performAction(window, request, nextRevision).encodeJson()
    }

    /** Dispatch one JSON command through the unified 7-command mobile bridge protocol. */
    fun dispatchCommandJson(
        window: Window,
        commandJson: String,
        onResponse: (String) -> Unit,
    ) {
        dispatchCommandJson(window, commandJson, Handler(Looper.getMainLooper()), onResponse)
    }

    /** Dispatch one JSON command using the given Handler for main-thread and PixelCopy work. */
    fun dispatchCommandJson(
        window: Window,
        commandJson: String,
        handler: Handler,
        onResponse: (String) -> Unit,
    ) {
        val runOnTargetLooper = Runnable {
            executeCommandJsonOnHandler(window, commandJson, handler, onResponse)
        }
        if (Looper.myLooper() == handler.looper) {
            runOnTargetLooper.run()
        } else {
            handler.post(runOnTargetLooper)
        }
    }

    /** Blocking helper for JNI and Rust callers running on a background thread. */
    fun dispatchCommandJsonSync(
        window: Window,
        commandJson: String,
        timeoutMs: Long = 5_000L,
    ): String {
        val handler = Handler(Looper.getMainLooper())
        val latch = CountDownLatch(1)
        val responseRef = AtomicReference<String>()
        dispatchCommandJson(window, commandJson, handler) { response ->
            responseRef.set(response)
            latch.countDown()
        }
        if (latch.count > 0L && Looper.myLooper() == handler.looper) {
            return encodeBridgeError(
                "dispatchCommandJsonSync cannot block the main looper for async PixelCopy commands",
            )
        }
        val completed = runCatching {
            latch.await(timeoutMs.coerceAtLeast(1L), TimeUnit.MILLISECONDS)
        }.getOrElse {
            return encodeBridgeError("Command interrupted while waiting for response")
        }
        if (!completed) {
            return encodeBridgeError("Command timed out after ${timeoutMs}ms")
        }
        return responseRef.get() ?: encodeBridgeError("Command completed without a response")
    }

    private fun executeCommandJsonOnHandler(
        window: Window,
        commandJson: String,
        handler: Handler,
        onResponse: (String) -> Unit,
    ) {
        val root = runCatching {
            Json.parseToJsonElement(commandJson).jsonObject
        }.getOrElse {
            onResponse(encodeBridgeError("Invalid command JSON"))
            return
        }
        val command = root["command"]
            ?.takeIf { it !is JsonNull }
            ?.jsonPrimitive
            ?.contentOrNull
            ?.takeIf { it.isNotBlank() }
        if (command == null) {
            onResponse(encodeBridgeError("Missing required field 'command'"))
            return
        }
        val windowName = root["window"]
            ?.takeIf { it !is JsonNull }
            ?.jsonPrimitive
            ?.contentOrNull
            ?.takeIf { it.isNotBlank() }
            ?: "main"

        when (command) {
            "capture-control-tree" -> {
                val tree = captureControlTree(window, windowName)
                onResponse(
                    buildJsonObject {
                        put("ok", true)
                        put("control_tree", tree.json())
                    }.toString(),
                )
            }

            "capture-lossless-png" -> {
                val decorView = window.decorView
                val width = decorView.width
                val height = decorView.height
                captureLosslessPng(window, handler) { result ->
                    result.fold(
                        onSuccess = { pngBytes ->
                            onResponse(
                                buildJsonObject {
                                    put("ok", true)
                                    put(
                                        "png_base64",
                                        Base64.encodeToString(pngBytes, Base64.NO_WRAP),
                                    )
                                    put("width", width)
                                    put("height", height)
                                    put("encoding", AndroidFrameEncoding.LOSSLESS_PNG.wireName)
                                }.toString(),
                            )
                        },
                        onFailure = { cause ->
                            onResponse(encodeBridgeError(cause.message ?: "PNG capture failed"))
                        },
                    )
                }
            }

            "capture-synchronized-frame" -> {
                val revision = root["revision"]
                    ?.takeIf { it !is JsonNull }
                    ?.jsonPrimitive
                    ?.longOrNull
                    ?: 0L
                captureSynchronizedFrame(window, windowName, revision, handler) { result ->
                    result.fold(
                        onSuccess = { frame ->
                            onResponse(
                                buildJsonObject {
                                    put("ok", true)
                                    put("frame", frame.json())
                                }.toString(),
                            )
                        },
                        onFailure = { cause ->
                            onResponse(
                                encodeBridgeError(
                                    cause.message ?: "Synchronized frame capture failed",
                                ),
                            )
                        },
                    )
                }
            }

            "perform-action" -> {
                val requestElement = root["request"]?.takeIf { it !is JsonNull }
                if (requestElement == null) {
                    onResponse(encodeBridgeError("Missing required field 'request'"))
                    return
                }
                val request = runCatching {
                    AndroidInProcessActionRequest.fromJson(requestElement.toString())
                }.getOrElse {
                    onResponse(encodeBridgeError("Invalid action request JSON"))
                    return
                }
                val revision = root["revision"]
                    ?.takeIf { it !is JsonNull }
                    ?.jsonPrimitive
                    ?.longOrNull
                    ?: 0L
                val receipt = performAction(window, request, revision)
                onResponse(
                    buildJsonObject {
                        put("ok", true)
                        put("receipt", receipt.json())
                    }.toString(),
                )
            }

            "start-live-stream" -> {
                liveStreamer?.stop()
                val maxFps = root["max_fps"]
                    ?.takeIf { it !is JsonNull }
                    ?.jsonPrimitive
                    ?.doubleOrNull
                    ?.takeIf { it.isFinite() && it > 0.0 }
                    ?: config.maxStreamFps
                val maxBuffered = root["max_buffered_frames"]
                    ?.takeIf { it !is JsonNull }
                    ?.jsonPrimitive
                    ?.intOrNull
                    ?.coerceAtLeast(1)
                    ?: config.maxBufferedFrames
                val maxFrameBytes = root["max_frame_bytes"]
                    ?.takeIf { it !is JsonNull }
                    ?.jsonPrimitive
                    ?.intOrNull
                    ?.coerceAtLeast(1)
                    ?: config.maxPngBytes
                val streamConfig = AndroidInProcessCaptureConfig(
                    maxPngBytes = maxFrameBytes,
                    maxStreamFps = maxFps,
                    maxBufferedFrames = maxBuffered,
                    jpegObservationQuality = config.jpegObservationQuality,
                )
                val streamer = InProcessAndroidFrameStreamer(streamConfig)
                liveStreamer = streamer
                streamer.start(window, handler) { _ -> }
                onResponse(
                    buildJsonObject {
                        put("ok", true)
                        put("running", streamer.isRunning)
                        put("dropped_frames", streamer.droppedFrames)
                    }.toString(),
                )
            }

            "drain-live-stream" -> {
                val streamer = liveStreamer
                if (streamer == null) {
                    onResponse(
                        buildJsonObject {
                            put("ok", true)
                            put("running", false)
                            put("dropped_frames", 0L)
                            put("frames", JsonArray(emptyList()))
                        }.toString(),
                    )
                    return
                }
                val drainedFrames = streamer.drainBufferedFrames().map { frame ->
                    buildJsonObject {
                        put("sequence", frame.sequence)
                        put("timestamp_ms", frame.timestampMillis.coerceAtLeast(0L))
                        put("width", frame.width)
                        put("height", frame.height)
                        put("encoding", frame.encoding.wireName)
                        put("assertion_eligible", frame.assertionEligible)
                        put(
                            "payload_base64",
                            Base64.encodeToString(frame.payloadBytes, Base64.NO_WRAP),
                        )
                    }
                }
                onResponse(
                    buildJsonObject {
                        put("ok", true)
                        put("running", streamer.isRunning)
                        put("dropped_frames", streamer.droppedFrames)
                        put("frames", JsonArray(drainedFrames))
                    }.toString(),
                )
            }

            "stop-live-stream" -> {
                val dropped = liveStreamer?.droppedFrames ?: 0L
                liveStreamer?.stop()
                liveStreamer = null
                onResponse(
                    buildJsonObject {
                        put("ok", true)
                        put("running", false)
                        put("dropped_frames", dropped)
                    }.toString(),
                )
            }

            else -> {
                onResponse(encodeBridgeError("Unsupported command '$command'"))
            }
        }
    }

    private fun encodeBridgeError(message: String): String = buildJsonObject {
        put("ok", false)
        put("error", message)
    }.toString()

    private fun findViewByTargetId(root: View, targetId: String): View? {
        if (matchesTargetId(root, targetId)) {
            return root
        }
        if (root is ViewGroup) {
            for (index in 0 until root.childCount) {
                val child = root.getChildAt(index) ?: continue
                val match = findViewByTargetId(child, targetId)
                if (match != null) return match
            }
        }
        return null
    }

    private fun matchesTargetId(view: View, targetId: String): Boolean {
        if (view.tag?.toString() == targetId) return true
        if (view.contentDescription?.toString() == targetId) return true
        if (view.id != View.NO_ID) {
            val entryName = runCatching { view.resources.getResourceEntryName(view.id) }.getOrNull()
            if (entryName == targetId) return true
        }
        return false
    }
}

/** Throttled Choreographer.FrameCallback live observation streamer with a bounded ring buffer. */
class InProcessAndroidFrameStreamer(
    val config: AndroidInProcessCaptureConfig = AndroidInProcessCaptureConfig(),
) {
    var droppedFrames: Long = 0L
        private set

    var isRunning: Boolean = false
        private set

    private var targetWindow: WeakReference<Window>? = null
    private var copyHandler: Handler? = null
    private var onFrame: ((AndroidLiveObservationFrame) -> Unit)? = null
    private val bufferedFrames = ArrayDeque<AndroidLiveObservationFrame>()
    private var nextSequence: Long = 0L
    private var lastEmitNanos: Long = 0L
    private var copyInFlight: Boolean = false

    private val frameCallback = object : Choreographer.FrameCallback {
        override fun doFrame(frameTimeNanos: Long) {
            if (!isRunning) return
            val window = targetWindow?.get()
            if (window == null) {
                stop()
                return
            }
            Choreographer.getInstance().postFrameCallback(this)

            val minIntervalNanos = (1_000_000_000.0 / config.maxStreamFps).toLong()
            if (lastEmitNanos > 0L && (frameTimeNanos - lastEmitNanos) < minIntervalNanos) {
                return
            }
            if (copyInFlight) {
                return
            }
            val decorView = window.decorView
            val width = decorView.width
            val height = decorView.height
            if (width <= 0 || height <= 0) {
                return
            }
            val handler = copyHandler ?: Handler(Looper.getMainLooper())
            lastEmitNanos = frameTimeNanos
            copyInFlight = true
            val scale = displayScale(decorView)
            val bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
            try {
                PixelCopy.request(
                    window,
                    bitmap,
                    { copyResult ->
                        copyInFlight = false
                        try {
                            if (!isRunning || copyResult != PixelCopy.SUCCESS) return@request
                            val stream = ByteArrayOutputStream()
                            val ok = bitmap.compress(
                                Bitmap.CompressFormat.JPEG,
                                config.jpegObservationQuality,
                                stream,
                            )
                            if (!ok) return@request
                            val payload = stream.toByteArray()
                            if (payload.size > config.maxPngBytes) return@request

                            while (bufferedFrames.size >= config.maxBufferedFrames) {
                                bufferedFrames.removeFirst()
                                droppedFrames += 1L
                            }
                            val frame = AndroidLiveObservationFrame(
                                sequence = nextSequence++,
                                timestampMillis = System.currentTimeMillis(),
                                width = width,
                                height = height,
                                scaleFactor = scale,
                                payloadBytes = payload,
                                droppedFrames = droppedFrames,
                            )
                            bufferedFrames.addLast(frame)
                            onFrame?.invoke(frame)
                        } finally {
                            bitmap.recycle()
                        }
                    },
                    handler,
                )
            } catch (_: RuntimeException) {
                copyInFlight = false
                bitmap.recycle()
            }
        }
    }

    /** Start streaming throttled live observation frames without MediaProjection dialogs. */
    fun start(
        window: Window,
        handler: Handler = Handler(Looper.getMainLooper()),
        onFrame: (AndroidLiveObservationFrame) -> Unit,
    ) {
        stop()
        this.targetWindow = WeakReference(window)
        this.copyHandler = handler
        this.onFrame = onFrame
        this.isRunning = true
        this.lastEmitNanos = 0L
        this.copyInFlight = false
        Choreographer.getInstance().postFrameCallback(frameCallback)
    }

    /** Stop the live observation stream and remove the Choreographer frame callback cleanly. */
    fun stop() {
        isRunning = false
        copyInFlight = false
        Choreographer.getInstance().removeFrameCallback(frameCallback)
        targetWindow = null
        copyHandler = null
        onFrame = null
        bufferedFrames.clear()
    }

    /** Drain all queued observation frames from the bounded ring buffer. */
    fun drainBufferedFrames(): List<AndroidLiveObservationFrame> {
        val drained = bufferedFrames.toList()
        bufferedFrames.clear()
        return drained
    }
}

internal fun isPasswordInput(view: View): Boolean {
    if (view !is TextView) return false
    if (view.transformationMethod is PasswordTransformationMethod) return true
    val inputType = view.inputType
    val inputClass = inputType and InputType.TYPE_MASK_CLASS
    val variation = inputType and InputType.TYPE_MASK_VARIATION
    return when (inputClass) {
        InputType.TYPE_CLASS_TEXT -> variation == InputType.TYPE_TEXT_VARIATION_PASSWORD ||
            variation == InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD ||
            variation == InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD
        InputType.TYPE_CLASS_NUMBER -> variation == InputType.TYPE_NUMBER_VARIATION_PASSWORD
        else -> false
    }
}

private fun isSensitiveAndroidRole(role: String): Boolean {
    return when (role.trim().lowercase()) {
        "password",
        "secure-text-field",
        "secure_text_field",
        "secure-text-input",
        "xcuielementtypesecuretextfield",
        -> true
        else -> false
    }
}

private fun displayScale(view: View): Double {
    val density = view.resources.displayMetrics.density.toDouble()
    return if (density.isFinite() && density > 0.0) density else 1.0
}
