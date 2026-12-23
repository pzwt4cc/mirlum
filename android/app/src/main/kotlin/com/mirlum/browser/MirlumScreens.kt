package com.mirlum.browser

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.text.SimpleDateFormat
import java.util.Calendar
import java.util.Date
import java.util.Locale

enum class ActiveScreen {
    BROWSER,
    BOOKMARKS,
    HISTORY,
    DOWNLOADS,
    SETTINGS,
}

@Composable
private fun ScreenHeader(
    colors: MirlumColors,
    title: String,
    onBack: () -> Unit,
    trailing: @Composable (() -> Unit)? = null,
) {
    Column(modifier = Modifier.fillMaxWidth().background(colors.chrome)) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(52.dp)
                .padding(horizontal = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                modifier = Modifier
                    .size(40.dp)
                    .clip(CircleShape)
                    .clickable(onClick = onBack),
                contentAlignment = Alignment.Center,
            ) {
                BackIcon(colors.text, 21.dp)
            }
            Spacer(Modifier.width(4.dp))
            BasicText(
                text = title,
                modifier = Modifier.weight(1f),
                style = TextStyle(
                    color = colors.text,
                    fontSize = 17.sp,
                    fontWeight = FontWeight.SemiBold,
                ),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            if (trailing != null) {
                trailing()
            }
        }
        Box(modifier = Modifier.fillMaxWidth().height(1.dp).background(colors.border))
    }
}

@Composable
fun BookmarksScreen(
    colors: MirlumColors,
    bookmarks: List<BookmarkItem>,
    onBack: () -> Unit,
    onOpenUrl: (String) -> Unit,
    onAddClick: () -> Unit,
    onEditClick: (BookmarkItem) -> Unit,
    onDelete: (Long) -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize().background(colors.canvas)) {
        ScreenHeader(
            colors = colors,
            title = str(R.string.bookmarks),
            onBack = onBack,
            trailing = {
                Box(
                    modifier = Modifier
                        .size(40.dp)
                        .clip(CircleShape)
                        .clickable(onClick = onAddClick),
                    contentAlignment = Alignment.Center,
                ) {
                    PlusIcon(colors.text, 20.dp)
                }
            },
        )

        if (bookmarks.isEmpty()) {
            EmptyState(colors, str(R.string.no_bookmarks)) {
                BookmarkIcon(colors.textMuted, filled = false, size = 32.dp)
            }
        } else {
            LazyColumn(
                modifier = Modifier.fillMaxWidth().weight(1f),
                contentPadding = PaddingValues(vertical = 8.dp, horizontal = 12.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                items(bookmarks, key = { it.id }) { item ->
                    val host = extractHost(item.url)
                    val displayTitle = item.title.ifBlank { host.ifBlank { item.url } }
                    val shape = RoundedCornerShape(12.dp)
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(shape)
                            .background(colors.surface)
                            .border(1.dp, colors.border, shape)
                            .clickable { onOpenUrl(item.url) }
                            .padding(start = 12.dp, end = 6.dp, top = 10.dp, bottom = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        MonogramBadge(colors, host, item.url)
                        Spacer(Modifier.width(12.dp))
                        Column(modifier = Modifier.weight(1f)) {
                            BasicText(
                                text = displayTitle,
                                style = TextStyle(
                                    color = colors.text,
                                    fontSize = 14.sp,
                                    fontWeight = FontWeight.Medium,
                                ),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            BasicText(
                                text = item.url,
                                style = TextStyle(color = colors.textMuted, fontSize = 12.sp),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                        Box(
                            modifier = Modifier
                                .size(34.dp)
                                .clip(CircleShape)
                                .clickable { onEditClick(item) },
                            contentAlignment = Alignment.Center,
                        ) {
                            EditIcon(colors.textSecondary, 16.dp)
                        }
                        Box(
                            modifier = Modifier
                                .size(34.dp)
                                .clip(CircleShape)
                                .clickable { onDelete(item.id) },
                            contentAlignment = Alignment.Center,
                        ) {
                            TrashIcon(colors.textSecondary, 16.dp)
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun HistoryScreen(
    colors: MirlumColors,
    history: List<HistoryItem>,
    onBack: () -> Unit,
    onOpenUrl: (String) -> Unit,
    onDeleteItem: (HistoryItem) -> Unit,
    onClearAll: () -> Unit,
) {
    var query by remember { mutableStateOf("") }
    val todayLabel = str(R.string.today)
    val yesterdayLabel = str(R.string.yesterday)
    val filtered = remember(history, query) {
        val q = query.trim().lowercase(Locale.ROOT)
        if (q.isEmpty()) history
        else history.filter {
            it.title.lowercase(Locale.ROOT).contains(q) || it.url.lowercase(Locale.ROOT).contains(q)
        }
    }
    val grouped = remember(filtered, todayLabel, yesterdayLabel) {
        filtered.groupBy { formatDateHeader(it.visitedAtMs, todayLabel, yesterdayLabel) }
    }

    Column(modifier = Modifier.fillMaxSize().background(colors.canvas)) {
        ScreenHeader(
            colors = colors,
            title = str(R.string.history),
            onBack = onBack,
            trailing = if (history.isNotEmpty()) {
                {
                    Box(
                        modifier = Modifier
                            .clip(RoundedCornerShape(8.dp))
                            .clickable(onClick = onClearAll)
                            .padding(horizontal = 10.dp, vertical = 6.dp),
                    ) {
                        BasicText(
                            text = str(R.string.clear_history),
                            style = TextStyle(color = colors.accent, fontSize = 13.sp, fontWeight = FontWeight.Medium),
                        )
                    }
                }
            } else {
                null
            },
        )

        if (history.isNotEmpty()) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 12.dp, vertical = 10.dp)
                    .height(42.dp)
                    .clip(RoundedCornerShape(10.dp))
                    .background(colors.surface)
                    .border(1.dp, colors.border, RoundedCornerShape(10.dp))
                    .padding(horizontal = 12.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                SearchIcon(colors.textMuted, 16.dp)
                Spacer(Modifier.width(8.dp))
                Box(modifier = Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                    if (query.isEmpty()) {
                        BasicText(
                            text = str(R.string.history_search),
                            style = TextStyle(color = colors.textMuted, fontSize = 14.sp),
                        )
                    }
                    BasicTextField(
                        value = query,
                        onValueChange = { query = it },
                        modifier = Modifier.fillMaxWidth(),
                        singleLine = true,
                        textStyle = TextStyle(color = colors.text, fontSize = 14.sp),
                        cursorBrush = SolidColor(colors.accent),
                    )
                }
                if (query.isNotEmpty()) {
                    Box(
                        modifier = Modifier
                            .size(28.dp)
                            .clip(CircleShape)
                            .clickable { query = "" },
                        contentAlignment = Alignment.Center,
                    ) {
                        CloseIcon(colors.textSecondary, 14.dp)
                    }
                }
            }
        }

        if (history.isEmpty()) {
            EmptyState(colors, str(R.string.no_history)) {
                HistoryIcon(colors.textMuted, 32.dp)
            }
        } else if (filtered.isEmpty()) {
            EmptyState(colors, str(R.string.no_matches)) {
                SearchIcon(colors.textMuted, 32.dp)
            }
        } else {
            LazyColumn(
                modifier = Modifier.fillMaxWidth().weight(1f),
                contentPadding = PaddingValues(start = 12.dp, end = 12.dp, bottom = 14.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                grouped.forEach { (dateLabel, entries) ->
                    item(key = "hdr_$dateLabel") {
                        BasicText(
                            text = dateLabel,
                            modifier = Modifier.padding(start = 4.dp, top = 8.dp, bottom = 2.dp),
                            style = TextStyle(
                                color = colors.textSecondary,
                                fontSize = 12.sp,
                                fontWeight = FontWeight.SemiBold,
                            ),
                        )
                    }
                    items(entries, key = { "${it.url}_${it.visitedAtMs}" }) { item ->
                        val host = extractHost(item.url)
                        val shape = RoundedCornerShape(12.dp)
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(shape)
                                .background(colors.surface)
                                .border(1.dp, colors.border, shape)
                                .clickable { onOpenUrl(item.url) }
                                .padding(start = 12.dp, end = 6.dp, top = 10.dp, bottom = 10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            MonogramBadge(colors, host, item.url)
                            Spacer(Modifier.width(12.dp))
                            Column(modifier = Modifier.weight(1f)) {
                                BasicText(
                                    text = item.title.ifBlank { host.ifBlank { item.url } },
                                    style = TextStyle(
                                        color = colors.text,
                                        fontSize = 14.sp,
                                        fontWeight = FontWeight.Medium,
                                    ),
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                BasicText(
                                    text = item.url,
                                    style = TextStyle(color = colors.textMuted, fontSize = 12.sp),
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                            Box(
                                modifier = Modifier
                                    .size(34.dp)
                                    .clip(CircleShape)
                                    .clickable { onDeleteItem(item) },
                                contentAlignment = Alignment.Center,
                            ) {
                                CloseIcon(colors.textSecondary, 14.dp)
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun DownloadsScreen(
    colors: MirlumColors,
    downloads: List<DownloadItem>,
    onBack: () -> Unit,
    onOpenDownload: (DownloadItem) -> Unit,
    onDeleteDownload: (Long) -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize().background(colors.canvas)) {
        ScreenHeader(
            colors = colors,
            title = str(R.string.downloads),
            onBack = onBack,
        )
        if (downloads.isEmpty()) {
            EmptyState(colors, str(R.string.no_downloads)) {
                DownloadIcon(colors.textMuted, 32.dp)
            }
        } else {
            LazyColumn(
                modifier = Modifier.fillMaxWidth().weight(1f),
                contentPadding = PaddingValues(12.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                items(downloads, key = { it.id }) { item ->
                    val statusText = when (item.status) {
                        DownloadStatus.DOWNLOADING -> str(R.string.download_downloading)
                        DownloadStatus.COMPLETED -> str(R.string.download_completed)
                        DownloadStatus.FAILED -> str(R.string.download_failed)
                    }
                    val shape = RoundedCornerShape(12.dp)
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(shape)
                            .background(colors.surface)
                            .border(1.dp, colors.border, shape)
                            .clickable { onOpenDownload(item) }
                            .padding(start = 12.dp, end = 6.dp, top = 12.dp, bottom = 12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Box(
                            modifier = Modifier
                                .size(34.dp)
                                .clip(RoundedCornerShape(8.dp))
                                .background(
                                    if (item.status == DownloadStatus.FAILED) colors.accentSoft else colors.active,
                                ),
                            contentAlignment = Alignment.Center,
                        ) {
                            DownloadIcon(
                                if (item.status == DownloadStatus.FAILED) colors.accent else colors.textSecondary,
                                18.dp,
                            )
                        }
                        Spacer(Modifier.width(12.dp))
                        Column(modifier = Modifier.weight(1f)) {
                            BasicText(
                                text = item.fileName,
                                style = TextStyle(
                                    color = colors.text,
                                    fontSize = 14.sp,
                                    fontWeight = FontWeight.Medium,
                                ),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            val meta = if (item.bytes > 0L) "$statusText · ${formatBytes(item.bytes)}" else statusText
                            BasicText(
                                text = meta,
                                style = TextStyle(
                                    color = if (item.status == DownloadStatus.FAILED) colors.accent else colors.textMuted,
                                    fontSize = 12.sp,
                                ),
                                maxLines = 1,
                            )
                        }
                        Box(
                            modifier = Modifier
                                .size(34.dp)
                                .clip(CircleShape)
                                .clickable { onDeleteDownload(item.id) },
                            contentAlignment = Alignment.Center,
                        ) {
                            TrashIcon(colors.textSecondary, 16.dp)
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun SettingsScreen(
    colors: MirlumColors,
    settings: AppSettings,
    statusMessage: String?,
    onBack: () -> Unit,
    onSetTheme: (ThemeMode) -> Unit,
    onSetLanguage: (AppLanguage) -> Unit,
    onSetSearchEngine: (SearchEngine) -> Unit,
    onClearHistory: () -> Unit,
    onClearCacheCookies: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize().background(colors.canvas)) {
        ScreenHeader(
            colors = colors,
            title = str(R.string.settings),
            onBack = onBack,
        )

        Column(
            modifier = Modifier
                .fillMaxWidth()
                .weight(1f)
                .verticalScroll(rememberScrollState())
                .padding(14.dp),
            verticalArrangement = Arrangement.spacedBy(18.dp),
        ) {
            if (!statusMessage.isNullOrBlank()) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(10.dp))
                        .background(colors.accentSoft)
                        .border(1.dp, colors.borderActive, RoundedCornerShape(10.dp))
                        .padding(horizontal = 14.dp, vertical = 10.dp),
                ) {
                    BasicText(
                        text = statusMessage,
                        style = TextStyle(color = colors.text, fontSize = 13.sp),
                    )
                }
            }

            SettingsSection(colors, str(R.string.theme)) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(10.dp))
                        .background(colors.surface)
                        .border(1.dp, colors.border, RoundedCornerShape(10.dp))
                        .padding(3.dp),
                    horizontalArrangement = Arrangement.spacedBy(3.dp),
                ) {
                    SegmentOption(Modifier.weight(1f), colors, str(R.string.theme_system), settings.themeMode == ThemeMode.SYSTEM) {
                        onSetTheme(ThemeMode.SYSTEM)
                    }
                    SegmentOption(Modifier.weight(1f), colors, str(R.string.theme_dark), settings.themeMode == ThemeMode.DARK) {
                        onSetTheme(ThemeMode.DARK)
                    }
                    SegmentOption(Modifier.weight(1f), colors, str(R.string.theme_light), settings.themeMode == ThemeMode.LIGHT) {
                        onSetTheme(ThemeMode.LIGHT)
                    }
                }
            }

            SettingsSection(colors, str(R.string.language)) {
                val shape = RoundedCornerShape(12.dp)
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(shape)
                        .background(colors.surface)
                        .border(1.dp, colors.border, shape),
                ) {
                    AppLanguage.entries.forEachIndexed { idx, lang ->
                        val label = if (lang == AppLanguage.SYSTEM) str(R.string.theme_system) else lang.label
                        RadioRow(
                            colors = colors,
                            label = label,
                            selected = settings.language == lang,
                            showDivider = idx < AppLanguage.entries.lastIndex,
                            onClick = { onSetLanguage(lang) },
                        )
                    }
                }
            }

            SettingsSection(colors, str(R.string.search_engine)) {
                val shape = RoundedCornerShape(12.dp)
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(shape)
                        .background(colors.surface)
                        .border(1.dp, colors.border, shape),
                ) {
                    SearchEngine.entries.forEachIndexed { idx, engine ->
                        RadioRow(
                            colors = colors,
                            label = engine.label,
                            selected = settings.searchEngine == engine,
                            showDivider = idx < SearchEngine.entries.lastIndex,
                            onClick = { onSetSearchEngine(engine) },
                        )
                    }
                }
            }

            SettingsSection(colors, str(R.string.privacy_data)) {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    ActionButtonRow(colors, str(R.string.clear_history), onClearHistory)
                    ActionButtonRow(colors, str(R.string.clear_cache_cookies), onClearCacheCookies)
                }
            }
        }
    }
}

@Composable
private fun SettingsSection(
    colors: MirlumColors,
    label: String,
    content: @Composable () -> Unit,
) {
    Column(modifier = Modifier.fillMaxWidth()) {
        BasicText(
            text = label,
            modifier = Modifier.padding(start = 4.dp, bottom = 8.dp),
            style = TextStyle(
                color = colors.textSecondary,
                fontSize = 12.sp,
                fontWeight = FontWeight.SemiBold,
            ),
        )
        content()
    }
}

@Composable
private fun SegmentOption(
    modifier: Modifier = Modifier,
    colors: MirlumColors,
    label: String,
    selected: Boolean,
    onClick: () -> Unit,
) {
    Box(
        modifier = modifier
            .clip(RoundedCornerShape(8.dp))
            .background(if (selected) colors.active else Color.Transparent)
            .border(1.dp, if (selected) colors.borderActive else Color.Transparent, RoundedCornerShape(8.dp))
            .clickable(onClick = onClick)
            .padding(vertical = 9.dp),
        contentAlignment = Alignment.Center,
    ) {
        BasicText(
            text = label,
            style = TextStyle(
                color = if (selected) colors.text else colors.textSecondary,
                fontSize = 13.sp,
                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
            ),
            maxLines = 1,
        )
    }
}

@Composable
private fun RadioRow(
    colors: MirlumColors,
    label: String,
    selected: Boolean,
    showDivider: Boolean,
    onClick: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxWidth()) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(46.dp)
                .clickable(onClick = onClick)
                .padding(horizontal = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            BasicText(
                text = label,
                modifier = Modifier.weight(1f),
                style = TextStyle(
                    color = if (selected) colors.text else colors.textSecondary,
                    fontSize = 14.sp,
                    fontWeight = if (selected) FontWeight.Medium else FontWeight.Normal,
                ),
            )
            Box(
                modifier = Modifier
                    .size(18.dp)
                    .clip(CircleShape)
                    .border(
                        width = 1.8.dp,
                        color = if (selected) colors.accent else colors.borderStrong,
                        shape = CircleShape,
                    ),
                contentAlignment = Alignment.Center,
            ) {
                if (selected) {
                    Box(
                        modifier = Modifier
                            .size(8.dp)
                            .clip(CircleShape)
                            .background(colors.accent),
                    )
                }
            }
        }
        if (showDivider) {
            Box(modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp).height(1.dp).background(colors.border))
        }
    }
}

@Composable
private fun ActionButtonRow(
    colors: MirlumColors,
    label: String,
    onClick: () -> Unit,
) {
    val shape = RoundedCornerShape(10.dp)
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .height(46.dp)
            .clip(shape)
            .background(colors.surface)
            .border(1.dp, colors.borderStrong, shape)
            .clickable(onClick = onClick)
            .padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        TrashIcon(colors.accent, 17.dp)
        Spacer(Modifier.width(12.dp))
        BasicText(
            text = label,
            style = TextStyle(color = colors.text, fontSize = 14.sp, fontWeight = FontWeight.Medium),
        )
    }
}

@Composable
fun BookmarkEditDialog(
    colors: MirlumColors,
    initialTitle: String,
    initialUrl: String,
    isEditing: Boolean,
    onDismiss: () -> Unit,
    onSave: (title: String, url: String) -> Unit,
) {
    var title by remember(initialTitle) { mutableStateOf(initialTitle) }
    var url by remember(initialUrl) { mutableStateOf(initialUrl) }
    val canSave = url.trim().isNotEmpty()

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(colors.scrim)
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = onDismiss,
            ),
        contentAlignment = Alignment.Center,
    ) {
        val shape = RoundedCornerShape(16.dp)
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 24.dp)
                .clip(shape)
                .background(colors.elevated)
                .border(1.dp, colors.borderStrong, shape)
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = {},
                )
                .padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            BasicText(
                text = str(if (isEditing) R.string.edit_bookmark else R.string.add_bookmark),
                style = TextStyle(color = colors.text, fontSize = 16.sp, fontWeight = FontWeight.SemiBold),
            )
            DialogField(colors, str(R.string.title_label), title) { title = it }
            DialogField(colors, str(R.string.url_label), url) { url = it }
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.End,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(
                    modifier = Modifier
                        .clip(RoundedCornerShape(8.dp))
                        .clickable(onClick = onDismiss)
                        .padding(horizontal = 14.dp, vertical = 9.dp),
                ) {
                    BasicText(str(R.string.cancel), style = TextStyle(color = colors.textSecondary, fontSize = 14.sp))
                }
                Spacer(Modifier.width(8.dp))
                Box(
                    modifier = Modifier
                        .clip(RoundedCornerShape(8.dp))
                        .background(if (canSave) colors.accent else colors.active)
                        .clickable(enabled = canSave) { onSave(title.trim(), url.trim()) }
                        .padding(horizontal = 16.dp, vertical = 9.dp),
                ) {
                    BasicText(
                        str(R.string.save),
                        style = TextStyle(
                            color = if (canSave) Color(0xFFF8F6F2) else colors.textMuted,
                            fontSize = 14.sp,
                            fontWeight = FontWeight.SemiBold,
                        ),
                    )
                }
            }
        }
    }
}

@Composable
private fun DialogField(
    colors: MirlumColors,
    label: String,
    value: String,
    onValueChange: (String) -> Unit,
) {
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        BasicText(label, style = TextStyle(color = colors.textSecondary, fontSize = 12.sp))
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(42.dp)
                .clip(RoundedCornerShape(10.dp))
                .background(colors.surface)
                .border(1.dp, colors.borderStrong, RoundedCornerShape(10.dp))
                .padding(horizontal = 12.dp),
            contentAlignment = Alignment.CenterStart,
        ) {
            BasicTextField(
                value = value,
                onValueChange = onValueChange,
                modifier = Modifier.fillMaxWidth(),
                singleLine = true,
                textStyle = TextStyle(color = colors.text, fontSize = 14.sp),
                cursorBrush = SolidColor(colors.accent),
            )
        }
    }
}

@Composable
fun MonogramBadge(
    colors: MirlumColors,
    host: String,
    url: String,
    sizeDp: Int = 34,
) {
    val letter = host.firstOrNull()?.uppercase()
    Box(
        modifier = Modifier
            .size(sizeDp.dp)
            .clip(RoundedCornerShape(10.dp))
            .background(colors.active)
            .border(1.dp, colors.border, RoundedCornerShape(10.dp)),
        contentAlignment = Alignment.Center,
    ) {
        if (url.isBlank() || url == START_PAGE || letter == null) {
            GlobeIcon(colors.textSecondary, (sizeDp / 2).dp)
        } else {
            BasicText(
                text = letter,
                style = TextStyle(
                    color = colors.text,
                    fontSize = (sizeDp * 0.42f).sp,
                    fontWeight = FontWeight.SemiBold,
                ),
            )
        }
    }
}

@Composable
private fun EmptyState(
    colors: MirlumColors,
    text: String,
    icon: @Composable () -> Unit,
) {
    Column(
        modifier = Modifier.fillMaxSize().padding(32.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        icon()
        Spacer(Modifier.height(12.dp))
        BasicText(
            text = text,
            style = TextStyle(color = colors.textSecondary, fontSize = 14.sp),
        )
    }
}

private fun formatDateHeader(timestampMs: Long, today: String, yesterday: String): String {
    val cal = Calendar.getInstance()
    val nowYear = cal.get(Calendar.YEAR)
    val nowDay = cal.get(Calendar.DAY_OF_YEAR)
    cal.timeInMillis = timestampMs
    val y = cal.get(Calendar.YEAR)
    val d = cal.get(Calendar.DAY_OF_YEAR)
    return when {
        y == nowYear && d == nowDay -> today
        y == nowYear && d == nowDay - 1 -> yesterday
        else -> SimpleDateFormat("dd MMM yyyy", Locale.getDefault()).format(Date(timestampMs))
    }
}
