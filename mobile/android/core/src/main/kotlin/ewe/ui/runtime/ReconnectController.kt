package ewe.ui.runtime

import java.io.IOException

/**
 * Configures automatic reconnection delays, retry limits, timeouts, keepalive pings, and dev strip display.
 *
 * Defaults follow common client WebSocket backoff ranges (250 ms initial, 3000 ms cap,
 * 5 silent attempts), a 2-minute total reconnection ceiling (120 000 ms), nginx's 60-second
 * read timeout for handshake/action limits, and match the server 15-second heartbeat interval.
 */
data class ReconnectConfig(
    val initialDelayMs: Long = 250L,
    val maxDelayMs: Long = 3_000L,
    val maxSilentAttempts: Int = 5,
    val maxReconnectDurationMs: Long = 120_000L,
    val idleTimeoutMs: Long = 120_000L,
    val pingIntervalMs: Long = 15_000L,
    val handshakeTimeoutMs: Long = 60_000L,
    val actionTimeoutMs: Long = 60_000L,
    val showReconnectingStrip: Boolean = false,
) {
    init {
        require(initialDelayMs >= 0L) { "initialDelayMs must be non-negative" }
        require(maxDelayMs >= initialDelayMs) { "maxDelayMs must be at least initialDelayMs" }
        require(maxSilentAttempts >= 1) { "maxSilentAttempts must be at least 1" }
        require(maxReconnectDurationMs > 0L) { "maxReconnectDurationMs must be positive" }
        require(idleTimeoutMs > 0L) { "idleTimeoutMs must be positive" }
        require(pingIntervalMs >= 0L) { "pingIntervalMs must be non-negative" }
        require(handshakeTimeoutMs > 0L) { "handshakeTimeoutMs must be positive" }
        require(actionTimeoutMs > 0L) { "actionTimeoutMs must be positive" }
    }

    /** Compute bounded exponential backoff delay in milliseconds for a zero-based attempt index. */
    fun delayForAttempt(attemptIndex: Int): Long {
        val clamped = attemptIndex.coerceIn(0, 30)
        val factor = 1L shl clamped
        val scaled = if (initialDelayMs == 0L || factor > Long.MAX_VALUE / initialDelayMs) {
            maxDelayMs
        } else {
            initialDelayMs * factor
        }
        return scaled.coerceAtMost(maxDelayMs)
    }
}

/** Represents the three user-visible connection states for remote screens. */
sealed interface ReconnectState {
    /** Connection is healthy; show normal screen with no banner or modal. */
    data object Connected : ReconnectState

    /** Automatic background retries are active; keep the current screen visible. */
    data class Reconnecting(val attempt: Int, val maxAttempts: Int) : ReconnectState

    /** All automatic retries failed or timed out; show the last-resort floating retry modal. */
    data class Exhausted(val message: String) : ReconnectState
}

/** Tracks reconnection attempts and transitions between Connected, Reconnecting, and Exhausted. */
class ReconnectController(
    val config: ReconnectConfig = ReconnectConfig(),
    private val nowMs: () -> Long = { System.nanoTime() / 1_000_000L },
) {
    companion object {
        const val DEFAULT_EXHAUSTED_MESSAGE: String =
            "Something odd occurred, not your fault, please retry."
    }

    var state: ReconnectState = ReconnectState.Connected
        private set

    var attempts: Int = 0
        private set

    private var cycleStartedAtMs: Long? = null

    /** True when the development-only top reconnecting strip must be visible. */
    val showsReconnectingStrip: Boolean
        get() = config.showReconnectingStrip && state is ReconnectState.Reconnecting

    /** True when the last-resort floating retry modal must be visible. */
    val showsRetryModal: Boolean
        get() = state is ReconnectState.Exhausted

    /**
     * Record one transport failure and return the delay before the next retry attempt,
     * or null when retries are exhausted and background reconnection must stop.
     */
    fun recordFailure(reason: String = ""): Long? {
        val now = nowMs()
        val started = cycleStartedAtMs ?: now.also { cycleStartedAtMs = it }
        val elapsedMs = (now - started).coerceAtLeast(0L)
        if (attempts < config.maxSilentAttempts && elapsedMs < config.maxReconnectDurationMs) {
            val delay = config.delayForAttempt(attempts)
            attempts += 1
            state = ReconnectState.Reconnecting(attempts, config.maxSilentAttempts)
            return delay
        }
        attempts += 1
        val clean = reason.trim().ifEmpty { DEFAULT_EXHAUSTED_MESSAGE }
        state = ReconnectState.Exhausted(clean)
        return null
    }

    /** Reset retry state when the transport connects or recovers. */
    fun markConnected() {
        attempts = 0
        cycleStartedAtMs = null
        state = ReconnectState.Connected
    }

    /** Start a fresh manual retry cycle with the immediate attempt counted as attempt 1. */
    fun beginManualRetry() {
        attempts = 1
        cycleStartedAtMs = nowMs()
        state = ReconnectState.Reconnecting(1, config.maxSilentAttempts)
    }
}

/** Return true only for transport or recovery failures that require reconnection handling. */
fun isTransportErrorCode(code: String): Boolean =
    code == "Transport" || code == "ChannelFailed" || code == "ViewRecovery"

/** Return true when a thrown error indicates a network or socket transport failure. */
fun isTransportThrowable(error: Throwable): Boolean {
    var current: Throwable? = error
    while (current != null) {
        if (current is IOException || current.javaClass.name.endsWith("CoreException\$Transport")) {
            return true
        }
        current = current.cause
    }
    return false
}

/** Ensures only one scheduled reconnect callback is active at a time. */
class SinglePendingRetry(
    private val scheduleTask: (delayMs: Long, action: () -> Unit) -> () -> Unit,
) {
    private var cancelCurrent: (() -> Unit)? = null

    fun schedule(delayMs: Long, action: () -> Unit) {
        cancelCurrent?.invoke()
        cancelCurrent = scheduleTask(delayMs) {
            cancelCurrent = null
            action()
        }
    }

    fun cancel() {
        cancelCurrent?.invoke()
        cancelCurrent = null
    }
}
