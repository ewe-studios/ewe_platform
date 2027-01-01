package ewe.ui.runtime

import ewe.ui.ActionError
import ewe.ui.Control
import ewe.ui.ErrorCode
import ewe.ui.Frame
import ewe.ui.FrameKind
import ewe.ui.FrameMessage
import ewe.ui.Message
import ewe.ui.flatbuffers.FlatBufferBuilder
import java.io.IOException
import org.junit.jupiter.api.Assertions.*
import org.junit.jupiter.api.Test

class ReconnectControllerTest {
    @Test fun exponentialBackoffRespectsInitialAndMaxDelays() {
        val config = ReconnectConfig(
            initialDelayMs = 250L,
            maxDelayMs = 3_000L,
            maxSilentAttempts = 5,
            pingIntervalMs = 15_000L,
            showReconnectingStrip = false,
        )
        assertEquals(120_000L, ReconnectConfig().idleTimeoutMs)
        assertEquals(120_000L, ReconnectConfig().maxReconnectDurationMs)
        assertEquals(250L, config.delayForAttempt(0))
        assertEquals(500L, config.delayForAttempt(1))
        assertEquals(1_000L, config.delayForAttempt(2))
        assertEquals(2_000L, config.delayForAttempt(3))
        assertEquals(3_000L, config.delayForAttempt(4))
        assertEquals(3_000L, config.delayForAttempt(10))
    }

    @Test fun silentRetriesRecoverWithoutShowingModalOrStripInReleaseMode() {
        val controller = ReconnectController(
            ReconnectConfig(
                initialDelayMs = 250L,
                maxDelayMs = 3_000L,
                maxSilentAttempts = 3,
                showReconnectingStrip = false,
            ),
        )
        assertEquals(ReconnectState.Connected, controller.state)
        assertFalse(controller.showsReconnectingStrip)
        assertFalse(controller.showsRetryModal)

        assertEquals(250L, controller.recordFailure("Socket reset"))
        assertEquals(ReconnectState.Reconnecting(1, 3), controller.state)
        assertFalse(controller.showsReconnectingStrip)
        assertFalse(controller.showsRetryModal)

        assertEquals(500L, controller.recordFailure("Still restarting"))
        assertEquals(ReconnectState.Reconnecting(2, 3), controller.state)
        assertFalse(controller.showsReconnectingStrip)
        assertFalse(controller.showsRetryModal)

        controller.markConnected()
        assertEquals(ReconnectState.Connected, controller.state)
        assertEquals(0, controller.attempts)
        assertFalse(controller.showsReconnectingStrip)
        assertFalse(controller.showsRetryModal)
    }

    @Test fun devModeShowsTopReconnectingStripDuringRetriesAndHidesOnRecovery() {
        val controller = ReconnectController(
            ReconnectConfig(
                initialDelayMs = 100L,
                maxDelayMs = 1_000L,
                maxSilentAttempts = 3,
                showReconnectingStrip = true,
            ),
        )
        assertFalse(controller.showsReconnectingStrip)

        controller.recordFailure("EOF")
        assertTrue(controller.showsReconnectingStrip)
        assertFalse(controller.showsRetryModal)

        controller.markConnected()
        assertFalse(controller.showsReconnectingStrip)
        assertFalse(controller.showsRetryModal)
    }

    @Test fun manualRetryEmitsExactAttemptSequenceWithoutOffByOne() {
        val controller = ReconnectController(
            ReconnectConfig(
                initialDelayMs = 250L,
                maxDelayMs = 3_000L,
                maxSilentAttempts = 3,
                showReconnectingStrip = true,
            ),
        )
        assertEquals(250L, controller.recordFailure("drop 1"))
        assertEquals(500L, controller.recordFailure("drop 2"))
        assertEquals(1_000L, controller.recordFailure("drop 3"))
        assertTrue(controller.showsReconnectingStrip)
        assertFalse(controller.showsRetryModal)

        assertNull(controller.recordFailure())
        assertEquals(
            ReconnectState.Exhausted(ReconnectController.DEFAULT_EXHAUSTED_MESSAGE),
            controller.state,
        )
        assertFalse(controller.showsReconnectingStrip)
        assertTrue(controller.showsRetryModal)

        // Manual retry immediately enters attempt 1 of 3.
        controller.beginManualRetry()
        assertEquals(1, controller.attempts)
        assertEquals(ReconnectState.Reconnecting(1, 3), controller.state)
        assertTrue(controller.showsReconnectingStrip)
        assertFalse(controller.showsRetryModal)

        // Subsequent failures advance cleanly to 2, 3, then Exhausted with no duplicate 1.
        assertEquals(500L, controller.recordFailure("retry 1 failed"))
        assertEquals(ReconnectState.Reconnecting(2, 3), controller.state)

        assertEquals(1_000L, controller.recordFailure("retry 2 failed"))
        assertEquals(ReconnectState.Reconnecting(3, 3), controller.state)

        assertNull(controller.recordFailure("retry 3 failed"))
        assertEquals(ReconnectState.Exhausted("retry 3 failed"), controller.state)
        assertTrue(controller.showsRetryModal)
    }

    @Test fun maxReconnectDurationStopsRetriesAndShowsModalAtTwoMinutes() {
        var fakeClockMs = 1_000L
        val controller = ReconnectController(
            ReconnectConfig(
                initialDelayMs = 250L,
                maxDelayMs = 3_000L,
                maxSilentAttempts = 100,
                maxReconnectDurationMs = 120_000L,
                showReconnectingStrip = true,
            ),
            nowMs = { fakeClockMs },
        )

        assertEquals(250L, controller.recordFailure("transient"))
        assertEquals(ReconnectState.Reconnecting(1, 100), controller.state)
        assertFalse(controller.showsRetryModal)

        fakeClockMs += 119_999L
        assertEquals(500L, controller.recordFailure("still retrying"))
        assertEquals(ReconnectState.Reconnecting(2, 100), controller.state)

        fakeClockMs += 1L
        assertNull(controller.recordFailure())
        assertEquals(
            ReconnectState.Exhausted(ReconnectController.DEFAULT_EXHAUSTED_MESSAGE),
            controller.state,
        )
        assertTrue(controller.showsRetryModal)
        assertFalse(controller.showsReconnectingStrip)
    }

    @Test fun autoRecoveryDismissesExhaustedModal() {
        val controller = ReconnectController(
            ReconnectConfig(maxSilentAttempts = 1, showReconnectingStrip = false),
        )
        controller.recordFailure("drop 1")
        controller.recordFailure("drop 2")
        assertTrue(controller.showsRetryModal)

        controller.markConnected()
        assertEquals(ReconnectState.Connected, controller.state)
        assertFalse(controller.showsRetryModal)
    }

    @Test fun nodeStoreNonFatalInvalidInputAndBusyKeepControllerConnected() {
        val controller = ReconnectController(
            ReconnectConfig(maxSilentAttempts = 2, showReconnectingStrip = true),
        )
        val store = NodeStore(timer = GapTimer { _, _ -> Cancel {} })
        val observedCodes = mutableListOf<String>()
        store.onError = { code, _ ->
            observedCodes.add(code)
            if (isTransportErrorCode(code)) {
                controller.recordFailure()
            }
        }

        assertTrue(store.receive(actionErrorFrame(ErrorCode.InvalidInput, "Bad email")))
        assertTrue(store.receive(actionErrorFrame(ErrorCode.RateLimited, "Try again")))

        assertEquals(listOf("InvalidInput", "RateLimited"), observedCodes)
        assertEquals(ReconnectState.Connected, controller.state)
        assertFalse(controller.showsReconnectingStrip)
        assertFalse(controller.showsRetryModal)

        assertFalse(isTransportErrorCode("Busy"))
        assertTrue(isTransportErrorCode("Transport"))
        assertTrue(isTransportErrorCode("ChannelFailed"))
        assertTrue(isTransportErrorCode("ViewRecovery"))
        assertTrue(isTransportThrowable(IOException("Connection reset")))
        assertFalse(isTransportThrowable(IllegalArgumentException("Invalid input")))
    }

    @Test fun singlePendingRetryCancelsPriorCallbackOnDuplicateError() {
        val scheduled = mutableListOf<Pair<Boolean, () -> Unit>>()
        var cancelledCount = 0
        val retry = SinglePendingRetry { _, action ->
            val index = scheduled.size
            scheduled.add(false to action)
            val cancel: () -> Unit = {
                if (!scheduled[index].first) {
                    scheduled[index] = true to scheduled[index].second
                    cancelledCount += 1
                }
            }
            cancel
        }

        var executions = 0
        retry.schedule(250L) { executions += 1 }
        retry.schedule(500L) { executions += 1 }

        assertEquals(1, cancelledCount)
        assertEquals(2, scheduled.size)
        assertTrue(scheduled[0].first)
        assertFalse(scheduled[1].first)

        // Fire only non-cancelled tasks.
        for ((cancelled, task) in scheduled) {
            if (!cancelled) task()
        }
        assertEquals(1, executions)
    }

    @Test fun managedConnectionExhaustionRecoversViaRetryNowAndDeduplicatesSharedDrops() {
        val config = ReconnectConfig(initialDelayMs = 10L, maxDelayMs = 50L, maxSilentAttempts = 2)
        val backoff = ReconnectController(config)
        val queued = mutableListOf<() -> Unit>()
        val pendingRetry = SinglePendingRetry { _, action ->
            queued.add(action)
            val cancel: () -> Unit = { queued.remove(action) }
            cancel
        }
        var connectCalls = 0
        var lastEvents: ConnectionEvents? = null
        val manager = ConnectionManager()
        manager.register(ewe.ui.LiveTransport.WebSocket) { _, events ->
            lastEvents = events
            fun connect() {
                connectCalls += 1
            }
            connect()
            object : Channel {
                override fun retryNow() {
                    pendingRetry.cancel()
                    backoff.beginManualRetry()
                    connect()
                }
                override fun close() { pendingRetry.cancel() }
            }
        }

        var physicalDrops = 0
        var physicalRecoveries = 0
        manager.onDisconnected = { physicalDrops += 1 }
        manager.onRecovered = { physicalRecoveries += 1 }

        // Two consumers share one WebSocket entry.
        val first = manager.acquire(ewe.ui.LiveTransport.WebSocket, "ws://example.test/socket", onError = {})
        val second = manager.acquire(ewe.ui.LiveTransport.WebSocket, "ws://example.test/socket", onError = {})
        assertEquals(1, connectCalls)

        // Simulate 3 drops: 2 silent retries then exhaustion (stops scheduling).
        repeat(3) {
            val delay = backoff.recordFailure("drop")
            lastEvents!!.disconnected(IOException("drop"))
            if (delay != null) {
                pendingRetry.schedule(delay) { connectCalls += 1 }
                queued.removeFirst().invoke()
            } else {
                pendingRetry.cancel()
            }
        }
        assertEquals(3, physicalDrops)
        assertTrue(backoff.showsRetryModal)
        assertTrue(queued.isEmpty())
        assertEquals(3, connectCalls)

        // Manual retryNow restarts the exhausted managed adapter immediately.
        first.retryNow()
        assertEquals(4, connectCalls)
        assertFalse(backoff.showsRetryModal)

        // Connection succeeds and notifies recovery once.
        backoff.markConnected()
        lastEvents!!.opened()
        assertEquals(1, physicalRecoveries)
        assertEquals(ReconnectState.Connected, backoff.state)

        first.close()
        second.close()
        manager.close()
    }

    private fun actionErrorFrame(code: UShort, text: String): ByteArray {
        val builder = FlatBufferBuilder()
        val messageOffset = builder.createString(text)
        val error = ActionError.createActionError(builder, code, messageOffset, 0u)
        val control = Control.createControl(builder, 0, 0, 0, error)
        val message = Message.createMessage(builder, 0, 0, control)
        val messages = FrameMessage.createMessagesVector(builder, intArrayOf(message))
        val body = FrameMessage.createFrameMessage(builder, 1u, messages)
        val frame = Frame.createFrame(builder, 1u, 1u, 0u, FrameKind.FrameMessage, body)
        Frame.finishFrameBuffer(builder, frame)
        return builder.sizedByteArray()
    }
}
