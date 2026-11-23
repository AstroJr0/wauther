package dev.astrojr0.wauther

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBars
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.blur
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.lerp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import uniffi.wauther_ffi.Entry

private class Toast(val text: String, val undo: Boolean, val id: Int)

private const val R_END = 24
private const val R_MID = 6
private const val R_NEAR = 22

@Composable
fun WautherApp(model: KeysModel) {
    val context = LocalContext.current
    val colors = MaterialTheme.colorScheme
    val density = LocalDensity.current
    val screenWidth = with(density) { LocalConfiguration.current.screenWidthDp.dp.toPx() }

    var now by remember { mutableLongStateOf(System.currentTimeMillis()) }
    var menu by remember { mutableStateOf<MenuState?>(null) }
    var sheet by remember { mutableStateOf(false) }
    var swipe by remember { mutableStateOf(-1 to 0f) }
    var toast by remember { mutableStateOf<Toast?>(null) }
    var toastId by remember { mutableIntStateOf(0) }
    var lastToast by remember { mutableStateOf<Toast?>(null) }

    LaunchedEffect(Unit) {
        while (true) {
            now = System.currentTimeMillis()
            if (model.entries.any { it.expires.toLong() <= now }) model.refresh()
            delay(100)
        }
    }
    LaunchedEffect(toast) {
        val shown = toast ?: return@LaunchedEffect
        lastToast = shown
        delay(if (shown.undo) 8000 else 2400)
        toast = null
    }

    // a copy toast never replaces an Undo that is still waiting
    fun say(text: String, undo: Boolean = false) {
        if (!undo && toast?.undo == true) return
        toastId += 1
        toast = Toast(text, undo, toastId)
    }

    fun copyKey(entry: Entry) {
        context.copySecret(entry.secret)
        say("Copied key · ${entry.name}")
    }

    fun copyCode(entry: Entry) {
        context.copySecret(entry.code)
        say("Copied code · ${entry.name}")
    }

    BackHandler(enabled = menu != null || sheet) {
        if (menu != null) menu = null else sheet = false
    }

    val blurred = menu != null
    val entries = model.entries

    Box(
        Modifier
            .fillMaxSize()
            .background(colors.surface),
    ) {
        Box(
            Modifier
                .fillMaxSize()
                .windowInsetsPadding(WindowInsets.systemBars),
            contentAlignment = Alignment.TopCenter,
        ) {
            Column(
                Modifier
                    .widthIn(max = 560.dp)
                    .fillMaxSize(),
            ) {
                Header(Modifier.blur(if (blurred) 6.dp else 0.dp).alpha(if (blurred) 0.5f else 1f))

                Box(Modifier.weight(1f)) {
                    if (entries.isEmpty()) {
                        Column(
                            Modifier.align(Alignment.Center),
                            horizontalAlignment = Alignment.CenterHorizontally,
                        ) {
                            Text("No keys yet", color = colors.onSurface, fontSize = 20.sp)
                            Text("Tap + to add one", color = colors.outline, fontSize = 14.sp)
                        }
                    }
                    LazyColumn(
                        Modifier.fillMaxSize(),
                        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 96.dp),
                        verticalArrangement = Arrangement.spacedBy(3.dp),
                    ) {
                        itemsIndexed(entries, key = { _, entry -> entry.name }) { i, entry ->
                            val (swiped, progress) = swipe
                            val top = if (i == 0) R_END.dp else R_MID.dp
                            val bottom = if (i == entries.lastIndex) R_END.dp else R_MID.dp
                            KeyRow(
                                entry = entry,
                                now = now,
                                topRadius = if (i == swiped + 1) lerp(top, R_NEAR.dp, progress) else top,
                                bottomRadius = if (i == swiped - 1) lerp(bottom, R_NEAR.dp, progress) else bottom,
                                appear = model.grow == entry.name,
                                dimmed = menu != null && menu?.entry?.name != entry.name,
                                onSwipe = { p ->
                                    if (p > 0f) {
                                        swipe = i to p
                                    } else if (swipe.first == i) {
                                        swipe = -1 to 0f
                                    }
                                },
                                onCopyKey = { copyKey(entry) },
                                onCopyCode = { copyCode(entry) },
                                onDelete = {
                                    swipe = -1 to 0f
                                    if (model.remove(entry)) say("Deleted ${entry.name}", undo = true)
                                },
                                onMenu = { anchor ->
                                    val x = anchor.x.coerceIn(with(density) { 90.dp.toPx() }, screenWidth - with(density) { 90.dp.toPx() })
                                    menu = MenuState(entry, Offset(x, anchor.y))
                                },
                                modifier = Modifier.animateItem(),
                            )
                        }
                    }
                    Fade(Modifier.align(Alignment.TopCenter), top = true)
                    Fade(Modifier.align(Alignment.BottomCenter), top = false)
                }
            }

            AnimatedVisibility(
                visible = !sheet,
                modifier = Modifier.align(Alignment.BottomEnd),
                enter = fadeIn(tween(160)),
                exit = fadeOut(tween(160)),
            ) {
                Box(
                    Modifier
                        .blur(if (blurred) 6.dp else 0.dp)
                        .alpha(if (blurred) 0.5f else 1f)
                        .size(64.dp)
                        .clip(RoundedCornerShape(topStart = 20.dp))
                        .background(colors.primaryContainer)
                        .clickable { if (menu == null) sheet = true },
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(Icons.Outlined.Add, contentDescription = "Add a key", tint = colors.onPrimaryContainer, modifier = Modifier.size(28.dp))
                }
            }

            AnimatedVisibility(
                visible = toast != null,
                modifier = Modifier.align(Alignment.BottomStart),
                enter = fadeIn(tween(160)) + slideInVertically(tween(160)) { it / 4 },
                exit = fadeOut(tween(160)),
            ) {
                lastToast?.let { shown ->
                    ToastBar(
                        shown,
                        onUndo = {
                            if (model.undo()) toast = null
                        },
                    )
                }
            }
        }

        AnimatedVisibility(visible = sheet, enter = fadeIn(), exit = fadeOut()) {
            Box(
                Modifier
                    .fillMaxSize()
                    .background(Color.Black.copy(alpha = 0.4f))
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                    ) { sheet = false },
            )
        }
        AnimatedVisibility(
            visible = sheet,
            modifier = Modifier.align(Alignment.TopCenter),
            enter = slideInVertically(tween(260)) { -it },
            exit = slideOutVertically(tween(220)) { -it },
        ) {
            AddSheet(
                onClose = { sheet = false },
                onAdd = { fromUri, name, key ->
                    if (fromUri) model.addUri(key, name) else model.add(name, key)
                },
            )
        }

        menu?.let { state ->
            RadialMenu(
                state,
                onKey = { copyKey(state.entry); menu = null },
                onCode = { copyCode(state.entry); menu = null },
                onDelete = {
                    menu = null
                    if (model.remove(state.entry)) say("Deleted ${state.entry.name}", undo = true)
                },
                onDismiss = { menu = null },
            )
        }
    }
}

@Composable
private fun Header(modifier: Modifier) {
    val colors = MaterialTheme.colorScheme
    Row(
        modifier
            .fillMaxWidth()
            .padding(start = 16.dp, end = 16.dp, top = 20.dp, bottom = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        Box(
            Modifier
                .size(40.dp)
                .clip(RoundedCornerShape(12.dp))
                .background(colors.tertiaryContainer),
            contentAlignment = Alignment.Center,
        ) {
            Text("W", color = Color.White, fontSize = 26.sp)
            Text(
                "74",
                modifier = Modifier
                    .align(Alignment.BottomStart)
                    .padding(start = 5.dp, bottom = 4.dp)
                    .alpha(0.7f),
                color = Color.White,
                fontSize = 9.sp,
            )
        }
        Text("Auther", color = colors.onSurface, fontSize = 28.sp)
    }
}

@Composable
private fun Fade(modifier: Modifier, top: Boolean) {
    val surface = MaterialTheme.colorScheme.surface
    val colors = if (top) listOf(surface, Color.Transparent) else listOf(Color.Transparent, surface)
    Box(
        modifier
            .fillMaxWidth()
            .height(40.dp)
            .background(Brush.verticalGradient(colors)),
    )
}

@Composable
private fun ToastBar(toast: Toast, onUndo: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    Row(
        Modifier
            .padding(16.dp)
            .height(44.dp)
            .clip(RoundedCornerShape(12.dp))
            .background(colors.inverseSurface)
            .padding(start = 16.dp, end = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Text(toast.text, color = colors.inverseOnSurface, fontSize = 15.sp, maxLines = 1)
        if (toast.undo) {
            Text(
                "Undo",
                modifier = Modifier
                    .clip(RoundedCornerShape(8.dp))
                    .clickable(onClick = onUndo)
                    .padding(horizontal = 10.dp, vertical = 5.dp),
                color = colors.inversePrimary,
                fontSize = 15.sp,
            )
        }
    }
}
