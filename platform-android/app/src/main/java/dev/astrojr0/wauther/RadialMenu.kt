package dev.astrojr0.wauther

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.ContentCopy
import androidx.compose.material.icons.outlined.Delete
import androidx.compose.material.icons.outlined.VpnKey
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt
import uniffi.wauther_ffi.Entry

class MenuState(val entry: Entry, val anchor: Offset)

// three buttons fanned around the top edge of the held row: key, code, delete
@Composable
fun RadialMenu(
    state: MenuState,
    onKey: () -> Unit,
    onCode: () -> Unit,
    onDelete: () -> Unit,
    onDismiss: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    val flip = state.anchor.y < with(LocalDensity.current) { 150.dp.toPx() }
    val shift = if (flip) 56.dp else 0.dp
    val sign = if (flip) -1 else 1

    Box(
        Modifier
            .fillMaxSize()
            .pointerInput(Unit) { detectTapGestures { onDismiss() } },
    ) {
        MenuButton(state.anchor, 0.dp, 62.dp * -sign + shift, colors.secondaryContainer, colors.onSecondaryContainer, Icons.Outlined.VpnKey, onKey)
        MenuButton(state.anchor, (-62).dp, 30.dp * -sign + shift, colors.primary, colors.onPrimary, Icons.Outlined.ContentCopy, onCode)
        MenuButton(state.anchor, 62.dp, 30.dp * -sign + shift, colors.error, colors.onError, Icons.Outlined.Delete, onDelete)
    }
}

@Composable
private fun MenuButton(
    center: Offset,
    dx: Dp,
    dy: Dp,
    color: Color,
    tint: Color,
    icon: ImageVector,
    onClick: () -> Unit,
) {
    Box(
        Modifier
            .offset {
                IntOffset(
                    (center.x + dx.toPx() - 24.dp.toPx()).roundToInt(),
                    (center.y + dy.toPx() - 24.dp.toPx()).roundToInt(),
                )
            }
            .size(48.dp)
            .shadow(4.dp, CircleShape)
            .clip(CircleShape)
            .background(color)
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Icon(icon, contentDescription = null, tint = tint)
    }
}
