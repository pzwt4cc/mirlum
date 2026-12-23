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
    SYSTEM,
    DARK,
    LIGHT,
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
    val accentSoft: Color,
    val border: Color,
    val borderStrong: Color,
    val borderActive: Color,
    val scrim: Color,
    val isDark: Boolean,
)

private val DarkPalette = MirlumColors(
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
    accentSoft = Color(0x28C93645),
    border = Color(0x18EBE5DA),
    borderStrong = Color(0x2CEBE5DA),
    borderActive = Color(0x88C93645),
    scrim = Color(0x96000000),
    isDark = true,
)

private val DarkIncognitoPalette = DarkPalette.copy(
    chrome = Color(0xFF141110),
    canvas = Color(0xFF0E0C0B),
    surface = Color(0xFF1D1918),
    elevated = Color(0xFF181413),
    hover = Color(0xFF262120),
    active = Color(0xFF2F2928),
)

private val LightPalette = MirlumColors(
    chrome = Color(0xFFEBE5DA),
    canvas = Color(0xFFF4F1EC),
    surface = Color(0xFFE6DFD4),
    hover = Color(0xFFDCD4C7),
    active = Color(0xFFD2C8B8),
    elevated = Color(0xFFF8F6F2),
    text = Color(0xFF1C1817),
    textSecondary = Color(0xFF59504A),
    textMuted = Color(0xFF837970),
    accent = Color(0xFFC93645),
    accentSoft = Color(0x1DC93645),
    border = Color(0x181C1817),
    borderStrong = Color(0x2C1C1817),
    borderActive = Color(0x88C93645),
    scrim = Color(0x66000000),
    isDark = false,
)

private val LightIncognitoPalette = LightPalette.copy(
    chrome = Color(0xFFDED6CA),
    canvas = Color(0xFFE8E1D7),
    surface = Color(0xFFD8CFC1),
    elevated = Color(0xFFEFEAE2),
    hover = Color(0xFFCFC5B5),
    active = Color(0xFFC5BAAA),
)

fun mirlumColors(isDark: Boolean, isIncognito: Boolean): MirlumColors = when {
    isDark && isIncognito -> DarkIncognitoPalette
    isDark -> DarkPalette
    isIncognito -> LightIncognitoPalette
    else -> LightPalette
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
