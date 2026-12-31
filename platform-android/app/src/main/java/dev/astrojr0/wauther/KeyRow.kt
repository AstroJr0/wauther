package dev.astrojr0.wauther

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.background
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.wauther_ffi.Entry

val RowHeight = 88.dp
private const val WARN_MS = 5000L

// A tap copies the code/totp and a hold lifts the row into the info card and the slot closes up
// after that, it reopens when the card lands
@OptIn(ExperimentalFoundationApi::class)
@Composable
fun KeyRow(
    entry: Entry,
    now: Long,
    topRadius: Dp,
    bottomRadius: Dp,
    appear: Boolean,
    hidden: Boolean,
    onCopy: () -> Unit,
    onHold: (Rect) -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = MaterialTheme.colorScheme
    val height = remember { Animatable(if (appear) 0f else 1f) }
    var bounds by remember { mutableStateOf(Rect.Zero) }
    val source = remember { MutableInteractionSource() }
    val pressed by source.collectIsPressedAsState()
    val scale by animateFloatAsState(if (pressed) 0.98f else 1f, tween(160), label = "press")
    val alpha by animateFloatAsState(
        if (hidden) 0f else 1f,
        tween(160, delayMillis = if (hidden) 0 else 180),
        label = "hide",
    )
    val shape = RoundedCornerShape(topRadius, topRadius, bottomRadius, bottomRadius)

    LaunchedEffect(appear, hidden) {
        val spec = if (appear && !hidden) tween<Float>(240) else tween(MorphMs, easing = Emphasized)
        height.animateTo(if (hidden) 0f else 1f, spec)
    }

    Box(
        modifier
            .fillMaxWidth()
            .height(RowHeight * height.value)
            .clipToBounds()
            .onGloballyPositioned { bounds = it.boundsInRoot() },
    ) {
        Box(
            Modifier
                .fillMaxWidth()
                .wrapContentHeight(Alignment.Top, unbounded = true)
                .height(RowHeight),
        ) {
            KeyFace(
                entry,
                now,
                Modifier
                    .fillMaxSize()
                    .graphicsLayer {
                        this.alpha = alpha
                        scaleX = scale
                        scaleY = scale
                    }
                    .clip(shape)
                    .background(colors.surfaceContainer)
                    .combinedClickable(
                        interactionSource = source,
                        indication = LocalIndication.current,
                        enabled = !hidden,
                        onLongClick = { onHold(bounds) },
                        onClick = onCopy,
                    ),
            )
        }
    }
}

// the name sits on top, the code below it and the countdown pie on the right; the row and the face of the info card share it
@Composable
fun KeyFace(entry: Entry, now: Long, modifier: Modifier = Modifier) {
    val colors = MaterialTheme.colorScheme
    val left = entry.expires.toLong() - now
    val urgent = left <= WARN_MS
    val accent = if (urgent) colors.error else colors.primary

    Row(
        modifier.padding(horizontal = 24.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                entry.name,
                color = colors.onSurfaceVariant,
                fontFamily = Brand,
                fontWeight = FontWeight.Light,
                fontSize = 16.sp,
                lineHeight = 20.sp,
                maxLines = 1,
                softWrap = false,
                overflow = TextOverflow.Ellipsis,
            )
            if (entry.valid) {
                Code(group(entry.code), accent)
            } else {
                Text("invalid", color = colors.error, fontFamily = Brand, fontWeight = FontWeight.Bold, fontSize = 34.sp)
            }
        }
        Pie(
            fraction = (left.toFloat() / (entry.period.toLong() * 1000f)).coerceIn(0f, 1f),
            color = accent,
            track = if (urgent) colors.error.copy(alpha = 0.2f) else colors.outlineVariant,
        )
    }
}

// the font's digits differ in width, so each one gets a fixed cell and the code does not jitter
@Composable
private fun Code(text: String, color: Color) {
    Row {
        text.forEach { c ->
            Box(Modifier.width(if (c == ' ') 15.dp else 24.dp), contentAlignment = Alignment.Center) {
                if (c != ' ') Text(c.toString(), color = color, fontFamily = Brand, fontWeight = FontWeight.Bold, fontSize = 34.sp, textAlign = TextAlign.Center, maxLines = 1, softWrap = false)
            }
        }
    }
}

@Composable
private fun Pie(fraction: Float, color: Color, track: Color) {
    Canvas(Modifier.size(28.dp)) {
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