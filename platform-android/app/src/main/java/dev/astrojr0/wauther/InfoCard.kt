package dev.astrojr0.wauther

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Visibility
import androidx.compose.material.icons.rounded.VisibilityOff
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalTextStyle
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
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.lerp as lerpColor
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextGeometricTransform
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.lerp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.util.lerp
import kotlin.math.roundToInt
import uniffi.wauther_ffi.Entry

class Held(val name: String, val from: Rect, val top: Dp, val bottom: Dp)

private val CardHeight = 210.dp

// the held row grows into this card and settles at the middle of the screen... wherever the row was
@Composable
fun InfoCard(
    held: Held,
    entry: Entry,
    now: Long,
    closing: Boolean,
    rootHeight: Float,
    onDelete: () -> Unit,
    onClosed: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    val density = LocalDensity.current
    var started by remember { mutableStateOf(false) }
    var reveal by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) { started = true }

    val p by animateFloatAsState(
        targetValue = if (started && !closing) 1f else 0f,
        animationSpec = tween(MorphMs, easing = Emphasized),
        finishedListener = { if (it == 0f && closing) onClosed() },
        label = "card",
    )

    val cardHeight = with(density) { CardHeight.toPx() }
    val top = lerp(held.from.top, (rootHeight - cardHeight) / 2f, p)
    val height = lerp(held.from.height, cardHeight, p)
    val topR = lerp(held.top, 28.dp, p)
    val bottomR = lerp(held.bottom, 28.dp, p)
    val shape = RoundedCornerShape(topR, topR, bottomR, bottomR)
    val faceAlpha = (1f - p / 0.35f).coerceIn(0f, 1f)
    val infoAlpha = ((p - 0.35f) / 0.4f).coerceIn(0f, 1f)

    Box(
        Modifier
            .offset { IntOffset(held.from.left.roundToInt(), top.roundToInt()) }
            .size(with(density) { held.from.width.toDp() }, with(density) { height.toDp() })
            .shadow(16.dp * p, shape)
            .clip(shape)
            .background(lerpColor(colors.surfaceContainer, colors.surfaceContainerHigh, p))
            .pointerInput(Unit) { detectTapGestures { } },
    ) {
        KeyFace(
            entry,
            now,
            Modifier
                .fillMaxWidth()
                .wrapContentHeight(Alignment.Top, unbounded = true)
                .height(RowHeight)
                .graphicsLayer { alpha = faceAlpha },
        )

        Column(
            Modifier
                .fillMaxWidth()
                .wrapContentHeight(Alignment.Top, unbounded = true)
                .height(CardHeight)
                .graphicsLayer { alpha = infoAlpha }
                .padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            SelectionContainer {
                Text(
                    entry.name,
                    modifier = Modifier.padding(horizontal = 4.dp),
                    color = colors.onSurface,
                    fontSize = 21.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }

            KeyBox(
                secret = entry.secret,
                reveal = reveal,
                onToggleReveal = { reveal = !reveal },
                modifier = Modifier.fillMaxWidth(),
            )

            Spacer(Modifier.weight(1f))

            Row(
                Modifier
                    .fillMaxWidth()
                    .height(56.dp)
                    .clip(RoundedCornerShape(28.dp))
                    .background(colors.error)
                    .clickable(onClick = onDelete),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.Center,
            ) {
                Icon(Icons.Rounded.Delete, contentDescription = null, tint = colors.onError, modifier = Modifier.size(22.dp))
                Spacer(Modifier.width(10.dp))
                Text("Delete", color = colors.onError, fontSize = 19.sp)
            }
        }
    }
}

@Composable
private fun KeyBox(secret: String, reveal: Boolean, onToggleReveal: () -> Unit, modifier: Modifier = Modifier) {
    val colors = MaterialTheme.colorScheme
    Row(
        modifier
            .height(52.dp)
            .clip(RoundedCornerShape(16.dp))
            .background(colors.surfaceContainerHighest)
            .padding(start = 16.dp, end = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        SelectionContainer(Modifier.weight(1f)) {
            Text(
                if (reveal) secret else "•".repeat(secret.length),
                color = colors.onSurfaceVariant,
                style = LocalTextStyle.current.copy(
                    fontFamily = FontFamily.Monospace,
                    fontSize = 14.sp,
                    letterSpacing = 0.04.em,
                    textGeometricTransform = TextGeometricTransform(scaleX = 1f),
                ),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        Box(
            Modifier
                .size(40.dp)
                .clip(CircleShape)
                .clickable { onToggleReveal() },
            contentAlignment = Alignment.Center,
        ) {
            Icon(
                if (reveal) Icons.Rounded.VisibilityOff else Icons.Rounded.Visibility,
                contentDescription = if (reveal) "Hide key" else "Show key",
                tint = colors.onSurfaceVariant,
            )
        }
    }
}