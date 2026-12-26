package com.mirlum.browser

import android.content.Context
import android.content.res.Configuration
import android.content.res.Resources
import android.provider.Settings
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.remember
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import java.net.URLEncoder
import java.nio.charset.StandardCharsets
import java.util.Locale

enum class ThemeMode {
    DARK,
    LIGHT,
    CRIMSON,
    SYSTEM,
}

enum class AppLanguage(val code: String?, val label: String) {
    SYSTEM(null, "System"),
    EN("en", "English"),
    RU("ru", "Русский"),
    UK("uk", "Українська"),
}

enum class SearchEngine(val id: String, val label: String, val baseUrl: String) {
    DUCKDUCKGO("duckduckgo", "DuckDuckGo", "https://duckduckgo.com/"),
    BRAVE("brave", "Brave", "https://search.brave.com/search"),
    GOOGLE("google", "Google", "https://www.google.com/search"),
    STARTPAGE("startpage", "Startpage", "https://www.startpage.com/sp/search");

    fun queryUrl(query: String): String {
        val encoded = URLEncoder.encode(query, StandardCharsets.UTF_8.name())
        return "$baseUrl?q=$encoded"
    }

    companion object {
        fun fromId(id: String?): SearchEngine =
            entries.firstOrNull { it.id.equals(id, ignoreCase = true) } ?: DUCKDUCKGO
    }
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
    val onAccent: Color,
    val accentSoft: Color,
    val border: Color,
    val borderStrong: Color,
    val borderActive: Color,
    val scrim: Color,
    val isDark: Boolean,
)

// Neutral graphite dark — matches Desktop `dark` theme tokens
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
    onAccent = Color(0xFF141414),
    accentSoft = Color(0x14FFFFFF),
    border = Color(0x12FFFFFF),
    borderStrong = Color(0x24FFFFFF),
    borderActive = Color(0x47FFFFFF),
    scrim = Color(0x96000000),
    isDark = true,
)

private val DarkIncognitoPalette = DarkPalette.copy(
    chrome = Color(0xFF101010),
    canvas = Color(0xFF0B0B0B),
    surface = Color(0xFF181818),
    hover = Color(0xFF212121),
    active = Color(0xFF272727),
    elevated = Color(0xFF1A1A1A),
)

// Neutral graphite light — matches Desktop `light` theme tokens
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
    onAccent = Color(0xFFF7F7F5),
    accentSoft = Color(0x0F000000),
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
    hover = Color(0xFFD1D1CC),
    active = Color(0xFFC8C8C3),
    elevated = Color(0xFFEFEFEC),
)

// Warm espresso + crimson accent — matches original phone theme & Desktop `crimson`
private val CrimsonPalette = MirlumColors(
    chrome = Color(0xFF1C1817),
    canvas = Color(0xFF141110),
    surface = Color(0xFF262120),
    hover = Color(0xFF2F2928),
    active = Color(0xFF38312F),
    elevated = Color(0xFF221D1C),
    text = Color(0xFFEBE5DA),
    textSecondary = Color(0xFFB4ABA0),
    textMuted = Color(0xFF7D756C),
    accent = Color(0xFFC93645),
    onAccent = Color(0xFFF8F6F2),
    accentSoft = Color(0x28C93645),
    border = Color(0x18EBE5DA),
    borderStrong = Color(0x2CEBE5DA),
    borderActive = Color(0x88C93645),
    scrim = Color(0x96000000),
    isDark = true,
)

private val CrimsonIncognitoPalette = CrimsonPalette.copy(
    chrome = Color(0xFF141110),
    canvas = Color(0xFF0E0C0B),
    surface = Color(0xFF1D1918),
    elevated = Color(0xFF181413),
    hover = Color(0xFF262120),
    active = Color(0xFF2F2928),
)

fun mirlumColors(
    themeMode: ThemeMode,
    systemDark: Boolean,
    isIncognito: Boolean,
): MirlumColors = when (themeMode) {
    ThemeMode.CRIMSON -> if (isIncognito) CrimsonIncognitoPalette else CrimsonPalette
    ThemeMode.DARK -> if (isIncognito) DarkIncognitoPalette else DarkPalette
    ThemeMode.LIGHT -> if (isIncognito) LightIncognitoPalette else LightPalette
    ThemeMode.SYSTEM -> when {
        systemDark && isIncognito -> DarkIncognitoPalette
        systemDark -> DarkPalette
        isIncognito -> LightIncognitoPalette
        else -> LightPalette
    }
}

fun themeSwatch(mode: ThemeMode, systemDark: Boolean): Pair<Color, Color> = when (mode) {
    ThemeMode.DARK -> DarkPalette.canvas to DarkPalette.accent
    ThemeMode.LIGHT -> LightPalette.canvas to LightPalette.accent
    ThemeMode.CRIMSON -> CrimsonPalette.canvas to CrimsonPalette.accent
    ThemeMode.SYSTEM -> if (systemDark) {
        DarkPalette.canvas to LightPalette.canvas
    } else {
        LightPalette.canvas to DarkPalette.canvas
    }
}

val LocalMirlumResources = compositionLocalOf<Resources> {
    error("LocalMirlumResources not provided")
}

@Composable
fun str(resId: Int): String = LocalMirlumResources.current.getString(resId)

fun localizedResources(base: Context, language: AppLanguage): Resources {
    val code = language.code ?: return base.resources
    val config = Configuration(base.resources.configuration)
    config.setLocale(Locale(code))
    return base.createConfigurationContext(config).resources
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
