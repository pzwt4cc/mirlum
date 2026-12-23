package com.mirlum.browser

import android.provider.Settings
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.remember
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext

enum class ThemeMode {
    SYSTEM,
    DARK,
    LIGHT,
}

@Immutable
data class MirlumColors(
    val chrome: Color,
    val canvas: Color,
    val surface: Color,
    val hover: Color,
    val active: Color,
    val elevated: Color,
    val text: Color,
    val textSecondary: Color,
    val textMuted: Color,
    val accent: Color,
    val border: Color,
    val borderStrong: Color,
    val borderActive: Color,
    val scrim: Color,
    val isDark: Boolean,
)

private val DarkPalette = MirlumColors(
    chrome = Color(0xFF141414),
    canvas = Color(0xFF0F0F0F),
    surface = Color(0xFF1C1C1C),
    hover = Color(0xFF242424),
    active = Color(0xFF2A2A2A),
    elevated = Color(0xFF1E1E1E),
    text = Color(0xFFEAEAEA),
    textSecondary = Color(0xFFA1A1A1),
    textMuted = Color(0xFF6E6E6E),
    accent = Color(0xFFD4D4D4),
    border = Color(0x12FFFFFF),
    borderStrong = Color(0x24FFFFFF),
    borderActive = Color(0x47FFFFFF),
    scrim = Color(0x88000000),
    isDark = true,
)

private val DarkIncognitoPalette = DarkPalette.copy(
    chrome = Color(0xFF101010),
    canvas = Color(0xFF0B0B0B),
    surface = Color(0xFF181818),
    elevated = Color(0xFF1A1A1A),
    hover = Color(0xFF222222),
    active = Color(0xFF282828),
)

private val LightPalette = MirlumColors(
    chrome = Color(0xFFF3F3F1),
    canvas = Color(0xFFEEEEEC),
    surface = Color(0xFFE5E5E2),
    hover = Color(0xFFDCDCD8),
    active = Color(0xFFD3D3CE),
    elevated = Color(0xFFF7F7F5),
    text = Color(0xFF1A1A1A),
    textSecondary = Color(0xFF525252),
    textMuted = Color(0xFF7A7A7A),
    accent = Color(0xFF2E2E2E),
    border = Color(0x14000000),
    borderStrong = Color(0x29000000),
    borderActive = Color(0x4D000000),
    scrim = Color(0x66000000),
    isDark = false,
)

private val LightIncognitoPalette = LightPalette.copy(
    chrome = Color(0xFFE7E7E4),
    canvas = Color(0xFFE2E2DF),
    surface = Color(0xFFDADAD6),
    elevated = Color(0xFFEFEFEC),
    hover = Color(0xFFD1D1CD),
    active = Color(0xFFC8C8C4),
)

fun mirlumColors(isDark: Boolean, isIncognito: Boolean): MirlumColors = when {
    isDark && isIncognito -> DarkIncognitoPalette
    isDark -> DarkPalette
    isIncognito -> LightIncognitoPalette
    else -> LightPalette
}

@Composable
fun rememberReducedMotion(): Boolean {
    val context = LocalContext.current
    return remember(context) {
        try {
            Settings.Global.getFloat(
                context.contentResolver,
                Settings.Global.ANIMATOR_DURATION_SCALE,
                1f,
            ) == 0f
        } catch (_: Throwable) {
            false
        }
    }
}
