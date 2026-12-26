package com.mirlum.browser

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Fill
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

@Composable
private fun VectorCanvas(
    size: Dp,
    modifier: Modifier = Modifier,
    onDraw: DrawScope.(Float) -> Unit,
) {
    Canvas(modifier = modifier.size(size)) {
        val unit = this.size.minDimension / 24f
        onDraw(unit)
    }
}

private fun strokeOf(unit: Float, width: Float = 1.8f) = Stroke(
    width = unit * width,
    cap = StrokeCap.Round,
    join = StrokeJoin.Round,
)

@Composable
fun MoreVerticalIcon(color: Color, size: Dp = 20.dp) {
    VectorCanvas(size) { u ->
        val r = u * 1.65f
        drawCircle(color, r, Offset(u * 12f, u * 5.5f))
        drawCircle(color, r, Offset(u * 12f, u * 12f))
        drawCircle(color, r, Offset(u * 12f, u * 18.5f))
    }
}

@Composable
fun PlusIcon(color: Color, size: Dp = 20.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 2f)
        drawLine(color, Offset(u * 12f, u * 5f), Offset(u * 12f, u * 19f), s.width, s.cap)
        drawLine(color, Offset(u * 5f, u * 12f), Offset(u * 19f, u * 12f), s.width, s.cap)
    }
}

@Composable
fun CloseIcon(color: Color, size: Dp = 18.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.9f)
        drawLine(color, Offset(u * 6.5f, u * 6.5f), Offset(u * 17.5f, u * 17.5f), s.width, s.cap)
        drawLine(color, Offset(u * 17.5f, u * 6.5f), Offset(u * 6.5f, u * 17.5f), s.width, s.cap)
    }
}

@Composable
fun BackIcon(color: Color, size: Dp = 20.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.9f)
        val p = Path().apply {
            moveTo(u * 14.5f, u * 6f)
            lineTo(u * 8.5f, u * 12f)
            lineTo(u * 14.5f, u * 18f)
        }
        drawPath(p, color, style = s)
    }
}

@Composable
fun ForwardIcon(color: Color, size: Dp = 20.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.9f)
        val p = Path().apply {
            moveTo(u * 9.5f, u * 6f)
            lineTo(u * 15.5f, u * 12f)
            lineTo(u * 9.5f, u * 18f)
        }
        drawPath(p, color, style = s)
    }
}

@Composable
fun ChevronUpIcon(color: Color, size: Dp = 18.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.9f)
        val p = Path().apply {
            moveTo(u * 6.5f, u * 14.5f)
            lineTo(u * 12f, u * 9f)
            lineTo(u * 17.5f, u * 14.5f)
        }
        drawPath(p, color, style = s)
    }
}

@Composable
fun ChevronDownIcon(color: Color, size: Dp = 18.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.9f)
        val p = Path().apply {
            moveTo(u * 6.5f, u * 9.5f)
            lineTo(u * 12f, u * 15f)
            lineTo(u * 17.5f, u * 9.5f)
        }
        drawPath(p, color, style = s)
    }
}

@Composable
fun ReloadIcon(color: Color, size: Dp = 20.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.8f)
        drawArc(
            color = color,
            startAngle = -55f,
            sweepAngle = 295f,
            useCenter = false,
            topLeft = Offset(u * 5f, u * 5f),
            size = Size(u * 14f, u * 14f),
            style = s,
        )
        val head = Path().apply {
            moveTo(u * 14.2f, u * 4.2f)
            lineTo(u * 18.2f, u * 5.8f)
            lineTo(u * 16.4f, u * 9.6f)
        }
        drawPath(head, color, style = s)
    }
}

@Composable
fun BookmarkIcon(color: Color, filled: Boolean, size: Dp = 20.dp) {
    VectorCanvas(size) { u ->
        val path = Path()
        val cx = u * 12f
        val cy = u * 12.2f
        val outer = u * 7.8f
        val inner = u * 3.4f
        for (i in 0 until 10) {
            val angle = (-90.0 + i * 36.0) * PI / 180.0
            val r = if (i % 2 == 0) outer else inner
            val x = cx + (cos(angle) * r).toFloat()
            val y = cy + (sin(angle) * r).toFloat()
            if (i == 0) path.moveTo(x, y) else path.lineTo(x, y)
        }
        path.close()
        drawPath(path, color, style = if (filled) Fill else strokeOf(u, 1.7f))
    }
}

@Composable
fun HistoryIcon(color: Color, size: Dp = 20.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.8f)
        drawCircle(color, u * 7.5f, Offset(u * 12f, u * 12f), style = s)
        drawLine(color, Offset(u * 12f, u * 8f), Offset(u * 12f, u * 12.2f), s.width, s.cap)
        drawLine(color, Offset(u * 12f, u * 12.2f), Offset(u * 14.8f, u * 14f), s.width, s.cap)
    }
}

@Composable
fun DownloadIcon(color: Color, size: Dp = 20.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.8f)
        drawLine(color, Offset(u * 12f, u * 5f), Offset(u * 12f, u * 14.5f), s.width, s.cap)
        val arrow = Path().apply {
            moveTo(u * 8f, u * 11f)
            lineTo(u * 12f, u * 15f)
            lineTo(u * 16f, u * 11f)
        }
        drawPath(arrow, color, style = s)
        val tray = Path().apply {
            moveTo(u * 5f, u * 16f)
            lineTo(u * 5f, u * 18.5f)
            lineTo(u * 19f, u * 18.5f)
            lineTo(u * 19f, u * 16f)
        }
        drawPath(tray, color, style = s)
    }
}

@Composable
fun SettingsIcon(color: Color, size: Dp = 20.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.8f)
        drawLine(color, Offset(u * 4.5f, u * 7.5f), Offset(u * 19.5f, u * 7.5f), s.width, s.cap)
        drawLine(color, Offset(u * 4.5f, u * 16.5f), Offset(u * 19.5f, u * 16.5f), s.width, s.cap)
        drawCircle(color, u * 2.2f, Offset(u * 9f, u * 7.5f), style = Fill)
        drawCircle(color, u * 2.2f, Offset(u * 15f, u * 16.5f), style = Fill)
    }
}

@Composable
fun IncognitoIcon(color: Color, size: Dp = 20.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.8f)
        drawLine(color, Offset(u * 3.5f, u * 10.5f), Offset(u * 20.5f, u * 10.5f), s.width, s.cap)
        val hat = Path().apply {
            moveTo(u * 6.8f, u * 10.5f)
            lineTo(u * 8.4f, u * 5.5f)
            lineTo(u * 15.6f, u * 5.5f)
            lineTo(u * 17.2f, u * 10.5f)
        }
        drawPath(hat, color, style = s)
        drawCircle(color, u * 2.8f, Offset(u * 8.2f, u * 15.8f), style = s)
        drawCircle(color, u * 2.8f, Offset(u * 15.8f, u * 15.8f), style = s)
        drawLine(color, Offset(u * 11f, u * 15.6f), Offset(u * 13f, u * 15.6f), s.width, s.cap)
    }
}

@Composable
fun GlobeIcon(color: Color, size: Dp = 20.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.6f)
        drawCircle(color, u * 7.5f, Offset(u * 12f, u * 12f), style = s)
        drawLine(color, Offset(u * 4.7f, u * 12f), Offset(u * 19.3f, u * 12f), s.width, s.cap)
        drawRoundRect(
            color = color,
            topLeft = Offset(u * 8.7f, u * 4.6f),
            size = Size(u * 6.6f, u * 14.8f),
            cornerRadius = CornerRadius(u * 3.3f, u * 7.4f),
            style = s,
        )
    }
}

@Composable
fun LockIcon(color: Color, size: Dp = 15.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.8f)
        drawRoundRect(
            color = color,
            topLeft = Offset(u * 5.5f, u * 10.5f),
            size = Size(u * 13f, u * 9f),
            cornerRadius = CornerRadius(u * 2.2f, u * 2.2f),
            style = s,
        )
        drawArc(
            color = color,
            startAngle = 180f,
            sweepAngle = 180f,
            useCenter = false,
            topLeft = Offset(u * 8f, u * 4.5f),
            size = Size(u * 8f, u * 11f),
            style = s,
        )
    }
}

@Composable
fun SearchIcon(color: Color, size: Dp = 18.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.9f)
        drawCircle(color, u * 6.2f, Offset(u * 10.6f, u * 10.6f), style = s)
        drawLine(color, Offset(u * 15.2f, u * 15.2f), Offset(u * 19.2f, u * 19.2f), s.width, s.cap)
    }
}

@Composable
fun ShareIcon(color: Color, size: Dp = 20.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.8f)
        drawCircle(color, u * 2.2f, Offset(u * 17.5f, u * 6f), style = Fill)
        drawCircle(color, u * 2.2f, Offset(u * 6.5f, u * 12f), style = Fill)
        drawCircle(color, u * 2.2f, Offset(u * 17.5f, u * 18f), style = Fill)
        drawLine(color, Offset(u * 8.4f, u * 10.9f), Offset(u * 15.6f, u * 7.1f), s.width, s.cap)
        drawLine(color, Offset(u * 8.4f, u * 13.1f), Offset(u * 15.6f, u * 16.9f), s.width, s.cap)
    }
}

@Composable
fun EditIcon(color: Color, size: Dp = 17.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.8f)
        val p = Path().apply {
            moveTo(u * 5f, u * 19f)
            lineTo(u * 6.2f, u * 14.5f)
            lineTo(u * 15.5f, u * 5.2f)
            lineTo(u * 18.8f, u * 8.5f)
            lineTo(u * 9.5f, u * 17.8f)
            close()
        }
        drawPath(p, color, style = s)
    }
}

@Composable
fun TrashIcon(color: Color, size: Dp = 17.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.8f)
        drawLine(color, Offset(u * 4.5f, u * 7f), Offset(u * 19.5f, u * 7f), s.width, s.cap)
        drawLine(color, Offset(u * 9.2f, u * 4.5f), Offset(u * 14.8f, u * 4.5f), s.width, s.cap)
        val body = Path().apply {
            moveTo(u * 7f, u * 7f)
            lineTo(u * 8f, u * 19f)
            lineTo(u * 16f, u * 19f)
            lineTo(u * 17f, u * 7f)
        }
        drawPath(body, color, style = s)
    }
}

@Composable
fun ShieldIcon(color: Color, size: Dp = 20.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.8f)
        val p = Path().apply {
            moveTo(u * 12f, u * 3.5f)
            lineTo(u * 18.5f, u * 6.2f)
            lineTo(u * 18.5f, u * 11.8f)
            cubicTo(u * 18.5f, u * 16.2f, u * 15.6f, u * 19.1f, u * 12f, u * 20.5f)
            cubicTo(u * 8.4f, u * 19.1f, u * 5.5f, u * 16.2f, u * 5.5f, u * 11.8f)
            lineTo(u * 5.5f, u * 6.2f)
            close()
        }
        drawPath(p, color, style = s)
    }
}

@Composable
fun CheckIcon(color: Color, size: Dp = 18.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 2f)
        val p = Path().apply {
            moveTo(u * 5.5f, u * 12.5f)
            lineTo(u * 10f, u * 17f)
            lineTo(u * 18.5f, u * 7.5f)
        }
        drawPath(p, color, style = s)
    }
}

@Composable
fun PinIcon(color: Color, size: Dp = 18.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.8f)
        drawLine(color, Offset(u * 9f, u * 4.5f), Offset(u * 15f, u * 4.5f), s.width, s.cap)
        drawLine(color, Offset(u * 10f, u * 4.5f), Offset(u * 9.5f, u * 11f), s.width, s.cap)
        drawLine(color, Offset(u * 14f, u * 4.5f), Offset(u * 14.5f, u * 11f), s.width, s.cap)
        drawLine(color, Offset(u * 7f, u * 11f), Offset(u * 17f, u * 11f), s.width, s.cap)
        drawLine(color, Offset(u * 12f, u * 11f), Offset(u * 12f, u * 19.5f), s.width, s.cap)
    }
}

@Composable
fun ExternalIcon(color: Color, size: Dp = 18.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.8f)
        val box = Path().apply {
            moveTo(u * 13.5f, u * 5.5f)
            lineTo(u * 18.5f, u * 5.5f)
            lineTo(u * 18.5f, u * 10.5f)
        }
        drawPath(box, color, style = s)
        drawLine(color, Offset(u * 11f, u * 13f), Offset(u * 18.2f, u * 5.8f), s.width, s.cap)
        val frame = Path().apply {
            moveTo(u * 10f, u * 6.5f)
            lineTo(u * 6f, u * 6.5f)
            lineTo(u * 6f, u * 18f)
            lineTo(u * 17.5f, u * 18f)
            lineTo(u * 17.5f, u * 14f)
        }
        drawPath(frame, color, style = s)
    }
}

@Composable
fun PaletteIcon(color: Color, size: Dp = 18.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.8f)
        drawCircle(color, u * 7.5f, Offset(u * 12f, u * 12f), style = s)
        drawCircle(color, u * 1.4f, Offset(u * 9.5f, u * 9.5f), style = Fill)
        drawCircle(color, u * 1.4f, Offset(u * 14.5f, u * 9.5f), style = Fill)
        drawCircle(color, u * 1.4f, Offset(u * 9f, u * 14f), style = Fill)
        drawCircle(color, u * 1.4f, Offset(u * 14.5f, u * 14.5f), style = Fill)
    }
}

@Composable
fun DatabaseIcon(color: Color, size: Dp = 18.dp) {
    VectorCanvas(size) { u ->
        val s = strokeOf(u, 1.7f)
        drawOval(color, Offset(u * 5.5f, u * 4.5f), Size(u * 13f, u * 4.5f), style = s)
        drawLine(color, Offset(u * 5.5f, u * 6.75f), Offset(u * 5.5f, u * 17.25f), s.width, s.cap)
        drawLine(color, Offset(u * 18.5f, u * 6.75f), Offset(u * 18.5f, u * 17.25f), s.width, s.cap)
        drawArc(color, 0f, 180f, false, Offset(u * 5.5f, u * 9.75f), Size(u * 13f, u * 4.5f), style = s)
        drawArc(color, 0f, 180f, false, Offset(u * 5.5f, u * 15f), Size(u * 13f, u * 4.5f), style = s)
    }
}
