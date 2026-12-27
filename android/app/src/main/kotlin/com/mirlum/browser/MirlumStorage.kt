package com.mirlum.browser

import android.content.ContentValues
import android.content.Context
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import android.webkit.MimeTypeMap
import org.json.JSONArray
import org.json.JSONObject
import org.mozilla.geckoview.WebResponse
import java.io.File
import java.io.FileOutputStream
import java.util.Locale

data class BookmarkItem(
    val id: Long,
    val url: String,
    val title: String,
)

data class ShortcutItem(
    val id: Long,
    val url: String,
    val title: String,
)

data class HistoryItem(
    val url: String,
    val title: String,
    val visitedAtMs: Long,
    val visitCount: Int = 1,
)

data class StartPageTile(
    val url: String,
    val title: String,
    val isCustom: Boolean,
    val shortcutId: Long? = null,
)

enum class StartupMode {
    CLEAN,
    RESTORE,
}

enum class ShortcutsMode {
    CUSTOM,
    RECENT,
    MIXED,
}

val SHORTCUTS_LIMIT_PRESETS = listOf(4, 6, 8, 12)

data class SavedSessionTab(
    val url: String,
    val title: String,
)

data class SavedSession(
    val activeIndex: Int = 0,
    val tabs: List<SavedSessionTab> = emptyList(),
)

enum class DownloadStatus {
    DOWNLOADING,
    COMPLETED,
    FAILED,
}

data class DownloadItem(
    val id: Long,
    val fileName: String,
    val url: String,
    val uriString: String,
    val mimeType: String,
    val bytes: Long,
    val status: DownloadStatus,
    val createdAtMs: Long,
)

data class AppSettings(
    val themeMode: ThemeMode = ThemeMode.CRIMSON,
    val language: AppLanguage = AppLanguage.SYSTEM,
    val searchEngine: SearchEngine = SearchEngine.DUCKDUCKGO,
    val startupMode: StartupMode = StartupMode.CLEAN,
    val homePage: String = "",
    val adblockEnabled: Boolean = true,
    val newTabSuggestionsEnabled: Boolean = true,
    val shortcutsMode: ShortcutsMode = ShortcutsMode.MIXED,
    val shortcutsLimit: Int = 8,
)

fun normalizeTileUrl(raw: String): String {
    val trimmed = raw.trim()
    if (trimmed.isEmpty()) return ""
    val schemeIdx = trimmed.indexOf("://")
    val (schemeHost, rest) = if (schemeIdx >= 0) {
        val scheme = trimmed.substring(0, schemeIdx).lowercase(Locale.ROOT)
        val after = trimmed.substring(schemeIdx + 3)
        val endIdx = after.indexOfFirst { it == '/' || it == '?' || it == '#' }
            .let { if (it < 0) after.length else it }
        val host = after.substring(0, endIdx).lowercase(Locale.ROOT)
        "$scheme://$host" to after.substring(endIdx)
    } else {
        "" to trimmed
    }
    val suffixIdx = rest.indexOfFirst { it == '?' || it == '#' }
    val path = (if (suffixIdx >= 0) rest.substring(0, suffixIdx) else rest).trimEnd('/')
    val suffix = if (suffixIdx >= 0) rest.substring(suffixIdx) else ""
    return "$schemeHost$path$suffix"
}

fun buildStartPageTiles(
    shortcuts: List<ShortcutItem>,
    history: List<HistoryItem>,
    mode: ShortcutsMode,
    limit: Int,
): List<StartPageTile> {
    val cap = limit.coerceIn(1, 16)
    val seen = HashSet<String>()
    val out = ArrayList<StartPageTile>(cap)

    if (mode == ShortcutsMode.CUSTOM || mode == ShortcutsMode.MIXED) {
        for (s in shortcuts) {
            if (out.size >= cap) break
            val key = normalizeTileUrl(s.url)
            if (key.isNotEmpty() && seen.add(key)) {
                out.add(StartPageTile(url = s.url, title = s.title, isCustom = true, shortcutId = s.id))
            }
        }
    }

    if ((mode == ShortcutsMode.RECENT || mode == ShortcutsMode.MIXED) && out.size < cap) {
        val sorted = history.sortedWith(
            compareByDescending<HistoryItem> { it.visitCount }
                .thenByDescending { it.visitedAtMs },
        )
        for (h in sorted) {
            if (out.size >= cap) break
            val key = normalizeTileUrl(h.url)
            if (key.isNotEmpty() && seen.add(key)) {
                out.add(StartPageTile(url = h.url, title = h.title, isCustom = false, shortcutId = null))
            }
        }
    }

    return out
}

class MirlumStorage(context: Context) {
    private val dir: File = context.filesDir
    private val bookmarksFile = File(dir, "bookmarks.json")
    private val shortcutsFile = File(dir, "shortcuts.json")
    private val historyFile = File(dir, "history.json")
    private val downloadsFile = File(dir, "downloads.json")
    private val settingsFile = File(dir, "settings.json")
    private val sessionFile = File(dir, "session.json")

    private fun writeAtomic(target: File, content: String) {
        val tmp = File(dir, "${target.name}.${System.nanoTime()}.tmp")
        tmp.writeText(content, Charsets.UTF_8)
        if (!tmp.renameTo(target)) {
            target.writeText(content, Charsets.UTF_8)
            tmp.delete()
        }
    }

    fun loadBookmarks(): List<BookmarkItem> {
        if (!bookmarksFile.exists()) return emptyList()
        return try {
            val arr = JSONArray(bookmarksFile.readText(Charsets.UTF_8))
            buildList {
                for (i in 0 until arr.length()) {
                    val o = arr.optJSONObject(i) ?: continue
                    val url = o.optString("url").trim()
                    if (url.isEmpty()) continue
                    add(
                        BookmarkItem(
                            id = o.optLong("id", (i + 1).toLong()),
                            url = url,
                            title = o.optString("title"),
                        ),
                    )
                }
            }
        } catch (_: Throwable) {
            emptyList()
        }
    }

    fun saveBookmarks(items: List<BookmarkItem>) {
        val arr = JSONArray()
        for (item in items) {
            arr.put(
                JSONObject()
                    .put("id", item.id)
                    .put("url", item.url)
                    .put("title", item.title),
            )
        }
        writeAtomic(bookmarksFile, arr.toString())
    }

    fun loadShortcuts(fallbackBookmarks: List<BookmarkItem>): List<ShortcutItem> {
        if (!shortcutsFile.exists()) {
            // Seed once from existing bookmarks so pinned start-page tiles aren't lost on upgrade
            val seeded = fallbackBookmarks.map {
                ShortcutItem(id = it.id, url = it.url, title = it.title)
            }
            if (seeded.isNotEmpty()) {
                saveShortcuts(seeded)
            }
            return seeded
        }
        return try {
            val arr = JSONArray(shortcutsFile.readText(Charsets.UTF_8))
            buildList {
                for (i in 0 until arr.length()) {
                    val o = arr.optJSONObject(i) ?: continue
                    val url = o.optString("url").trim()
                    if (url.isEmpty()) continue
                    add(
                        ShortcutItem(
                            id = o.optLong("id", (i + 1).toLong()),
                            url = url,
                            title = o.optString("title"),
                        ),
                    )
                }
            }
        } catch (_: Throwable) {
            emptyList()
        }
    }

    fun saveShortcuts(items: List<ShortcutItem>) {
        val arr = JSONArray()
        for (item in items) {
            arr.put(
                JSONObject()
                    .put("id", item.id)
                    .put("url", item.url)
                    .put("title", item.title),
            )
        }
        writeAtomic(shortcutsFile, arr.toString())
    }

    fun loadHistory(): List<HistoryItem> {
        if (!historyFile.exists()) return emptyList()
        return try {
            val arr = JSONArray(historyFile.readText(Charsets.UTF_8))
            buildList {
                for (i in 0 until arr.length()) {
                    val o = arr.optJSONObject(i) ?: continue
                    val url = o.optString("url").trim()
                    if (url.isEmpty()) continue
                    add(
                        HistoryItem(
                            url = url,
                            title = o.optString("title"),
                            visitedAtMs = o.optLong("visitedAtMs", System.currentTimeMillis()),
                            visitCount = o.optInt("visitCount", 1).coerceAtLeast(1),
                        ),
                    )
                }
            }
        } catch (_: Throwable) {
            emptyList()
        }
    }

    fun saveHistory(items: List<HistoryItem>) {
        val arr = JSONArray()
        for (item in items) {
            arr.put(
                JSONObject()
                    .put("url", item.url)
                    .put("title", item.title)
                    .put("visitedAtMs", item.visitedAtMs)
                    .put("visitCount", item.visitCount),
            )
        }
        writeAtomic(historyFile, arr.toString())
    }

    fun loadDownloads(): List<DownloadItem> {
        if (!downloadsFile.exists()) return emptyList()
        return try {
            val arr = JSONArray(downloadsFile.readText(Charsets.UTF_8))
            buildList {
                for (i in 0 until arr.length()) {
                    val o = arr.optJSONObject(i) ?: continue
                    val status = try {
                        DownloadStatus.valueOf(o.optString("status", DownloadStatus.COMPLETED.name))
                    } catch (_: Throwable) {
                        DownloadStatus.FAILED
                    }
                    add(
                        DownloadItem(
                            id = o.optLong("id", (i + 1).toLong()),
                            fileName = o.optString("fileName", "download"),
                            url = o.optString("url"),
                            uriString = o.optString("uriString"),
                            mimeType = o.optString("mimeType", "application/octet-stream"),
                            bytes = o.optLong("bytes", 0L),
                            status = status,
                            createdAtMs = o.optLong("createdAtMs", System.currentTimeMillis()),
                        ),
                    )
                }
            }
        } catch (_: Throwable) {
            emptyList()
        }
    }

    fun saveDownloads(items: List<DownloadItem>) {
        val arr = JSONArray()
        for (item in items) {
            arr.put(
                JSONObject()
                    .put("id", item.id)
                    .put("fileName", item.fileName)
                    .put("url", item.url)
                    .put("uriString", item.uriString)
                    .put("mimeType", item.mimeType)
                    .put("bytes", item.bytes)
                    .put("status", item.status.name)
                    .put("createdAtMs", item.createdAtMs),
            )
        }
        writeAtomic(downloadsFile, arr.toString())
    }

    fun loadSettings(): AppSettings {
        if (!settingsFile.exists()) return AppSettings()
        return try {
            val o = JSONObject(settingsFile.readText(Charsets.UTF_8))
            val theme = try {
                ThemeMode.valueOf(o.optString("themeMode", ThemeMode.CRIMSON.name))
            } catch (_: Throwable) {
                ThemeMode.CRIMSON
            }
            val lang = try {
                AppLanguage.valueOf(o.optString("language", AppLanguage.SYSTEM.name))
            } catch (_: Throwable) {
                AppLanguage.SYSTEM
            }
            val startup = try {
                StartupMode.valueOf(o.optString("startupMode", StartupMode.CLEAN.name))
            } catch (_: Throwable) {
                StartupMode.CLEAN
            }
            val shortcutsMode = try {
                ShortcutsMode.valueOf(o.optString("shortcutsMode", ShortcutsMode.MIXED.name))
            } catch (_: Throwable) {
                ShortcutsMode.MIXED
            }
            val engine = SearchEngine.fromId(o.optString("searchEngine"))
            AppSettings(
                themeMode = theme,
                language = lang,
                searchEngine = engine,
                startupMode = startup,
                homePage = o.optString("homePage", "").trim(),
                adblockEnabled = o.optBoolean("adblockEnabled", true),
                newTabSuggestionsEnabled = o.optBoolean("newTabSuggestionsEnabled", true),
                shortcutsMode = shortcutsMode,
                shortcutsLimit = o.optInt("shortcutsLimit", 8).coerceIn(4, 12),
            )
        } catch (_: Throwable) {
            AppSettings()
        }
    }

    fun saveSettings(settings: AppSettings) {
        val o = JSONObject()
            .put("themeMode", settings.themeMode.name)
            .put("language", settings.language.name)
            .put("searchEngine", settings.searchEngine.id)
            .put("startupMode", settings.startupMode.name)
            .put("homePage", settings.homePage)
            .put("adblockEnabled", settings.adblockEnabled)
            .put("newTabSuggestionsEnabled", settings.newTabSuggestionsEnabled)
            .put("shortcutsMode", settings.shortcutsMode.name)
            .put("shortcutsLimit", settings.shortcutsLimit)
        writeAtomic(settingsFile, o.toString())
    }

    fun loadSession(): SavedSession {
        if (!sessionFile.exists()) return SavedSession()
        return try {
            val o = JSONObject(sessionFile.readText(Charsets.UTF_8))
            val arr = o.optJSONArray("tabs") ?: return SavedSession()
            val list = buildList {
                for (i in 0 until arr.length()) {
                    val t = arr.optJSONObject(i) ?: continue
                    val url = t.optString("url").trim().ifEmpty { START_PAGE }
                    add(SavedSessionTab(url = url, title = t.optString("title")))
                }
            }
            val active = o.optInt("activeIndex", 0).coerceIn(0, (list.size - 1).coerceAtLeast(0))
            SavedSession(activeIndex = active, tabs = list)
        } catch (_: Throwable) {
            SavedSession()
        }
    }

    fun saveSession(session: SavedSession) {
        val arr = JSONArray()
        for (t in session.tabs) {
            arr.put(
                JSONObject()
                    .put("url", t.url)
                    .put("title", t.title),
            )
        }
        val o = JSONObject()
            .put("activeIndex", session.activeIndex)
            .put("tabs", arr)
        writeAtomic(sessionFile, o.toString())
    }
}

fun guessFileName(response: WebResponse): String {
    val disp = response.headers.entries.firstOrNull {
        it.key.equals("content-disposition", ignoreCase = true)
    }?.value.orEmpty()
    val dispMatch = Regex("""filename\*?=(?:UTF-8'')?"?([^";]+)""", RegexOption.IGNORE_CASE)
        .find(disp)?.groupValues?.getOrNull(1)?.trim()
    if (!dispMatch.isNullOrBlank()) {
        return Uri.decode(dispMatch).replace(Regex("""[/\\:*?"<>|]"""), "_")
    }
    val path = try {
        Uri.parse(response.uri).lastPathSegment.orEmpty()
    } catch (_: Throwable) {
        ""
    }
    val clean = path.replace(Regex("""[/\\:*?"<>|]"""), "_").trim()
    if (clean.isNotBlank()) return clean
    val mime = guessMimeType(response)
    val ext = MimeTypeMap.getSingleton().getExtensionFromMimeType(mime).orEmpty()
    return if (ext.isNotBlank()) "download.$ext" else "download.bin"
}

fun guessMimeType(response: WebResponse): String {
    val header = response.headers.entries.firstOrNull {
        it.key.equals("content-type", ignoreCase = true)
    }?.value.orEmpty()
    val clean = header.substringBefore(';').trim().lowercase(Locale.ROOT)
    return clean.ifBlank { "application/octet-stream" }
}

fun saveWebResponseToDisk(
    context: Context,
    response: WebResponse,
    fileName: String,
    mimeType: String,
): Pair<String, Long> {
    val input = response.body ?: error("empty response body")
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
        val resolver = context.contentResolver
        val values = ContentValues().apply {
            put(MediaStore.Downloads.DISPLAY_NAME, fileName)
            put(MediaStore.Downloads.MIME_TYPE, mimeType)
            put(MediaStore.Downloads.RELATIVE_PATH, Environment.DIRECTORY_DOWNLOADS)
            put(MediaStore.Downloads.IS_PENDING, 1)
        }
        val uri = resolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values)
            ?: error("MediaStore insert failed")
        var total = 0L
        try {
            input.use { src ->
                resolver.openOutputStream(uri)?.use { out ->
                    val buf = ByteArray(8192)
                    while (true) {
                        val n = src.read(buf)
                        if (n <= 0) break
                        out.write(buf, 0, n)
                        total += n
                    }
                } ?: error("Cannot open output stream")
            }
            values.clear()
            values.put(MediaStore.Downloads.IS_PENDING, 0)
            resolver.update(uri, values, null, null)
            return uri.toString() to total
        } catch (t: Throwable) {
            resolver.delete(uri, null, null)
            throw t
        }
    } else {
        val dlDir = context.getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS)
            ?: File(context.filesDir, "downloads")
        dlDir.mkdirs()
        var dest = File(dlDir, fileName)
        if (dest.exists()) {
            val base = dest.nameWithoutExtension
            val ext = dest.extension.let { if (it.isNotEmpty()) ".$it" else "" }
            var idx = 1
            while (dest.exists()) {
                dest = File(dlDir, "$base ($idx)$ext")
                idx++
            }
        }
        var total = 0L
        try {
            input.use { src ->
                FileOutputStream(dest).use { out ->
                    val buf = ByteArray(8192)
                    while (true) {
                        val n = src.read(buf)
                        if (n <= 0) break
                        out.write(buf, 0, n)
                        total += n
                    }
                }
            }
            return Uri.fromFile(dest).toString() to total
        } catch (t: Throwable) {
            dest.delete()
            throw t
        }
    }
}

fun formatBytes(bytes: Long): String = when {
    bytes < 1024L -> "$bytes B"
    bytes < 1024L * 1024L -> "${bytes / 1024L} KB"
    else -> String.format(Locale.US, "%.1f MB", bytes / (1024.0 * 1024.0))
}
