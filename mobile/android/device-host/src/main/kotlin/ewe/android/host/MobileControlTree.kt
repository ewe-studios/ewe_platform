package ewe.android.host

import java.io.InputStream
import javax.xml.stream.XMLInputFactory
import javax.xml.stream.XMLStreamConstants
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

/** Control action supported by a mobile device host. */
enum class MobileActionKind(val wireName: String) {
    CLICK("click"),
    TYPE_TEXT("type-text"),
    SCROLL("scroll"),
    TOGGLE("toggle"),
    ACTIVATE("activate"),
}

/** Accessibility bounds in window pixels. */
data class MobileControlBounds(
    val x: Double,
    val y: Double,
    val width: Double,
    val height: Double,
) {
    internal fun json(): JsonObject = buildJsonObject {
        put("x", x)
        put("y", y)
        put("width", width)
        put("height", height)
    }
}

/** One discovered control node in an Android accessibility hierarchy. */
data class MobileControlNode(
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
    val bounds: MobileControlBounds? = null,
    val supportedActions: List<MobileActionKind> = emptyList(),
) {
    /** Encode this node as a JavaScript Object Notation (JSON) object matching foundation_mobile. */
    fun json(): JsonObject {
        val isSensitive = sensitive || isSensitiveRole(role)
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

/** Complete Android control hierarchy matching foundation_mobile::inspection::MobileControlTree. */
data class MobileControlTree(
    val device: String = "android",
    val window: String,
    val scaleFactor: Double = 1.0,
    val nodes: List<MobileControlNode>,
    val focusOrder: List<String> = emptyList(),
) {
    /** Encode this control tree as a JSON object. */
    fun json(): JsonObject {
        val safeScale = if (scaleFactor.isFinite() && scaleFactor > 0.0) scaleFactor else 1.0
        return buildJsonObject {
            put("device", device)
            put("window", window)
            put("scale_factor", safeScale)
            put("nodes", JsonArray(nodes.map(MobileControlNode::json)))
            if (focusOrder.isNotEmpty()) {
                put("focus_order", JsonArray(focusOrder.map(::JsonPrimitive)))
            }
        }
    }
}

private val controlBoundsPattern = Regex("""\[(-?\d+),(-?\d+)]\[(-?\d+),(-?\d+)]""")
private val overrideDensityPattern = Regex("""Override density:\s*(\d+)""")
private val physicalDensityPattern = Regex("""Physical density:\s*(\d+)""")

/** Parse display scale factor from Android window manager density output. */
internal fun parseDisplayScaleFactor(densityReport: String): Double {
    val dpi = overrideDensityPattern.find(densityReport)?.groupValues?.get(1)?.toDoubleOrNull()
        ?: physicalDensityPattern.find(densityReport)?.groupValues?.get(1)?.toDoubleOrNull()
        ?: return 1.0
    return if (dpi.isFinite() && dpi > 0.0) dpi / 160.0 else 1.0
}

internal fun isSensitiveRole(role: String): Boolean {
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

/** Parse one Android UIAutomator XML dump into a structured mobile control tree. */
internal fun readControlTree(
    xml: InputStream,
    packageName: String,
    window: String,
    scaleFactor: Double = 1.0,
): MobileControlTree {
    val reader = XMLInputFactory.newFactory().apply {
        setProperty(XMLInputFactory.SUPPORT_DTD, false)
        setProperty(XMLInputFactory.IS_SUPPORTING_EXTERNAL_ENTITIES, false)
    }.createXMLStreamReader(xml)
    try {
        val nodes = mutableListOf<MobileControlNode>()
        val focusOrder = mutableListOf<String>()
        val stack = ArrayDeque<String?>()
        while (reader.hasNext()) {
            when (reader.next()) {
                XMLStreamConstants.START_ELEMENT -> {
                    if (reader.localName != "node") continue
                    val nodePackage = reader.getAttributeValue(null, "package")
                    if (nodePackage != packageName) {
                        stack.addLast(null)
                        continue
                    }
                    val parentId = stack.lastOrNull { it != null }
                    val nodeId = "node-${nodes.size}"
                    val role = reader.getAttributeValue(null, "class")
                        ?.takeIf { it.isNotBlank() }
                        ?: "android.view.View"
                    val isPassword = reader.getAttributeValue(null, "password") == "true"
                    val isSensitive = isPassword || isSensitiveRole(role)

                    val testTag = reader.getAttributeValue(null, "test-tag")
                        ?.takeIf { it.isNotBlank() }
                    val resourceId = reader.getAttributeValue(null, "resource-id")
                        ?.substringAfterLast('/')
                        ?.takeIf { it.isNotBlank() }
                    val authorId = testTag ?: resourceId

                    val contentDesc = reader.getAttributeValue(null, "content-desc")
                        ?.takeIf { it.isNotBlank() }
                    val rawText = reader.getAttributeValue(null, "text")
                        ?.takeIf { it.isNotBlank() }
                    val accessibleLabel = contentDesc ?: if (isSensitive) null else rawText

                    val enabled = parseOptionalBool(reader.getAttributeValue(null, "enabled"))
                    val selected = parseOptionalBool(reader.getAttributeValue(null, "selected"))
                    val checkable = reader.getAttributeValue(null, "checkable") == "true"
                    val rawChecked = parseOptionalBool(reader.getAttributeValue(null, "checked"))
                    val checked = if (checkable || rawChecked == true) rawChecked else null
                    val expanded = parseOptionalBool(reader.getAttributeValue(null, "expanded"))
                    val focused = parseOptionalBool(reader.getAttributeValue(null, "focused"))
                    val focusable = reader.getAttributeValue(null, "focusable") == "true"
                    val hidden = reader.getAttributeValue(null, "visible-to-user") == "false"

                    val editable = isEditableControl(
                        role = role,
                        editableAttr = reader.getAttributeValue(null, "editable"),
                    )
                    val value = if (isSensitive || !editable) null else rawText
                    val bounds = parseBounds(reader.getAttributeValue(null, "bounds"))
                    val actions = deriveSupportedActions(
                        clickable = reader.getAttributeValue(null, "clickable") == "true",
                        scrollable = reader.getAttributeValue(null, "scrollable") == "true",
                        checkable = checkable,
                        editable = editable,
                        focusable = focusable,
                        enabled = enabled != false,
                    )

                    nodes.add(
                        MobileControlNode(
                            id = nodeId,
                            parentId = parentId,
                            authorId = authorId,
                            accessibleLabel = accessibleLabel,
                            role = role,
                            enabled = enabled,
                            selected = selected,
                            checked = checked,
                            expanded = expanded,
                            focused = focused,
                            hidden = hidden,
                            sensitive = isSensitive,
                            value = value,
                            redactedValue = isSensitive,
                            bounds = bounds,
                            supportedActions = actions,
                        ),
                    )
                    if (!hidden && enabled != false && (focused == true || focusable)) {
                        focusOrder.add(nodeId)
                    }
                    stack.addLast(nodeId)
                }

                XMLStreamConstants.END_ELEMENT -> {
                    if (reader.localName == "node" && stack.isNotEmpty()) {
                        stack.removeLast()
                    }
                }
            }
        }
        val safeScale = if (scaleFactor.isFinite() && scaleFactor > 0.0) scaleFactor else 1.0
        return MobileControlTree(
            device = "android",
            window = window,
            scaleFactor = safeScale,
            nodes = nodes,
            focusOrder = focusOrder,
        )
    } finally {
        reader.close()
    }
}

private fun parseOptionalBool(raw: String?): Boolean? = when (raw) {
    "true" -> true
    "false" -> false
    else -> null
}

private fun parseBounds(raw: String?): MobileControlBounds? {
    val match = controlBoundsPattern.matchEntire(raw.orEmpty()) ?: return null
    val (x, y, right, bottom) = match.groupValues.drop(1).map(String::toInt)
    val width = right.toLong() - x.toLong()
    val height = bottom.toLong() - y.toLong()
    if (width < 0L || height < 0L) return null
    return MobileControlBounds(
        x = x.toDouble(),
        y = y.toDouble(),
        width = width.toDouble(),
        height = height.toDouble(),
    )
}

private fun isEditableControl(role: String, editableAttr: String?): Boolean {
    if (editableAttr == "true") return true
    val lower = role.lowercase()
    return lower.endsWith(".edittext") || lower.endsWith(".autocompletetextview")
}

private fun deriveSupportedActions(
    clickable: Boolean,
    scrollable: Boolean,
    checkable: Boolean,
    editable: Boolean,
    focusable: Boolean,
    enabled: Boolean,
): List<MobileActionKind> {
    if (!enabled) return emptyList()
    val actions = mutableListOf<MobileActionKind>()
    if (clickable) actions.add(MobileActionKind.CLICK)
    if (editable) actions.add(MobileActionKind.TYPE_TEXT)
    if (scrollable) actions.add(MobileActionKind.SCROLL)
    if (checkable) actions.add(MobileActionKind.TOGGLE)
    if (clickable && focusable) actions.add(MobileActionKind.ACTIVATE)
    return actions
}
