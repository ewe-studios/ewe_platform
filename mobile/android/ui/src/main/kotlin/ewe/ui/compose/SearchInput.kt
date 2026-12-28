package ewe.ui.compose

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SearchBarDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import ewe.ui.EventId
import ewe.ui.PropId
import ewe.ui.runtime.EventBridge
import ewe.ui.runtime.NodeRecord
import io.github.ewe_studios.ui.ui.R
import kotlinx.coroutines.delay

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun SearchInput(record: NodeRecord, bridge: EventBridge, modifier: Modifier, enabled: Boolean) {
    val initial = record.props[PropId.VALUE]?.label.orEmpty()
    val classes = record.props[PropId.UTILITY_CLASSES]?.label?.split(' ').orEmpty()
    val isEmbeddedSearch = "kit-combo-search" in classes || "select-search-input" in classes
    val currentRecord by rememberUpdatedState(record)
    val currentBridge by rememberUpdatedState(bridge)
    var query by remember(record.renderIdentity) { mutableStateOf(initial) }
    var lastDispatched by remember(record.renderIdentity) { mutableStateOf(initial) }
    val inFlight = remember(record.renderIdentity) { mutableStateListOf<String>() }
    LaunchedEffect(initial) {
        val ackIndex = inFlight.indexOf(initial)
        if (ackIndex >= 0) {
            repeat(ackIndex + 1) { inFlight.removeAt(0) }
        } else if (initial != query) {
            query = initial
            lastDispatched = initial
            inFlight.clear()
        }
    }
    LaunchedEffect(query) {
        if (query != lastDispatched) {
            delay(150L)
            lastDispatched = query
            inFlight.add(query)
            currentBridge.send(EventId.CHANGE, currentRecord.id, query)
        }
    }
    val focus = LocalFocusManager.current
    val change: (String) -> Unit = { query = it }
    val submit: () -> Unit = {
        if (query != lastDispatched) {
            lastDispatched = query
            inFlight.add(query)
            currentBridge.send(EventId.CHANGE, currentRecord.id, query)
        }
        currentBridge.send(EventId.SUBMIT, currentRecord.id, query)
        focus.clearFocus()
    }
    val placeholderText = record.props[PropId.PLACEHOLDER]?.label.orEmpty()
    if (isEmbeddedSearch) {
        val textColor = if (enabled) {
            MaterialTheme.colorScheme.onSurface
        } else {
            MaterialTheme.colorScheme.onSurface.copy(alpha = 0.5f)
        }
        val textStyle = MaterialTheme.typography.bodyMedium.copy(color = textColor)
        BasicTextField(
            value = query,
            onValueChange = change,
            modifier = modifier
                .fillMaxWidth()
                .defaultMinSize(minHeight = 40.dp),
            enabled = enabled,
            singleLine = true,
            textStyle = textStyle,
            cursorBrush = SolidColor(MaterialTheme.colorScheme.primary),
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
            keyboardActions = KeyboardActions(onSearch = { submit() }),
            decorationBox = { innerTextField ->
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(vertical = 8.dp),
                    contentAlignment = Alignment.CenterStart,
                ) {
                    if (query.isEmpty() && placeholderText.isNotEmpty()) {
                        Text(
                            text = placeholderText,
                            style = textStyle.copy(color = MaterialTheme.colorScheme.onSurfaceVariant),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    innerTextField()
                }
            },
        )
        return
    }
    val container = SearchBarDefaults.colors().containerColor
    TextField(
        value = query,
        onValueChange = change,
        singleLine = true,
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
        keyboardActions = KeyboardActions(onSearch = { submit() }),
        modifier = modifier.fillMaxWidth().padding(vertical = 8.dp),
        shape = SearchBarDefaults.inputFieldShape,
        colors = TextFieldDefaults.colors(
            focusedContainerColor = container,
            unfocusedContainerColor = container,
            disabledContainerColor = container,
            focusedIndicatorColor = Color.Transparent,
            unfocusedIndicatorColor = Color.Transparent,
            disabledIndicatorColor = Color.Transparent,
        ),
        enabled = enabled,
        placeholder = { Text(placeholderText) },
        leadingIcon = { Icon(painterResource(R.drawable.ewe_search), contentDescription = null) },
        trailingIcon = if (query.isEmpty()) null else {
            {
                IconButton(onClick = { change("") }, enabled = enabled) {
                    Icon(painterResource(R.drawable.ewe_clear), stringResource(R.string.ewe_clear_search))
                }
            }
        },
    )
}
