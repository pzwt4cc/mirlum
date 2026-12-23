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

data class BookmarkItem(
    val id: Long,
    val url: String,
    val title: String,
)

data class HistoryItem(
    val url: String,
    val title: String,
    val visitedAtMs: Long,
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
    val themeMode: ThemeMode = ThemeMode.SYSTEM,
    val language: AppLanguage = AppLanguage.SYSTEM,
    val searchEngine: SearchEngine = SearchEngine.DUCKDUCKGO,
)

class MirlumStorage(context: Context) {
    private val dir: File = context.filesDir
    private val bookmarksFile = File(dir, "bookmarks.json")
    private val historyFile = File(dir, "history.json")
    private val downloadsFile = File(dir, "downloads.json")
    private val settingsFile = File(dir, "settings.json")

    private fun writeAtomic(target: File, content: String) {
        val tmp = File(dir, "${target.name}.tmp")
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
                    .put("visitedAtMs", item.visitedAtMs),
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
                ThemeMode.valueOf(o.optString("themeMode", ThemeMode.SYSTEM.name))
            } catch (_: Throwable) {
                ThemeMode.SYSTEM
            }
            val lang = try {
                AppLanguage.valueOf(o.optString("language", AppLanguage.SYSTEM.name))
            } catch (_: Throwable) {
                AppLanguage.SYSTEM
            }
            val engine = SearchEngine.fromId(o.optString("searchEngine"))
            AppSettings(themeMode = theme, language = lang, searchEngine = engine)
        } catch (_: Throwable) {
            AppSettings()
        }
    }

    fun saveSettings(settings: AppSettings) {
        val o = JSONObject()
            .put("themeMode", settings.themeMode.name)
            .put("language", settings.language.name)
            .put("searchEngine", settings.searchEngine.id)
        writeAtomic(settingsFile, o.toString())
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
    val clean = header.substringBefore(';').trim()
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
            resolver.openOutputStream(uri)?.use { out ->
                input.use { src ->
                    val buf = ByteArray(8192)
                    while (true) {
                        val n = src.read(buf)
                        if (n <= 0) break
                        out.write(buf, 0, n)
                        total += n
                    }
                }
            } ?: error("Cannot open output stream")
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
        val dest = File(dlDir, fileName)
        var total = 0L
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
    }
}

fun formatBytes(bytes: Long): String = when {
    bytes < 1024L -> "$bytes B"
    bytes < 1024L * 1024L -> "${bytes / 1024L} KB"
    else -> String.format(java.util.Locale.US, "%.1f MB", bytes / (1024.0 * 1024.0))
}
