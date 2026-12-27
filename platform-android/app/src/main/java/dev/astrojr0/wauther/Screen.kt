package dev.astrojr0.wauther

import android.os.Build
import android.widget.Toast as AndroidToast
import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.foundation.Image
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
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBars
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import uniffi.wauther_ffi.Entry

private class Toast(val text: String, val id: Int)

private val FadeSize = 32.dp
private val RadiusEnd = 28.dp
private val RadiusMid = 6.dp

@Composable
fun WAutherApp(model: KeysModel) {
    val context = LocalContext.current
    val colors = MaterialTheme.colorScheme
    val entries = model.entries
    val listState = rememberLazyListState()

    var now by remember { mutableLongStateOf(System.currentTimeMillis()) }
    var held by remember { mutableStateOf<Held?>(null) }
    var closing by remember { mutableStateOf(false) }
    var deleting by remember { mutableStateOf(false) }
    var hidden by remember { mutableStateOf<String?>(null) }
    var sheet by remember { mutableStateOf(false) }
    var rootHeight by remember { mutableFloatStateOf(0f) }
    var toast by remember { mutableStateOf<Toast?>(null) }
    var toastId by remember { mutableIntStateOf(0) }
    var lastToast by remember { mutableStateOf<Toast?>(null) }

    LaunchedEffect(Unit) {
        while (true) {
            if (model.entries.isNotEmpty()) {
                now = System.currentTimeMillis()
                if (model.entries.any { it.expires.toLong() <= now }) model.refresh()
            }
            delay(100)
        }
    }
    LaunchedEffect(toast) {
        val shown = toast ?: return@LaunchedEffect
        lastToast = shown
        delay(8000)
        toast = null
    }
    LaunchedEffect(model.grow) {
        val at = model.entries.indexOfFirst { it.name == model.grow }
        if (at >= 0) listState.animateScrollToItem(at)
    }

    fun deleted(name: String) {
        toastId += 1
        toast = Toast("Deleted $name", toastId)
    }

    // Android 13+ shows its own clipboard confirmation so older versions get a system toast
    fun copy(entry: Entry) {
        context.copySecret(entry.code)
        if (Build.VERSION.SDK_INT < 33) {
            AndroidToast.makeText(context, "Copied", AndroidToast.LENGTH_SHORT).show()
        }
    }

    fun hold(index: Int, entry: Entry, bounds: Rect) {
        if (held != null || sheet) return
        val last = model.entries.lastIndex
        held = Held(
            entry.name,
            bounds,
            if (index == 0) RadiusEnd else RadiusMid,
            if (index == last) RadiusEnd else RadiusMid,
        )
        closing = false
        deleting = false
        hidden = entry.name
    }

    // the slot reopens as the card shrinks back into it
    fun dismiss() {
        if (held == null) return
        closing = true
        hidden = null
    }

    fun closed() {
        val name = held?.name
        held = null
        closing = false
        hidden = null
        if (deleting) {
            deleting = false
            model.entries.firstOrNull { it.name == name }?.let { if (model.remove(it)) deleted(it.name) }
        }
    }

    BackHandler(enabled = held != null || sheet) {
        if (held != null) dismiss() else sheet = false
    }

    // the card keeps the scrim up while it shrinks back into its slot
    val scrim by animateFloatAsState(if (held != null) 1f else 0f, tween(MorphMs, easing = Emphasized), label = "scrim")

    Box(
        Modifier
            .fillMaxSize()
            .background(colors.surface)
            .imePadding()
            .onSizeChanged { rootHeight = it.height.toFloat() },
    ) {
        Box(
            Modifier
                .fillMaxSize()
                .windowInsetsPadding(WindowInsets.systemBars),
        ) {
            Column(Modifier.fillMaxSize()) {
                Header()

                Box(Modifier.weight(1f)) {
                    if (entries.isEmpty()) {
                        Column(
                            Modifier.align(Alignment.Center),
                            horizontalAlignment = Alignment.CenterHorizontally,
                        ) {
                            Text("No keys yet", color = colors.onSurfaceVariant, fontSize = 20.sp)
                            Text("Tap + to add one", color = colors.outline, fontSize = 14.sp)
                        }
                    }
                    // the padding is the transparent spacer that keeps the first and last row clear of the fades
                    LazyColumn(
                        Modifier.fillMaxSize(),
                        state = listState,
                        userScrollEnabled = held == null,
                        contentPadding = PaddingValues(start = 12.dp, end = 12.dp, top = FadeSize, bottom = 128.dp),
                        verticalArrangement = Arrangement.spacedBy(3.dp),
                    ) {
                        itemsIndexed(entries, key = { _, entry -> entry.name }) { i, entry ->
                            KeyRow(
                                entry = entry,
                                now = now,
                                topRadius = if (i == 0) RadiusEnd else RadiusMid,
                                bottomRadius = if (i == entries.lastIndex) RadiusEnd else RadiusMid,
                                appear = model.grow == entry.name,
                                hidden = hidden == entry.name,
                                onCopy = { copy(entry) },
                                onHold = { hold(i, entry, it) },
                                modifier = Modifier.animateItem(),
                            )
                        }
                    }
                    Fade(Modifier.align(Alignment.TopCenter), top = true)
                    Fade(Modifier.align(Alignment.BottomCenter), top = false)
                }
            }
        }

        AnimatedVisibility(
            visible = toast != null,
            modifier = Modifier
                .align(Alignment.BottomStart)
                .windowInsetsPadding(WindowInsets.systemBars),
            enter = fadeIn(tween(160)) + slideInVertically(tween(160)) { it / 4 },
            exit = fadeOut(tween(160)),
        ) {
            lastToast?.let { shown ->
                ToastBar(shown, onUndo = { if (model.undo()) toast = null })
            }
        }

        held?.let { card ->
            Box(
                Modifier
                    .fillMaxSize()
                    .background(colors.surface.copy(alpha = 0.72f * scrim))
                    .clickable(interactionSource = remember { MutableInteractionSource() }, indication = null) { dismiss() },
            )
            entries.firstOrNull { it.name == card.name }?.let { entry ->
                InfoCard(
                    held = card,
                    entry = entry,
                    now = now,
                    closing = closing,
                    rootHeight = rootHeight,
                    onDelete = {
                        deleting = true
                        closing = true
                    },
                    onClosed = ::closed,
                )
            }
        }

        AddPrompt(
            open = sheet,
            enabled = held == null,
            onOpen = { sheet = true },
            onClose = { sheet = false },
            onAdd = { fromUri, name, key ->
                if (fromUri) model.addUri(key, name) else model.add(name, key)
            },
        )
    }
}

@Composable
private fun Header() {
    Row(
        Modifier
            .fillMaxWidth()
            .padding(top = 20.dp, bottom = 8.dp),
        horizontalArrangement = Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Image(
            painterResource(R.drawable.ic_logo),
            contentDescription = null,
            modifier = Modifier
                .size(34.dp)
                .clip(RoundedCornerShape(8.dp)),
        )
        Text(
            "WAuther",
            modifier = Modifier.padding(start = 10.dp),
            color = MaterialTheme.colorScheme.onSurface,
            fontSize = 30.sp,
        )
    }
}

@Composable
private fun Fade(modifier: Modifier, top: Boolean) {
    val surface = MaterialTheme.colorScheme.surface
    val colors = if (top) listOf(surface, Color.Transparent) else listOf(Color.Transparent, surface)
    Box(
        modifier
            .fillMaxWidth()
            .height(FadeSize)
            .background(Brush.verticalGradient(colors)),
    )
}

@Composable
private fun ToastBar(toast: Toast, onUndo: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    Row(
        Modifier
            .padding(start = 16.dp, bottom = 20.dp)
            .widthIn(max = 280.dp)
            .height(44.dp)
            .clip(RoundedCornerShape(12.dp))
            .background(colors.inverseSurface)
            .padding(start = 16.dp, end = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Text(toast.text, color = colors.inverseOnSurface, fontSize = 15.sp, maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis)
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