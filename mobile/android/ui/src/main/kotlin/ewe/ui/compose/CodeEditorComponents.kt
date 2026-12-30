package ewe.ui.compose

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.OffsetMapping
import androidx.compose.ui.text.input.TransformedText
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import ewe.ui.EventId
import ewe.ui.PropId
import ewe.ui.runtime.EventBridge
import ewe.ui.runtime.NodeRecord

private val RUST_KEYWORDS = setOf(
    "as", "async", "await", "break", "const", "continue", "crate", "dyn",
    "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in",
    "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while",
)

internal fun highlightRustCode(source: String, dark: Boolean): AnnotatedString = buildAnnotatedString {
    append(source)
    val kwColor = if (dark) Color(0xFF97AAFF) else Color(0xFF2838AF)
    val tyColor = if (dark) Color(0xFFD3A6FF) else Color(0xFF7045A1)
    val strColor = if (dark) Color(0xFF99D18C) else Color(0xFF276D32)
    val numColor = if (dark) Color(0xFFFF9690) else Color(0xFFA9303B)
    val cmtColor = if (dark) Color(0xFF969AA4) else Color(0xFF6C7079)

    val len = source.length
    var i = 0
    while (i < len) {
        val ch = source[i]
        when {
            ch == '/' && i + 1 < len && source[i + 1] == '/' -> {
                val nl = source.indexOf('\n', i)
                val end = if (nl == -1) len else nl
                addStyle(SpanStyle(color = cmtColor), i, end)
                i = end
            }
            ch == '/' && i + 1 < len && source[i + 1] == '*' -> {
                var depth = 1
                var j = i + 2
                while (j + 1 < len && depth > 0) {
                    if (source[j] == '/' && source[j + 1] == '*') {
                        depth++
                        j += 2
                    } else if (source[j] == '*' && source[j + 1] == '/') {
                        depth--
                        j += 2
                    } else {
                        j++
                    }
                }
                val end = if (depth == 0) j else len
                addStyle(SpanStyle(color = cmtColor), i, end)
                i = end
            }
            ch == '"' -> {
                var j = i + 1
                var esc = false
                while (j < len) {
                    val c = source[j]
                    if (esc) {
                        esc = false
                    } else if (c == '\\') {
                        esc = true
                    } else if (c == '"') {
                        j++
                        break
                    }
                    j++
                }
                addStyle(SpanStyle(color = strColor), i, j)
                i = j
            }
            ch in '0'..'9' -> {
                var j = i + 1
                while (j < len && (source[j].isLetterOrDigit() || source[j] == '.' || source[j] == '_')) {
                    j++
                }
                addStyle(SpanStyle(color = numColor), i, j)
                i = j
            }
            ch.isLetter() || ch == '_' -> {
                var j = i + 1
                while (j < len && (source[j].isLetterOrDigit() || source[j] == '_')) {
                    j++
                }
                val word = source.substring(i, j)
                val color = when {
                    word in RUST_KEYWORDS -> kwColor
                    ch in 'A'..'Z' -> tyColor
                    else -> {
                        var k = j
                        while (k < len && (source[k] == ' ' || source[k] == '\t')) k++
                        if (k < len && source[k] == '(') kwColor else null
                    }
                }
                if (color != null) {
                    addStyle(SpanStyle(color = color), i, j)
                }
                i = j
            }
            else -> i++
        }
    }
}

private fun highlightEditorDecorations(
    source: String,
    classes: List<String>,
    dark: Boolean,
): AnnotatedString = buildAnnotatedString {
    append(source)
    for (cls in classes) {
        if (!cls.startsWith("editor-mark-")) continue
        val parts = cls.removePrefix("editor-mark-").split('-')
        if (parts.size < 3) continue
        val end = parts.last().toIntOrNull() ?: continue
        val start = parts[parts.size - 2].toIntOrNull() ?: continue
        if (start < 0 || end <= start || start >= source.length) continue
        val safeEnd = end.coerceAtMost(source.length)
        val role = parts.dropLast(2).joinToString("-")
        val style = when (role) {
            "notice" -> SpanStyle(
                color = if (dark) Color(0xFFFFA4AA) else Color(0xFFFF2C35),
                background = Color(0x33FFB000),
                fontWeight = FontWeight.Bold,
            )
            "color" -> SpanStyle(
                color = if (dark) Color(0xFF99D18C) else Color(0xFF00C950),
                fontWeight = FontWeight.Bold,
                fontStyle = FontStyle.Italic,
            )
            "italic" -> SpanStyle(
                color = if (dark) Color(0xFF6AE4FF) else Color(0xFF00B8EE),
                fontStyle = FontStyle.Italic,
            )
            "underline" -> SpanStyle(
                textDecoration = TextDecoration.Underline,
            )
            "fill" -> SpanStyle(
                background = if (dark) Color(0xFF454545) else Color(0xFFE5E5E5),
            )
            else -> null
        }
        if (style != null) {
            addStyle(style, start, safeEnd)
        }
    }
}

@Composable
internal fun CodeEditorControl(
    record: NodeRecord,
    bridge: EventBridge,
    formInputs: SheetInputs?,
    appearance: NodeAppearance,
    classes: List<String>,
    enabled: Boolean,
    modifier: Modifier,
) {
    val name = record.props[PropId.ID]?.label
    val serverValue = record.props[PropId.VALUE]?.label.orEmpty()
    val placeholderText = record.props[PropId.PLACEHOLDER]?.label.orEmpty()
    val readOnly = isTextAreaReadOnly(classes)
    val dark = isSystemInDarkTheme()
    val isRust = "editor-code-view" in classes
    val isDecorated = "editor-decorated-view" in classes

    var value by remember(record.renderIdentity, serverValue) {
        mutableStateOf(formInputs?.draft(name) ?: serverValue)
    }
    DisposableEffect(formInputs, record, serverValue) {
        formInputs?.fields?.set(record) { value }
        onDispose { formInputs?.fields?.remove(record) }
    }

    val fontSizeSp = when {
        "editor-font-11" in classes -> 11f
        "editor-font-16" in classes -> 16f
        "editor-font-20" in classes -> 20f
        else -> appearance.fontSize ?: 13f
    }
    val lineHeightSp = if (fontSizeSp >= 20f) 28f else 20f
    val surfaceBg = if (dark) Color(0xFF171717) else Color(0xFFFFFFFF)
    val borderColor = if (dark) Color(0xFF323236) else Color(0xFFDEDEDE)
    val gutterColor = if (dark) Color(0xFF969AA4) else Color(0xFF6C7079)
    val activeGutterColor = if (dark) Color(0xFFEEEEEE) else Color(0xFF252525)
    val activeLineBg = if (dark) Color(0xFF303036) else Color(0xFFF3F3F3)
    val inputColor = if (dark) Color(0xFFFAFAFA) else Color(0xFF18181B)

    val textStyle = TextStyle(
        color = if (enabled) inputColor else inputColor.copy(alpha = 0.5f),
        fontSize = fontSizeSp.sp,
        lineHeight = lineHeightSp.sp,
        fontFamily = FontFamily.Monospace,
    )

    val visualTransformation = remember(isRust, isDecorated, classes, dark) {
        VisualTransformation { text ->
            val annotated = when {
                isRust -> highlightRustCode(text.text, dark)
                isDecorated -> highlightEditorDecorations(text.text, classes, dark)
                else -> text
            }
            TransformedText(annotated, OffsetMapping.Identity)
        }
    }

    val lines = remember(value) { value.split('\n') }
    val shape = RoundedCornerShape(6.dp)

    Row(
        modifier = modifier
            .fillMaxWidth()
            .defaultMinSize(minHeight = (appearance.minHeight ?: 220f).dp)
            .clip(shape)
            .background(surfaceBg)
            .border(1.dp, borderColor, shape)
            .padding(vertical = 10.dp),
        verticalAlignment = Alignment.Top,
    ) {
        Column(
            modifier = Modifier
                .width(40.dp)
                .padding(end = 8.dp),
            horizontalAlignment = Alignment.End,
        ) {
            lines.forEachIndexed { idx, _ ->
                Text(
                    text = (idx + 1).toString(),
                    color = if (idx == 0) activeGutterColor else gutterColor,
                    fontSize = 12.sp,
                    lineHeight = lineHeightSp.sp,
                    fontFamily = FontFamily.Monospace,
                    textAlign = TextAlign.End,
                )
            }
        }
        Box(
            modifier = Modifier
                .weight(1f)
                .padding(end = 10.dp),
        ) {
            // Subtle active-line backdrop for line 1 matching Desktop GPUI initial state.
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .defaultMinSize(minHeight = lineHeightSp.dp)
                    .background(activeLineBg),
            )
            BasicTextField(
                value = value,
                onValueChange = {
                    if (!readOnly) {
                        value = it
                        formInputs?.setDraft(name, it)
                        bridge.send(EventId.CHANGE, record.id, it)
                    }
                },
                modifier = Modifier.fillMaxWidth(),
                enabled = enabled,
                readOnly = readOnly,
                singleLine = false,
                textStyle = textStyle,
                visualTransformation = visualTransformation,
                cursorBrush = SolidColor(MaterialTheme.colorScheme.primary),
                decorationBox = { innerTextField ->
                    if (value.isEmpty() && placeholderText.isNotEmpty()) {
                        Text(placeholderText, style = textStyle.copy(color = gutterColor))
                    }
                    innerTextField()
                },
            )
        }
    }
}
