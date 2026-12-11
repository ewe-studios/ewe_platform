package ewe.android.host

import java.io.DataInputStream
import java.io.DataOutputStream
import java.io.EOFException

/** Run the same adapter that the embedded Rust host calls. */
fun main(args: Array<String>) {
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
