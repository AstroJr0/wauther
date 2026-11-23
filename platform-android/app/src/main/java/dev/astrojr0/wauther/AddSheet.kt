package dev.astrojr0.wauther

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp

// slides in from the top; `onAdd` returns an error message, or null when the key was saved
@Composable
fun AddSheet(
    onClose: () -> Unit,
    onAdd: (fromUri: Boolean, name: String, key: String) -> String?,
) {
    val colors = MaterialTheme.colorScheme
    var tab by remember { mutableIntStateOf(0) }
    var name by remember { mutableStateOf("") }
    var key by remember { mutableStateOf("") }
    var uri by remember { mutableStateOf("") }
    var error by remember { mutableStateOf("") }
    val focus = remember { FocusRequester() }

    LaunchedEffect(Unit) { focus.requestFocus() }

    fun submit() {
        val problem = onAdd(tab == 1, name, if (tab == 1) uri else key)
        if (problem == null) onClose() else error = problem
    }

    Box(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(bottomStart = 24.dp, bottomEnd = 24.dp))
            .background(colors.surfaceContainerHigh),
    ) {
        Column(
            Modifier
                .align(Alignment.TopCenter)
                .widthIn(max = 560.dp)
                .statusBarsPadding()
                .padding(24.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Row(
                Modifier.padding(top = 4.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Box(
                    Modifier
                        .size(32.dp)
                        .clip(RoundedCornerShape(10.dp))
                        .background(colors.tertiaryContainer),
                    contentAlignment = Alignment.Center,
                ) {
                    Text("W", color = Color.White, fontSize = 20.sp)
                }
                Text("Auther", color = colors.onSurface, fontSize = 22.sp)
            }

            Text(
                "ADD A KEY",
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 6.dp),
                color = colors.onSurface,
                fontSize = 18.sp,
                letterSpacing = 0.14.em,
                textAlign = TextAlign.Center,
            )

            Tabs(tab) {
                tab = it
                error = ""
            }

            Field("Name", name, { name = it }, ImeAction.Next, submit = ::submit, modifier = Modifier.focusRequester(focus))
            if (tab == 0) {
                Field("Key", key, { key = it }, ImeAction.Done, mono = true, submit = ::submit)
            } else {
                Field("otpauth:// URI", uri, { uri = it }, ImeAction.Done, mono = true, submit = ::submit)
            }

            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(
                    error,
                    modifier = Modifier.weight(1f),
                    color = colors.error,
                    fontSize = 13.sp,
                )
                Button(
                    onClick = ::submit,
                    shape = RoundedCornerShape(50),
                ) {
                    Text("Add", fontSize = 15.sp)
                }
            }
        }

        Box(
            Modifier
                .align(Alignment.TopEnd)
                .size(44.dp)
                .clip(RoundedCornerShape(bottomStart = 16.dp))
                .background(colors.surfaceContainerHighest)
                .clickable(onClick = onClose),
            contentAlignment = Alignment.Center,
        ) {
            Icon(Icons.Outlined.Close, contentDescription = "Close", tint = colors.onSurface)
        }
    }
}

@Composable
private fun Tabs(selected: Int, onSelect: (Int) -> Unit) {
    val colors = MaterialTheme.colorScheme
    val position by animateFloatAsState(selected.toFloat(), tween(250), label = "tab")
    val primary = colors.primary

    Box(
        Modifier
            .fillMaxWidth()
            .height(40.dp),
    ) {
        Row(Modifier.fillMaxSize()) {
            listOf("Manually", "From URI").forEachIndexed { i, label ->
                Box(
                    Modifier
                        .weight(1f)
                        .height(34.dp)
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                        ) { onSelect(i) },
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        label,
                        color = if (selected == i) colors.primary else colors.onSurfaceVariant,
                        fontSize = 15.sp,
                    )
                }
            }
        }
        Box(
            Modifier
                .align(Alignment.BottomCenter)
                .fillMaxWidth()
                .height(1.dp)
                .background(colors.outlineVariant),
        )
        // the marker's slanted ends are 12% in at the top
        Canvas(Modifier.fillMaxSize()) {
            val w = 64.dp.toPx()
            val h = 6.dp.toPx()
            val cx = size.width * (0.25f + 0.5f * position)
            val y = size.height
            val path = Path().apply {
                moveTo(cx - w / 2, y)
                lineTo(cx - w / 2 + w * 0.12f, y - h)
                lineTo(cx + w / 2 - w * 0.12f, y - h)
                lineTo(cx + w / 2, y)
                close()
            }
            drawPath(path, primary)
        }
    }
}

@Composable
private fun Field(
    label: String,
    value: String,
    onChange: (String) -> Unit,
    ime: ImeAction,
    submit: () -> Unit,
    modifier: Modifier = Modifier,
    mono: Boolean = false,
) {
    val colors = MaterialTheme.colorScheme
    TextField(
        value = value,
        onValueChange = onChange,
        modifier = modifier.fillMaxWidth(),
        label = { Text(label) },
        singleLine = true,
        shape = RoundedCornerShape(12.dp),
        textStyle = LocalTextStyle.current.copy(
            fontFamily = if (mono) FontFamily.Monospace else FontFamily.Default,
        ),
        keyboardOptions = KeyboardOptions(
            capitalization = KeyboardCapitalization.None,
            autoCorrectEnabled = false,
            imeAction = ime,
        ),
        keyboardActions = KeyboardActions(onDone = { submit() }),
        colors = TextFieldDefaults.colors(
            focusedContainerColor = colors.surfaceContainerHighest,
            unfocusedContainerColor = colors.surfaceContainerHighest,
            focusedIndicatorColor = Color.Transparent,
            unfocusedIndicatorColor = Color.Transparent,
        ),
    )
}
