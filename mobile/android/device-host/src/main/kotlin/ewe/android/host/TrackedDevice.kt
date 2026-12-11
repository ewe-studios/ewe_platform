package ewe.android.host

import dadb.AdbStream
import dadb.Dadb
import java.io.IOException

/** Track each device stream so session close can wake a blocked reader. */
internal class TrackedDevice(private val target: Dadb, private val limit: Int) : Dadb {
    private val lifecycle = Any()
    private val active = mutableSetOf<AdbStream>()
    private var closed = false
    private var directSerial: String? = null

    fun pinDirect(serial: String) {
        directSerial = serial
    }

    override fun supportsFeature(feature: String): Boolean = target.supportsFeature(feature)

    override fun open(destination: String): AdbStream {
        directSerial?.let(::verifyDirect)
        return trackedStream(destination)
    }

    private fun verifyDirect(serial: String) {
        trackedStream("shell,v2,raw:getprop ro.serialno").use { channel ->
            val value = java.io.ByteArrayOutputStream()
            while (true) {
                val kind = channel.source.readByte().toInt()
                val size = channel.source.readIntLe()
                if (size !in 0..limit || size > limit - value.size()) throw IOException("Invalid Android serial reply")
                val packet = channel.source.readByteArray(size.toLong())
                when (kind) {
                    1 -> value.write(packet)
                    2 -> Unit
                    3 -> {
                        if (packet.singleOrNull()?.toInt() != 0 ||
                            value.toString(Charsets.UTF_8).trim() != serial
                        ) throw IOException("The direct endpoint has a different device serial")
                        return
                    }
                    else -> throw IOException("Invalid Android serial reply")
                }
            }
        }
    }

    private fun trackedStream(destination: String): AdbStream {
        synchronized(lifecycle) {
            if (closed) throw IOException("The device session is closed")
        }
        val stream = target.open(destination)
        synchronized(lifecycle) {
            if (closed) {
                stream.close()
                throw IOException("The device session is closed")
            }
            active.add(stream)
        }
        return object : AdbStream {
            override val source = stream.source
            override val sink = stream.sink
            override fun close() {
                val remove = synchronized(lifecycle) { active.remove(stream) }
                if (remove) stream.close()
            }
        }
    }

    override fun close() {
        val outstanding = synchronized(lifecycle) {
            if (closed) return
            closed = true
            active.toList().also { active.clear() }
        }
        var failure: Exception? = null
        for (channel in outstanding + target) {
            try {
                channel.close()
            } catch (cause: Exception) {
                if (failure == null) failure = cause else failure.addSuppressed(cause)
            }
        }
        failure?.let { throw it }
    }
}
