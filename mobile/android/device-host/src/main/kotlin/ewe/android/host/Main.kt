package ewe.android.host

import java.io.DataInputStream
import java.io.DataOutputStream
import java.io.EOFException
import java.nio.file.Path

/** Run the same adapter that the embedded Rust host calls. */
fun main(args: Array<String>) {
    if (args.firstOrNull() == "inspect-window") {
        require(args.size >= 9) {
            "Expected report limit, ADB host and port, serial, timeout, package, PNG path or dash, and names"
        }
        BridgeSession(args[1].toInt()).use { session ->
            session.connect("server", args[2], args[3].toInt(), args[4], args[5].toInt())
            val png = args[7].takeUnless { it == "-" }?.let { Path.of(it) }
            println(session.inspectWindow(args[6], args.drop(8).toSet(), png).json())
        }
        return
    }
    if (args.firstOrNull() == "inspect-control-tree") {
        require(args.size == 8) {
            "Expected report limit, ADB host and port, serial, timeout, package, and PNG path or dash"
        }
        BridgeSession(args[1].toInt()).use { session ->
            session.connect("server", args[2], args[3].toInt(), args[4], args[5].toInt())
            val png = args[7].takeUnless { it == "-" }?.let { Path.of(it) }
            println(session.inspectControlTree(args[6], png).json())
        }
        return
    }
    val limit = args.single().toInt()
    val input = DataInputStream(System.`in`.buffered())
    val output = DataOutputStream(System.out.buffered())
    BridgeSession(limit).use { session ->
        while (true) {
            val first = input.read()
            if (first == -1) return
            val size = (first shl 24) or (input.readUnsignedByte() shl 16) or
                (input.readUnsignedByte() shl 8) or input.readUnsignedByte()
            if (size !in 1..limit) throw EOFException("Invalid device request length")
            val bytes = ByteArray(size)
            input.readFully(bytes)
            val response = session.exchange(bytes)
            output.writeInt(response.size)
            output.write(response)
            output.flush()
        }
    }
}
