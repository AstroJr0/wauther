package dev.astrojr0.wauther

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.ContentCopy
import androidx.compose.material.icons.outlined.Delete
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.blur
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlin.math.abs
import kotlin.math.roundToInt
import kotlinx.coroutines.launch
import uniffi.wauther_ffi.Entry

private val RowHeight = 56.dp
private val Thresh = 88.dp
private const val WARN_MS = 5000L

// tap copies the key; swipe right copies the code, swipe left deletes; a hold opens the menu
@Composable
fun KeyRow(
    entry: Entry,
    now: Long,
    topRadius: Dp,
    bottomRadius: Dp,
    appear: Boolean,
    dimmed: Boolean,
    onSwipe: (Float) -> Unit,
    onCopyKey: () -> Unit,
    onCopyCode: () -> Unit,
    onDelete: () -> Unit,
    onMenu: (Offset) -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = MaterialTheme.colorScheme
    val scope = rememberCoroutineScope()
    val thresh = with(LocalDensity.current) { Thresh.toPx() }
    val offset = remember { Animatable(0f) }
    val height = remember { Animatable(if (appear) 0f else 1f) }
    var width by remember { mutableFloatStateOf(0f) }
    var origin by remember { mutableStateOf(Offset.Zero) }
    val bounce = spring<Float>(dampingRatio = 0.45f, stiffness = 260f)

    val swipe by rememberUpdatedState(onSwipe)
    val copyKey by rememberUpdatedState(onCopyKey)
    val copyCode by rememberUpdatedState(onCopyCode)
    val delete by rememberUpdatedState(onDelete)
    val menu by rememberUpdatedState(onMenu)

    LaunchedEffect(appear) {
        if (appear) height.animateTo(1f, tween(240))
    }
    LaunchedEffect(Unit) {
        snapshotFlow { (abs(offset.value) / thresh).coerceAtMost(1f) }.collect { swipe(it) }
    }

    val shape = RoundedCornerShape(
        topStart = topRadius,
        topEnd = topRadius,
        bottomEnd = bottomRadius,
        bottomStart = bottomRadius,
    )

    Box(
        modifier
            .fillMaxWidth()
            .height(RowHeight * height.value)
            .clip(RectangleShape)
            .blur(if (dimmed) 6.dp else 0.dp)
            .graphicsLayer { alpha = if (dimmed) 0.5f else 1f }
            .onSizeChanged { width = it.width.toFloat() }
            .onGloballyPositioned { origin = it.positionInRoot() },
    ) {
        Box(
            Modifier
                .fillMaxWidth()
                .wrapContentHeight(Alignment.Top, unbounded = true)
                .height(RowHeight),
        ) {
            Pill(offset.value)

            Row(
                Modifier
                    .fillMaxSize()
                    .pointerInput(Unit) {
                        detectTapGestures(
                            onTap = { copyKey() },
                            onLongPress = { menu(Offset(origin.x + it.x, origin.y)) },
                        )
                    }
                    .pointerInput(Unit) {
                        detectHorizontalDragGestures(
                            onDragEnd = {
                                val x = offset.value
                                scope.launch {
                                    when {
                                        x > thresh -> {
                                            copyCode()
                                            offset.animateTo(0f, bounce)
                                        }
                                        x < -thresh -> {
                                            offset.animateTo(-width * 1.05f, tween(180))
                                            height.animateTo(0f, tween(240))
                                            delete()
                                        }
                                        else -> offset.animateTo(0f, bounce)
                                    }
                                }
                            },
                            onDragCancel = { scope.launch { offset.animateTo(0f, bounce) } },
                        ) { change, delta ->
                            change.consume()
                            scope.launch { offset.snapTo(offset.value + delta) }
                        }
                    }
                    .offset { IntOffset(offset.value.roundToInt(), 0) }
                    .clip(shape)
                    .background(colors.surfaceContainer)
                    .padding(horizontal = 16.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(14.dp),
            ) {
                Text(
                    entry.name,
                    modifier = Modifier.weight(1f),
                    color = colors.onSurface,
                    fontSize = 16.sp,
                    maxLines = 1,
                )
                val left = entry.expires.toLong() - now
                val urgent = left <= WARN_MS
                val accent = if (urgent) colors.error else colors.primary
                Text(
                    if (entry.valid) group(entry.code) else "invalid",
                    color = if (entry.valid) accent else colors.error,
                    fontFamily = FontFamily.Monospace,
                    fontWeight = FontWeight.Bold,
                    fontSize = 22.sp,
                )
                Pie(
                    fraction = (left.toFloat() / (entry.period.toLong() * 1000f)).coerceIn(0f, 1f),
                    color = accent,
                    track = if (urgent) colors.error.copy(alpha = 0.2f) else colors.outlineVariant,
                )
            }
        }
    }
}

// the swipe indicator: a rounded pill as wide as the row has moved, minus a 4dp inset each side
@Composable
private fun Pill(x: Float) {
    val colors = MaterialTheme.colorScheme
    val density = LocalDensity.current
    if (x == 0f) return
    val right = x > 0f
    val width = with(density) { abs(x).toDp() } - 8.dp
    if (width <= 0.dp) return
    Box(
        Modifier
            .fillMaxSize()
            .padding(4.dp),
        contentAlignment = if (right) Alignment.CenterStart else Alignment.CenterEnd,
    ) {
        Box(
            Modifier
                .width(width)
                .fillMaxSize()
                .clip(RoundedCornerShape(20.dp))
                .background(if (right) colors.primary else colors.error),
            contentAlignment = Alignment.Center,
        ) {
            if (width >= 28.dp) {
                Icon(
                    if (right) Icons.Outlined.ContentCopy else Icons.Outlined.Delete,
                    contentDescription = null,
                    tint = if (right) colors.onPrimary else colors.onError,
                )
            }
        }
    }
}

@Composable
private fun Pie(fraction: Float, color: Color, track: Color) {
    Canvas(Modifier.size(22.dp)) {
        drawCircle(track)
        drawArc(
            color = color,
            startAngle = -90f,
            sweepAngle = 360f * fraction,
            useCenter = true,
        )
    }
}

private fun group(code: String): String {
    val half = code.length / 2
    return code.take(half) + " " + code.drop(half)
}
