package dev.astrojr0.wauther

import android.app.Activity
import android.content.Context
import android.content.ContextWrapper
import android.os.Build
import android.view.WindowManager
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.wrapContentSize
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Visibility
import androidx.compose.material.icons.rounded.VisibilityOff
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.lerp as lerpColor
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextGeometricTransform
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.lerp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.util.lerp
import kotlin.math.roundToInt
import kotlinx.coroutines.delay

@OptIn(ExperimentalComposeUiApi::class)
// a round button in the corner that grows into a centred prompt; `onAdd` returns an error message, or null when saved
@Composable
fun AddPrompt(
    open: Boolean,
    enabled: Boolean,
    onOpen: () -> Unit,
    onClose: () -> Unit,
    onAdd: (fromUri: Boolean, name: String, key: String) -> String?,
) {
    val colors = MaterialTheme.colorScheme
    val density = LocalDensity.current
    val focus = remember { FocusRequester() }
    val keyboard = LocalSoftwareKeyboardController.current

    var tab by remember { mutableIntStateOf(0) }
    var name by remember { mutableStateOf("") }
    var key by remember { mutableStateOf("") }
    var uri by remember { mutableStateOf("") }
    var uriName by remember { mutableStateOf("") }
    var error by remember { mutableStateOf("") }
    // the key starts masked; the eye icon shows it while true
    var revealKey by remember { mutableStateOf(false) }
    var formHeight by remember { mutableFloatStateOf(with(density) { 400.dp.toPx() }) }

    val p by animateFloatAsState(if (open) 1f else 0f, tween(MorphMs, easing = Emphasized), label = "morph")

    // On Android 14+ the window is kept out of screenshots and recordings while the prompt is
    // open, so a typed or revealed key never shows up there. Older versions stay normal.
    val activity = LocalContext.current.findActivity()
    DisposableEffect(open) {
        val window = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) activity?.window else null
        if (window != null && open) window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        onDispose {
            if (window != null) window.clearFlags(WindowManager.LayoutParams.FLAG_SECURE)
        }
    }

    LaunchedEffect(open) {
        if (open) {
            delay(240)
            focus.requestFocus()
        } else {
            // clearFocus() throws here when the focused field is already leaving the tree
            keyboard?.hide()
            name = ""; key = ""; uri = ""; uriName = ""; error = ""; revealKey = false
        }
    }

    fun submit() {
        val fromUri = tab == 1
        val problem = onAdd(fromUri, if (fromUri) uriName else name, if (fromUri) uri else key)
        if (problem == null) {
            name = ""; key = ""; uri = ""; uriName = ""; error = ""
            onClose()
        } else {
            error = problem
        }
    }

    BoxWithConstraints(Modifier.fillMaxSize()) {
        val w = constraints.maxWidth.toFloat()
        val h = constraints.maxHeight.toFloat()
        val bars = WindowInsets.systemBars
        val margin = with(density) { 20.dp.toPx() }
        val fab = with(density) { 64.dp.toPx() }
        val openWidth = minOf(w - with(density) { 48.dp.toPx() }, with(density) { 360.dp.toPx() })

        val left = lerp(w - bars.getRight(density, LayoutDirection.Ltr) - margin - fab, (w - openWidth) / 2f, p)
        val top = lerp(
            h - bars.getBottom(density) - margin - fab,
            ((h - formHeight) / 2f).coerceAtLeast(with(density) { 24.dp.toPx() }),
            p,
        )
        val width = lerp(fab, openWidth, p)
        val height = lerp(fab, formHeight, p)
        val radius = lerp(32.dp, 28.dp, p)

        Box(
            Modifier
                .fillMaxSize()
                .background(colors.surface.copy(alpha = 0.72f * p))
                .then(
                    if (open) {
                        Modifier.clickable(interactionSource = remember { MutableInteractionSource() }, indication = null, onClick = onClose)
                    } else {
                        Modifier
                    },
                ),
        )

        Box(
            Modifier
                .offset { IntOffset(left.roundToInt(), top.roundToInt()) }
                .size(with(density) { width.toDp() }, with(density) { height.toDp() })
                .clip(RoundedCornerShape(radius))
                .background(lerpColor(colors.primaryContainer, colors.surfaceContainerHigh, p))
                .then(if (!open && enabled) Modifier.clickable(onClick = onOpen) else Modifier),
        ) {
            Icon(
                Icons.Rounded.Add,
                contentDescription = "Add a key",
                tint = colors.onPrimaryContainer,
                modifier = Modifier
                    .align(Alignment.Center)
                    .size(28.dp)
                    .graphicsLayer { alpha = (1f - p * 3f).coerceIn(0f, 1f) },
            )

            if (p > 0f || open) {
                Box(
                    Modifier
                        .wrapContentSize(Alignment.TopStart, unbounded = true)
                        .width(with(density) { openWidth.toDp() })
                        .onSizeChanged { formHeight = it.height.toFloat() }
                        .graphicsLayer { alpha = ((p - 0.35f) / 0.45f).coerceIn(0f, 1f) },
                ) {
                    Column(Modifier.padding(start = 24.dp, end = 24.dp, top = 28.dp, bottom = 24.dp)) {
                        Text(
                            "Add a Key",
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(start = 48.dp, end = 48.dp, top = 6.dp, bottom = 8.dp),
                            color = colors.onSurface,
                            fontSize = 17.sp,
                            letterSpacing = 0.02.em,
                            textAlign = TextAlign.Center,
                            maxLines = 1,
                            softWrap = false,
                        )

                        Tabs(tab) {
                            tab = it
                            error = ""
                            revealKey = false
                        }

                        Column(
                            Modifier.padding(top = 20.dp),
                            verticalArrangement = Arrangement.spacedBy(14.dp),
                        ) {
                            if (tab == 0) {
                                Field("Name", name, { name = it }, ImeAction.Next, ::submit, Modifier.focusRequester(focus), rise = true)
                                Field(
                                    "Key",
                                    key,
                                    { key = it },
                                    ImeAction.Done,
                                    ::submit,
                                    mono = true,
                                    secret = true,
                                    revealed = revealKey,
                                    onReveal = { revealKey = !revealKey },
                                )
                            } else {
                                Field("URI", uri, { uri = it }, ImeAction.Next, ::submit, Modifier.focusRequester(focus), mono = true, placeholder = "otpauth://totp/…")
                                Field("Name", uriName, { uriName = it }, ImeAction.Done, ::submit, rise = true, placeholder = "Taken from the URI if empty")
                            }
                        }

                        Text(
                            error,
                            modifier = Modifier
                                .fillMaxWidth()
                                .heightIn(min = 20.dp)
                                .padding(top = 12.dp),
                            color = colors.error,
                            fontSize = 14.sp,
                        )

                        Button(
                            onClick = ::submit,
                            modifier = Modifier
                                .align(Alignment.End)
                                .padding(top = 4.dp)
                                .width(96.dp)
                                .height(40.dp),
                            shape = RoundedCornerShape(20.dp),
                            contentPadding = PaddingValues(0.dp),
                        ) {
                            Text("Add", fontSize = 16.sp)
                        }
                    }

                    Box(
                        Modifier
                            .align(Alignment.TopEnd)
                            .padding(top = 12.dp, end = 12.dp)
                            .size(40.dp)
                            .clip(CircleShape)
                            .background(colors.surfaceContainerHighest)
                            .clickable(onClick = onClose),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(Icons.Rounded.Close, contentDescription = "Close", tint = colors.onSurface)
                    }
                }
            }
        }
    }
}

@Composable
private fun Tabs(selected: Int, onSelect: (Int) -> Unit) {
    val colors = MaterialTheme.colorScheme
    val position by animateFloatAsState(selected.toFloat(), tween(250, easing = Emphasized), label = "tab")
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
    rise: Boolean = false,
    placeholder: String = "",
    secret: Boolean = false,
    revealed: Boolean = false,
    onReveal: (() -> Unit)? = null,
) {
    val colors = MaterialTheme.colorScheme
    var focused by remember { mutableStateOf(false) }
    val ring by animateColorAsState(if (focused) colors.primary else Color.Transparent, tween(120), label = "ring")
    val base = if (mono) {
        LocalTextStyle.current.copy(
            fontFamily = FontFamily.Monospace,
            fontSize = 13.sp,
            textGeometricTransform = TextGeometricTransform(scaleX = 1f),
        )
    } else {
        LocalTextStyle.current
    }
    val shape = RoundedCornerShape(16.dp)

    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(label, color = colors.onSurfaceVariant, fontSize = 13.sp)
        BasicTextField(
            value = value,
            onValueChange = { if (it.length <= 64) onChange(it) },
            modifier = modifier
                .fillMaxWidth()
                .height(48.dp)
                .clip(shape)
                .background(colors.surfaceContainerHighest)
                .border(2.dp, ring, shape)
                .onFocusChanged { focused = it.isFocused },
            singleLine = true,
            visualTransformation = if (secret && !revealed) PasswordVisualTransformation() else VisualTransformation.None,
            textStyle = base.copy(color = if (rise) Color.Transparent else colors.onSurface),
            cursorBrush = SolidColor(colors.primary),
            keyboardOptions = KeyboardOptions(
                capitalization = KeyboardCapitalization.None,
                autoCorrectEnabled = false,
                keyboardType = if (secret) KeyboardType.Password else KeyboardType.Text,
                imeAction = ime,
            ),
            keyboardActions = KeyboardActions(onDone = { submit() }),
            decorationBox = { inner ->
                Row(
                    Modifier
                        .fillMaxSize()
                        .padding(start = 16.dp, end = if (secret) 8.dp else 16.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Box(Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                        if (value.isEmpty() && placeholder.isNotEmpty()) {
                            Text(placeholder, style = base, color = colors.outline, maxLines = 1)
                        }
                        if (rise) RiseText(value, base.copy(color = colors.onSurface))
                        inner()
                    }
                    if (secret && onReveal != null) {
                        Box(
                            Modifier
                                .size(40.dp)
                                .clip(CircleShape)
                                .clickable(onClick = onReveal),
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                if (revealed) Icons.Rounded.VisibilityOff else Icons.Rounded.Visibility,
                                contentDescription = if (revealed) "Hide key" else "Show key",
                                tint = colors.onSurfaceVariant,
                                modifier = Modifier.size(20.dp),
                            )
                        }
                    }
                }
            },
        )
    }
}

private class Last(var text: String = "")

// the hidden field types; this layer redraws it, and each new letter rises into place
@Composable
private fun RiseText(text: String, style: TextStyle) {
    val last = remember { Last() }
    val fresh = remember(text) { changed(last.text, text) }
    val stamp = remember(text) { System.nanoTime() }
    SideEffect { last.text = text }

    Row {
        text.forEachIndexed { i, c ->
            RiseChar(c, i in fresh, stamp, style)
        }
    }
}

@Composable
private fun RiseChar(c: Char, fresh: Boolean, stamp: Long, style: TextStyle) {
    // a new letter starts hidden, so it never flashes at its final spot before rising
    val shown = remember { Animatable(if (fresh) 0f else 1f) }
    LaunchedEffect(stamp) {
        if (fresh && shown.value == 1f) shown.snapTo(0f)
        shown.animateTo(1f, tween(200, easing = Emphasized))
    }
    Text(
        c.toString(),
        style = style,
        maxLines = 1,
        softWrap = false,
        modifier = Modifier.graphicsLayer {
            alpha = shown.value
            translationY = (1f - shown.value) * 12.dp.toPx()
        },
    )
}

private fun Context.findActivity(): Activity? {
    var current: Context = this
    while (current is ContextWrapper) {
        if (current is Activity) return current
        current = current.baseContext
    }
    return null
}

// the span of `next` that differs from `prev`, ignoring a shared start and end
private fun changed(prev: String, next: String): IntRange {
    var start = 0
    while (start < prev.length && start < next.length && prev[start] == next[start]) start++
    var end = 0
    while (end < prev.length - start && end < next.length - start && prev[prev.length - 1 - end] == next[next.length - 1 - end]) end++
    return start until next.length - end
}