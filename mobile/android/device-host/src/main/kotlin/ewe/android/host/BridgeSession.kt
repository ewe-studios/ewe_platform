package ewe.android.host

import dadb.AdbStream
import dadb.Dadb
import dadb.InstallResult
import dadb.SyncResult
import dadb.adbserver.AdbServer
import java.io.ByteArrayInputStream
import java.io.DataInputStream
import java.io.IOException
import java.nio.file.Files
import java.nio.file.Path
import java.nio.file.StandardCopyOption.ATOMIC_MOVE
import java.nio.file.StandardCopyOption.REPLACE_EXISTING
import java.util.concurrent.atomic.AtomicBoolean

/** Dispatch one session. Only close can run concurrently with an exchange. */
class BridgeSession(private val limit: Int) : AutoCloseable {
    private val closed = AtomicBoolean(false)
    private val lifecycle = Any()
    @Volatile private var device: TrackedDevice? = null
    private var shell: DeviceShell? = null

    fun exchange(request: ByteArray): ByteArray {
        if (closed.get()) return byteArrayOf(4)
        return try {
            require(request.size in 1..limit)
            val input = DataInputStream(ByteArrayInputStream(request))
            val result = when (input.readUnsignedByte()) {
                1 -> open(input)
                2 -> startShell(input.field())
                3 -> nextShell()
                4 -> endShell()
                5 -> upload(Path.of(input.field()), input.field(), input.field())
                6 -> download(Path.of(input.field()), input.field())
                7 -> install(Path.of(input.field()))
                8 -> launch(input.field())
                else -> throw RequestFailure("Unknown device operation")
            }
            require(input.available() == 0)
            byteArrayOf(0) + result
        } catch (error: Busy) {
            byteArrayOf(3)
        } catch (error: RequestFailure) {
            failure(2, error)
        } catch (error: IllegalArgumentException) {
            failure(2, error)
        } catch (error: Exception) {
            if (closed.get()) byteArrayOf(4) else failure(1, error)
        }
    }

    private fun DataInputStream.field(): String {
        val size = readInt()
        require(size in 0..available())
        return readNBytes(size).decodeToString(throwOnInvalidSequence = true)
    }

    private fun failure(code: Byte, error: Exception): ByteArray {
        val diagnostic = (error.message ?: error.javaClass.simpleName).take((limit - 1) / 4)
        return byteArrayOf(code) + diagnostic.encodeToByteArray()
    }

    private fun open(input: DataInputStream): ByteArray {
        val kind = input.field()
        val host = input.field()
        val port = input.field().toInt()
        val serial = input.field()
        val timeout = input.field().toInt()
        connect(kind, host, port, serial, timeout)
        return byteArrayOf()
    }

    internal fun connect(kind: String, host: String, port: Int, serial: String, timeout: Int) {
        check(device == null)
        require(serial.matches(Regex("[A-Za-z0-9_.:-]+")))
        require(port in 1..65535 && timeout > 0)
        val connection = when (kind) {
            "server" -> AdbServer.createDadb(host, port, "host:transport:$serial", timeout, timeout)
            "direct" -> Dadb.create(host, port, connectTimeout = timeout, socketTimeout = timeout)
            else -> throw RequestFailure("Unknown device connection")
        }
        val tracked = TrackedDevice(connection, limit)
        synchronized(lifecycle) {
            if (closed.get()) {
                tracked.close()
                throw IOException("The device session is closed")
            }
            device = tracked
        }
        try {
            if (kind == "direct") {
                require(localShell(tracked, "getprop ro.serialno").trim() == serial) {
                    "The direct endpoint has a different device serial"
                }
                tracked.pinDirect(serial)
            }
        } catch (cause: Exception) {
            tracked.close()
            throw cause
        }
    }

    /** Read named accessibility nodes from the focused window. The optional image covers the display. */
    fun inspectWindow(packageName: String, names: Set<String>, png: Path? = null): WindowObservation {
        require(names.none(String::isBlank))
        return captureWindowDump(packageName, png, includeScaleFactor = false) { window, xmlPath, _ ->
            val elements = Files.newInputStream(xmlPath).use { readWindowElements(it, packageName, names) }
            WindowObservation(window, elements)
        }
    }

    /** Read the full accessibility control tree from the focused window. The optional image covers the display. */
    fun inspectControlTree(packageName: String, png: Path? = null): MobileControlTree {
        return captureWindowDump(packageName, png, includeScaleFactor = true) { window, xmlPath, scaleFactor ->
            Files.newInputStream(xmlPath).use { readControlTree(it, packageName, window, scaleFactor) }
        }
    }

    /** Stream one lossless PNG display capture directly over dadb without temporary device files. */
    fun streamScreencapPng(maxBytes: Int = limit): ByteArray {
        require(maxBytes > 8) { "PNG byte limit must exceed the PNG signature size" }
        val connection = idle()
        DeviceShell(connection.open("shell,v2,raw:screencap -p"), limit).use { stream ->
            val stdout = java.io.ByteArrayOutputStream()
            val stderr = java.io.ByteArrayOutputStream()
            while (true) {
                val reply = stream.next()
                when (reply[0].toInt()) {
                    1 -> {
                        val payloadSize = reply.size - 1
                        if (stdout.size() + payloadSize > maxBytes) {
                            throw RequestFailure("Android screencap PNG exceeds its byte limit")
                        }
                        stdout.write(reply, 1, payloadSize)
                    }
                    2 -> {
                        val payloadSize = reply.size - 1
                        if (stderr.size() + payloadSize <= limit) {
                            stderr.write(reply, 1, payloadSize)
                        }
                    }
                    3 -> {
                        val exitCode = reply[1].toInt()
                        if (exitCode != 0) {
                            val message = stderr.toString(Charsets.UTF_8).trim()
                                .ifEmpty { "Android screencap exited with code $exitCode" }
                            throw RequestFailure(message)
                        }
                        val bytes = stdout.toByteArray()
                        if (!hasPngSignature(bytes)) {
                            throw RequestFailure("Android screencap stream did not return a valid PNG")
                        }
                        return bytes
                    }
                    else -> throw IOException("Invalid Android shell packet")
                }
            }
        }
    }

    private fun hasPngSignature(bytes: ByteArray): Boolean {
        if (bytes.size < 8) return false
        return bytes[0] == 0x89.toByte() &&
            bytes[1] == 0x50.toByte() &&
            bytes[2] == 0x4E.toByte() &&
            bytes[3] == 0x47.toByte() &&
            bytes[4] == 0x0D.toByte() &&
            bytes[5] == 0x0A.toByte() &&
            bytes[6] == 0x1A.toByte() &&
            bytes[7] == 0x0A.toByte()
    }

    private fun <T> captureWindowDump(
        packageName: String,
        png: Path?,
        includeScaleFactor: Boolean,
        parse: (window: String, xmlPath: Path, scaleFactor: Double) -> T,
    ): T {
        require(limit > 2)
        require(packageName.matches(Regex("[A-Za-z0-9_.]+")))
        val connection = idle()
        fun shell(command: String) = localShell(connection, command)
        val focus = "dumpsys window displays"
        val window = focusedWindow(shell(focus), packageName)
        val scaleFactor = if (includeScaleFactor) {
            runCatching { parseDisplayScaleFactor(shell("wm density")) }.getOrDefault(1.0)
        } else {
            1.0
        }
        val directory = shell("mktemp -d /data/local/tmp/ewe-inspection-XXXXXX").trim()
        require(directory.matches(Regex("/data/local/tmp/ewe-inspection-[A-Za-z0-9]+"))) {
            "Invalid Android inspection directory"
        }
        val report = "$directory/window.xml"
        val image = "$directory/display.png"
        fun removeRemoteFiles() = shell("rm -f -- '$report' '$image' && rmdir -- '$directory'")
        var stashedReport: Path? = null
        var stashedPng: Path? = null
        var failure: Exception? = null
        var remoteRemoved = false
        try {
            shell("uiautomator dump '$report' && test -s '$report'")
            val reportBytes = shell("wc -c < '$report'").trim().toLong()
            if (reportBytes > limit) throw IOException("Android accessibility report exceeds its limit")
            val localReport = Files.createTempFile("ewe-inspection-", ".xml")
            stashedReport = localReport
            download(localReport, report)
            val result = parse(window, localReport, scaleFactor)
            Files.delete(localReport)
            stashedReport = null
            if (png != null) {
                val destination = Files.createTempFile(png.toAbsolutePath().parent, ".ewe-inspection-", ".png")
                stashedPng = destination
                shell("screencap -p '$image'")
                download(destination, image)
            }
            if (focusedWindow(shell(focus), packageName) != window) {
                throw IOException("The focused Android window changed during inspection")
            }
            removeRemoteFiles()
            remoteRemoved = true
            if (png != null && stashedPng != null) {
                Files.move(stashedPng, png.toAbsolutePath(), ATOMIC_MOVE, REPLACE_EXISTING)
            }
            return result
        } catch (cause: Exception) {
            failure = cause
            throw cause
        } finally {
            val cleanup = if (remoteRemoved) null else runCatching { removeRemoteFiles() }.exceptionOrNull()
            val reportRemoval = runCatching { stashedReport?.let(Files::deleteIfExists) }.exceptionOrNull()
            val pngRemoval = runCatching { stashedPng?.let(Files::deleteIfExists) }.exceptionOrNull()
            val errors = listOfNotNull(failure, cleanup, reportRemoval, pngRemoval)
            errors.firstOrNull()?.let { primary ->
                errors.drop(1).forEach(primary::addSuppressed)
                if (failure == null) throw primary
            }
        }
    }

    private fun idle(): TrackedDevice {
        if (shell != null) throw Busy()
        return checkNotNull(device) { "No selected device" }
    }

    private fun startShell(command: String): ByteArray {
        require(command.isNotEmpty() && '\u0000' !in command)
        shell = DeviceShell(idle().open("shell,v2,raw:$command"), limit)
        return byteArrayOf()
    }

    private fun nextShell(): ByteArray {
        val active = shell ?: throw RequestFailure("No active device shell")
        try {
            val response = active.next()
            if (response[0].toInt() == 3) endShell()
            return response
        } catch (cause: Exception) {
            shell = null
            runCatching { active.close() }.exceptionOrNull()?.let(cause::addSuppressed)
            throw cause
        }
    }

    private fun endShell(): ByteArray {
        val active = shell
        shell = null
        active?.close()
        return byteArrayOf()
    }

    private fun upload(local: Path, remote: String, id: String): ByteArray {
        require(remote.startsWith("/") && !remote.endsWith("/") && '\u0000' !in remote)
        require(id.matches(Regex("[a-zA-Z0-9]+")))
        val connection = idle()
        val staged = "$remote.ewe-$id"
        try {
            when (val result = connection.push(local.toFile(), staged)) {
                is SyncResult.Failure -> throw RequestFailure(result.reason)
                SyncResult.Success -> localShell(connection, "mv -f -- ${quoted(staged)} ${quoted(remote)}")
            }
        } catch (cause: Exception) {
            try {
                localShell(connection, "rm -f -- ${quoted(staged)}")
            } catch (cleanup: Exception) {
                throw IOException("Could not complete upload or remove $staged: ${cleanup.message}", cause)
            }
            throw cause
        }
        return byteArrayOf()
    }

    private fun quoted(value: String): String = "'" + value.replace("'", "'\"'\"'") + "'"

    private fun download(local: Path, remote: String): ByteArray {
        val target = local.toAbsolutePath()
        val temp = Files.createTempFile(target.parent, ".ewe-download-", ".tmp")
        try {
            when (val result = idle().pull(temp.toFile(), remote)) {
                is SyncResult.Failure -> throw RequestFailure(result.reason)
                SyncResult.Success -> Files.move(temp, target, ATOMIC_MOVE, REPLACE_EXISTING)
            }
        } finally {
            Files.deleteIfExists(temp)
        }
        return byteArrayOf()
    }

    private fun install(apk: Path): ByteArray {
        when (val result = idle().install(apk.toFile())) {
            is InstallResult.Failure -> throw RequestFailure(result.reason)
            InstallResult.Success -> return byteArrayOf()
        }
    }

    private fun launch(component: String): ByteArray {
        require(component.matches(Regex("[A-Za-z0-9_.$]+/[A-Za-z0-9_.$]+")))
        val output = localShell(idle(), "am start -W -n '$component'")
        if (!output.lineSequence().any { it.trim() == "Status: ok" }) {
            throw RequestFailure(output)
        }
        return byteArrayOf()
    }

    private fun localShell(connection: TrackedDevice, command: String): String {
        DeviceShell(connection.open("shell,v2,raw:$command"), limit).use { stream ->
            val output = java.io.ByteArrayOutputStream()
            while (true) {
                val reply = stream.next()
                if (reply[0].toInt() == 3) {
                    if (reply[1].toInt() != 0) throw RequestFailure(output.toString(Charsets.UTF_8))
                    return output.toString(Charsets.UTF_8)
                }
                if (output.size() + reply.size > limit) throw RequestFailure("Shell diagnostic exceeds its limit")
                output.write(reply, 1, reply.size - 1)
            }
        }
    }

    override fun close() {
        if (!closed.compareAndSet(false, true)) return
        synchronized(lifecycle) { device }?.close()
    }
}

private class Busy : IOException()
private class RequestFailure(message: String) : IOException(message)

private class DeviceShell(private val channel: AdbStream, private val limit: Int) : AutoCloseable {
    private var kind = 0
    private var remaining = 0

    fun next(): ByteArray {
        val data = channel.source
        while (remaining == 0) {
            kind = data.readByte().toInt()
            remaining = data.readIntLe()
            if (kind !in 1..3 || remaining < 0 || kind == 3 && remaining != 1) {
                throw IOException("Invalid Android shell packet")
            }
        }
        val count = minOf(remaining, limit - 2)
        remaining -= count
        return byteArrayOf(kind.toByte()) + data.readByteArray(count.toLong())
    }

    override fun close() = channel.close()
}
