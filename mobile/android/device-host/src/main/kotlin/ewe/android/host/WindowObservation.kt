package ewe.android.host

import java.io.IOException
import java.io.InputStream
import javax.xml.stream.XMLInputFactory
import javax.xml.stream.XMLStreamConstants
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

/** Bounds in pixels from the origin of the display. */
data class ScreenBounds(val x: Int, val y: Int, val width: Int, val height: Int)

/** Text and bounds from one accessibility node. */
data class WindowElement(val text: String, val bounds: ScreenBounds)

/** Named nodes from one focused Android window. */
data class WindowObservation(val window: String, val elements: Map<String, WindowElement>) {
    internal fun json(): JsonObject = buildJsonObject {
        put("window", window)
        put("elements", buildJsonObject {
            for ((name, element) in elements.toSortedMap()) {
                put(name, buildJsonObject {
                    put("text", element.text)
                    put("bounds", buildJsonObject {
                        put("x", element.bounds.x)
                        put("y", element.bounds.y)
                        put("width", element.bounds.width)
                        put("height", element.bounds.height)
                    })
                })
            }
        })
    }
}

internal fun focusedWindow(report: String, packageName: String): String {
    val focus = Regex("""mCurrentFocus=Window\{([\da-fA-F]+) u\d+ ${Regex.escape(packageName)}/""")
    val display = Regex("""\s*Display: mDisplayId=(\d+)\b""")
    val primary = report.lineSequence()
        .dropWhile { display.find(it)?.groupValues?.get(1) != "0" }
        .drop(1)
        .takeWhile { display.find(it) == null }
    return primary.firstNotNullOfOrNull { focus.find(it)?.groupValues?.get(1) }
        ?: throw IOException("The selected Android application is not focused on the primary display")
}

private val bounds = Regex("""\[(-?\d+),(-?\d+)]\[(-?\d+),(-?\d+)]""")

internal fun readWindowElements(
    xml: InputStream,
    packageName: String,
    names: Set<String>,
): Map<String, WindowElement> {
    val reader = XMLInputFactory.newFactory().apply {
        setProperty(XMLInputFactory.SUPPORT_DTD, false)
        setProperty(XMLInputFactory.IS_SUPPORTING_EXTERNAL_ENTITIES, false)
    }.createXMLStreamReader(xml)
    try {
        val elements = mutableMapOf<String, WindowElement>()
        while (reader.hasNext()) {
            if (reader.next() != XMLStreamConstants.START_ELEMENT || reader.localName != "node") continue
            if (reader.getAttributeValue(null, "package") != packageName) continue
            if (reader.getAttributeValue(null, "visible-to-user") == "false") continue
            val id = reader.getAttributeValue(null, "resource-id") ?: continue
            val name = id.substringAfterLast('/')
            if (name !in names) continue
            val rect = bounds.matchEntire(reader.getAttributeValue(null, "bounds").orEmpty())
                ?: throw IOException("Invalid Android accessibility bounds for $name")
            val (x, y, right, bottom) = rect.groupValues.drop(1).map(String::toInt)
            if (right <= x || bottom <= y) continue
            val position = ScreenBounds(x, y, Math.subtractExact(right, x), Math.subtractExact(bottom, y))
            val text = reader.getAttributeValue(null, "text").orEmpty()
            if (elements.putIfAbsent(name, WindowElement(text, position)) != null) {
                throw IOException("More than one Android accessibility node has the name $name")
            }
        }
        return elements
    } finally {
        reader.close()
    }
}
