package ewe.ui.runtime

import androidx.compose.runtime.*
import ewe.ui.NodeKind

sealed interface Property {
    val label: String

    data class Length(val number: Float, val unit: UByte) : Property {
        override val label: String
            get() {
                val value = if (number % 1f == 0f) number.toLong().toString() else number.toString()
                return when (unit.toInt()) {
                    0 -> "${value}pt"
                    1 -> "${value}%"
                    else -> "auto"
                }
            }
    }

    data class Color(val token: UInt) : Property {
        override val label = "color:$token"
    }

    data class Font(val token: UInt) : Property {
        override val label = "font:$token"
    }

    data class Align(override val label: String) : Property

    data class Axis(override val label: String) : Property

    data class Flag(val value: Boolean) : Property {
        override val label = value.toString()
    }

    data class Text(override val label: String) : Property

    data class Drawing(val spec: DrawingSpec) : Property {
        override val label: String
            get() = spec.toAttribute()
    }
}

sealed interface DrawingStep {
    data class Move(val x: Float, val y: Float) : DrawingStep

    data class Line(val x: Float, val y: Float) : DrawingStep

    data class Cubic(
        val controlX: Float,
        val controlY: Float,
        val nextControlX: Float,
        val nextControlY: Float,
        val x: Float,
        val y: Float,
    ) : DrawingStep

    data object Close : DrawingStep
}

data class DrawingMarkSpec(
    val name: String,
    val colorRgba: UInt,
    val strokeWidth: Float,
    val commands: List<DrawingStep>,
)

data class DrawingSpec(
    val fit: UByte,
    val marks: List<DrawingMarkSpec>,
) {
    fun toAttribute(): String = buildString {
        append(if (fit == ewe.ui.DrawingFit.Contain) "contain" else "stretch")
        for (mark in marks) {
            append('\n')
            append(mark.name)
            append(' ')
            append(mark.colorRgba.toString(16).padStart(8, '0'))
            append(' ')
            append(mark.strokeWidth)
            for (cmd in mark.commands) {
                when (cmd) {
                    is DrawingStep.Move -> append(" M ${cmd.x} ${cmd.y}")
                    is DrawingStep.Line -> append(" L ${cmd.x} ${cmd.y}")
                    is DrawingStep.Cubic ->
                        append(" C ${cmd.controlX} ${cmd.controlY} ${cmd.nextControlX} ${cmd.nextControlY} ${cmd.x} ${cmd.y}")
                    DrawingStep.Close -> append(" Z")
                }
            }
        }
    }
}

data class LiveSpec(
    val kind: UByte,
    val stream: ULong,
    val transport: UByte,
    val endpoint: String,
    val resume: ULong,
    val shared: Boolean? = null,
    val keepAlive: Boolean = false,
)

data class WebViewSpec(val parent: UInt, val url: String)

class NodeRecord(val id: UInt, initialKind: UShort = NodeKind.UNKNOWN) {
    var kind by mutableStateOf(initialKind)
    var text by mutableStateOf<String?>(null)
    val props = mutableStateMapOf<UShort, Property>()
    val children = mutableStateListOf<UInt>()
    val actions = mutableStateMapOf<UShort, String>()
    private var stateBytes = byteArrayOf()
    var state: ByteArray
        get() = stateBytes.copyOf()
        internal set(value) {
            stateBytes = value.copyOf()
        }

    var parent: UInt? = null
        internal set

    var live by mutableStateOf<LiveSpec?>(null)
    var webView by mutableStateOf<WebViewSpec?>(null)
    var behaviours by mutableStateOf(emptySet<String>())
}
