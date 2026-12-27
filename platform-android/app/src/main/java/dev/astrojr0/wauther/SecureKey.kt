package dev.astrojr0.wauther

import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path
import android.graphics.Typeface
import android.os.Build
import android.view.MotionEvent
import android.view.SurfaceHolder
import android.view.SurfaceView
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Visibility
import androidx.compose.material.icons.rounded.VisibilityOff
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asAndroidPath
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextGeometricTransform
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView

// On Android 14+ the key is drawn into a secure SurfaceView. The system leaves that surface
// out of screenshots and screen recordings, so the key box shows as a black rounded rectangle
// there, while it looks normal on the screen. Older versions keep the normal Compose row.
@Composable
fun SecureKeyField(
    secret: String,
    reveal: Boolean,
    onToggleReveal: () -> Unit,
    cardColor: Color,
    modifier: Modifier = Modifier,
) {
    val colors = MaterialTheme.colorScheme
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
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
    } else {
        AndroidView(
            modifier = modifier.height(52.dp),
            factory = { ctx -> SecureKeyView(ctx) },
            update = { view ->
                view.onToggle = onToggleReveal
                view.update(
                    secret = secret,
                    reveal = reveal,
                    cardColor = cardColor.toArgb(),
                    boxColor = colors.surfaceContainerHighest.toArgb(),
                    textColor = colors.onSurfaceVariant.toArgb(),
                    iconColor = colors.onSurfaceVariant.toArgb(),
                )
            },
        )
    }
}

// A SurfaceView with the secure flag. Its content never reaches screenshots or recordings.
// The key box is drawn by hand so the whole rectangle stays inside the protected surface.
private class SecureKeyView(context: Context) : SurfaceView(context), SurfaceHolder.Callback {
    var onToggle: () -> Unit = {}

    private var ready = false
    private var downInEye = false
    private var secret = ""
    private var reveal = false
    private var cardColor = 0
    private var boxColor = 0
    private var textColor = 0
    private var iconColor = 0

    private val dp = resources.displayMetrics.density
    private val textPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        typeface = Typeface.MONOSPACE
        textSize = 14f * resources.displayMetrics.scaledDensity
        letterSpacing = 0.04f
    }
    private val boxPaint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val iconPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.FILL }
    private val boxPath = Path()
    private val eyeOn = PathParser().parsePathString(EYE_ON).toPath().asAndroidPath()
    private val eyeOff = PathParser().parsePathString(EYE_OFF).toPath().asAndroidPath()

    init {
        // this must be set before the view is attached to the window
        setSecure(true)
        holder.setFormat(android.graphics.PixelFormat.OPAQUE)
        holder.addCallback(this)
    }

    override fun surfaceCreated(holder: SurfaceHolder) {
        ready = true
        draw()
    }

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
        draw()
    }

    override fun surfaceDestroyed(holder: SurfaceHolder) {
        ready = false
    }

    fun update(secret: String, reveal: Boolean, cardColor: Int, boxColor: Int, textColor: Int, iconColor: Int) {
        if (this.secret == secret && this.reveal == reveal && this.cardColor == cardColor &&
            this.boxColor == boxColor && this.textColor == textColor && this.iconColor == iconColor
        ) return
        this.secret = secret
        this.reveal = reveal
        this.cardColor = cardColor
        this.boxColor = boxColor
        this.textColor = textColor
        this.iconColor = iconColor
        draw()
    }

    private fun draw() {
        if (!ready) return
        val w = width
        val h = height
        if (w == 0 || h == 0) return
        val canvas = holder.lockCanvas() ?: return
        try {
            // the corners outside the rounded box take the card color
            canvas.drawColor(cardColor)

            val radius = 16f * dp
            boxPaint.color = boxColor
            boxPath.reset()
            boxPath.addRoundRect(0f, 0f, w.toFloat(), h.toFloat(), radius, radius, Path.Direction.CW)
            canvas.drawPath(boxPath, boxPaint)

            val startPad = 16f * dp
            val eyeBox = 40f * dp
            val endPad = 6f * dp
            textPaint.color = textColor
            val raw = if (reveal) secret else "•".repeat(secret.length)
            val text = fit(raw, w - startPad - endPad - eyeBox - 4f * dp)
            val baseline = h / 2f - (textPaint.descent() + textPaint.ascent()) / 2f
            canvas.drawText(text, startPad, baseline, textPaint)

            val cx = w - endPad - eyeBox / 2f
            val cy = h / 2f
            val icon = 24f * dp
            iconPaint.color = iconColor
            canvas.save()
            canvas.translate(cx - icon / 2f, cy - icon / 2f)
            canvas.scale(icon / 24f, icon / 24f)
            canvas.drawPath(if (reveal) eyeOff else eyeOn, iconPaint)
            canvas.restore()
        } finally {
            holder.unlockCanvasAndPost(canvas)
        }
    }

    private fun fit(text: String, max: Float): String {
        if (textPaint.measureText(text) <= max) return text
        var end = text.length
        while (end > 1 && textPaint.measureText(text.substring(0, end) + "…") > max) end--
        return text.substring(0, end) + "…"
    }

    override fun onTouchEvent(event: MotionEvent): Boolean {
        val eyeLeft = width - (6f + 40f) * dp
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                downInEye = event.x >= eyeLeft
                return downInEye
            }
            MotionEvent.ACTION_UP -> {
                if (downInEye) {
                    downInEye = false
                    onToggle()
                    return true
                }
            }
            MotionEvent.ACTION_CANCEL -> downInEye = false
        }
        return downInEye
    }

    private companion object {
        // Material rounded visibility icons, 24x24 viewport
        const val EYE_ON =
            "M12,4.5C7,4.5 2.73,7.61 1,12c1.73,4.39 6,7.5 11,7.5s9.27,-3.11 11,-7.5c-1.73,-4.39 -6,-7.5 -11,-7.5zM12,17c-2.76,0 -5,-2.24 -5,-5s2.24,-5 5,-5 5,2.24 5,5 -2.24,5 -5,5zM12,9c-1.66,0 -3,1.34 -3,3s1.34,3 3,3 3,-1.34 3,-3 -1.34,-3 -3,-3z"
        const val EYE_OFF =
            "M12,7c2.76,0 5,2.24 5,5 0,0.65 -0.13,1.26 -0.36,1.83l2.92,2.92c1.51,-1.26 2.7,-2.89 3.43,-4.75 -1.73,-4.39 -6,-7.5 -11,-7.5 -1.4,0 -2.74,0.25 -3.98,0.7l2.16,2.16C10.74,7.13 11.35,7 12,7zM2,4.27l2.28,2.28 0.46,0.46C3.08,8.3 1.86,10.02 1,12c1.73,4.39 6,7.5 11,7.5 1.55,0 3.03,-0.3 4.38,-0.84l0.42,0.42L19.73,22 21,20.73 3.27,3 2,4.27zM7.53,9.8l1.55,1.55c-0.05,0.21 -0.08,0.43 -0.08,0.65 0,1.66 1.34,3 3,3 0.22,0 0.44,-0.03 0.65,-0.08l1.55,1.55c-0.67,0.33 -1.41,0.53 -2.2,0.53 -2.76,0 -5,-2.24 -5,-5 0,-0.79 0.2,-1.53 0.53,-2.2zM11.84,9.02l3.15,3.15 0.02,-0.17c0,-1.66 -1.34,-3 -3,-3l-0.17,0.02z"
    }
}
