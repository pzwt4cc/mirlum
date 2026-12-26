package com.mirlum.browser

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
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
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import android.graphics.Bitmap
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.onSizeChanged
import kotlinx.coroutines.launch
import kotlin.math.abs
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.mozilla.geckoview.GeckoSession
import java.net.URI
import java.util.Locale

class BrowserTab(
    val id: Long,
    val session: GeckoSession,
    val isIncognito: Boolean,
    initialUrl: String = START_PAGE,
    initialTitle: String = "",
    var pendingUrl: String? = null,
) {
    var url by mutableStateOf(initialUrl)
    var title by mutableStateOf(initialTitle)
    var canGoBack by mutableStateOf(false)
    var canGoForward by mutableStateOf(false)
    var isLoading by mutableStateOf(false)
    var loadProgress by mutableIntStateOf(0)
    // Memory-only preview bitmap so private tabs never write screenshots to disk.
    var thumbnail by mutableStateOf<Bitmap?>(null)
}

enum class SuggestionKind {
    TAB,
    BOOKMARK,
    HISTORY,
}

data class SuggestionItem(
    val kind: SuggestionKind,
    val title: String,
    val url: String,
    val tabId: Long? = null,
)

fun buildSuggestions(
    query: String,
    tabs: List<BrowserTab>,
    bookmarks: List<BookmarkItem>,
    history: List<HistoryItem>,
    incognito: Boolean,
    limit: Int = 6,
): List<SuggestionItem> {
    val q = query.trim().lowercase(Locale.ROOT)
    if (q.isEmpty()) return emptyList()
    val out = ArrayList<SuggestionItem>(limit)
    val seenUrls = HashSet<String>()
    val seenTitles = HashSet<String>()

    fun tryAdd(kind: SuggestionKind, rawTitle: String, url: String, tabId: Long? = null) {
        val urlKey = normalizeTileUrl(url)
        val cleanTitle = rawTitle.trim().ifBlank { extractHost(url).ifBlank { url } }
        val host = extractHost(url).lowercase(Locale.ROOT)
        val titleKey = "$host|${cleanTitle.lowercase(Locale.ROOT)}"
        if (!seenUrls.add(urlKey)) return
        if (rawTitle.isNotBlank() && !seenTitles.add(titleKey)) return
        out.add(SuggestionItem(kind = kind, title = cleanTitle, url = url, tabId = tabId))
    }

    for (tab in tabs) {
        if (out.size >= limit) return out
        if (isStartPage(tab.url) || tab.isIncognito != incognito) continue
        val match = tab.title.lowercase(Locale.ROOT).contains(q) ||
            tab.url.lowercase(Locale.ROOT).contains(q)
        if (match) tryAdd(SuggestionKind.TAB, tab.title, tab.url, tab.id)
    }

    for (bm in bookmarks) {
        if (out.size >= limit) return out
        val match = bm.title.lowercase(Locale.ROOT).contains(q) ||
            bm.url.lowercase(Locale.ROOT).contains(q)
        if (match) tryAdd(SuggestionKind.BOOKMARK, bm.title, bm.url)
    }

    val sortedHistory = history.sortedWith(
        compareByDescending<HistoryItem> { it.visitCount }
            .thenByDescending { it.visitedAtMs },
    )
    for (h in sortedHistory) {
        if (out.size >= limit) return out
        val match = h.title.lowercase(Locale.ROOT).contains(q) ||
            h.url.lowercase(Locale.ROOT).contains(q)
        if (match) tryAdd(SuggestionKind.HISTORY, h.title, h.url)
    }

    return out
}

fun buildRecentSuggestions(
    history: List<HistoryItem>,
    limit: Int = 12,
): List<SuggestionItem> {
    val out = ArrayList<SuggestionItem>(limit)
    val seenUrls = HashSet<String>()
    val seenTitles = HashSet<String>()
    for (h in history) {
        if (out.size >= limit) break
        val urlKey = normalizeTileUrl(h.url)
        val cleanTitle = h.title.trim().ifBlank { extractHost(h.url).ifBlank { h.url } }
        val host = extractHost(h.url).lowercase(Locale.ROOT)
        val titleKey = "$host|${cleanTitle.lowercase(Locale.ROOT)}"
        if (!seenUrls.add(urlKey)) continue
        if (h.title.isNotBlank() && !seenTitles.add(titleKey)) continue
        out.add(SuggestionItem(kind = SuggestionKind.HISTORY, title = cleanTitle, url = h.url))
    }
    return out
}

private fun looksLikeDirectUrl(raw: String): Boolean {
    val input = raw.trim()
    if (input.isEmpty()) return false
    if (input.startsWith("http://", ignoreCase = true) ||
        input.startsWith("https://", ignoreCase = true)
    ) return true
    return input.none(Char::isWhitespace) &&
        input.contains('.') &&
        !input.startsWith('.') &&
        !input.endsWith('.')
}

fun isStartPage(url: String): Boolean = url.isBlank() || url == START_PAGE

fun tabDisplayTitle(tab: BrowserTab, fallback: String): String {
    if (tab.title.isNotBlank()) return tab.title.trim()
    val host = extractHost(tab.url)
    return host.ifBlank { fallback }
}

fun extractHost(url: String): String {
    if (isStartPage(url)) return ""
    return try {
        URI(url).host?.removePrefix("www.").orEmpty()
    } catch (_: Throwable) {
        ""
    }
}

@Composable
private fun TabsCounterButton(
    colors: MirlumColors,
    tabCount: Int,
    onClick: () -> Unit,
) {
    Box(
        modifier = Modifier
            .size(40.dp)
            .clip(RoundedCornerShape(8.dp))
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Box(
            modifier = Modifier
                .size(21.dp)
                .border(1.6.dp, colors.text, RoundedCornerShape(5.dp)),
            contentAlignment = Alignment.Center,
        ) {
            val label = if (tabCount > 99) "\u221E" else tabCount.toString()
            BasicText(
                text = label,
                style = TextStyle(
                    color = colors.text,
                    fontSize = if (tabCount > 9) 9.sp else 11.sp,
                    fontWeight = FontWeight.SemiBold,
                ),
                maxLines = 1,
            )
        }
    }
}

@Composable
fun SuggestionsCard(
    colors: MirlumColors,
    items: List<SuggestionItem>,
    onPick: (SuggestionItem) -> Unit,
    modifier: Modifier = Modifier,
) {
    if (items.isEmpty()) return
    val shape = RoundedCornerShape(12.dp)
    Column(
        modifier = modifier
            .fillMaxWidth()
            .clip(shape)
            .background(colors.elevated)
            .border(1.dp, colors.borderStrong, shape)
            .padding(vertical = 4.dp),
    ) {
        items.forEachIndexed { idx, item ->
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clickable { onPick(item) }
                    .padding(horizontal = 12.dp, vertical = 9.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                when (item.kind) {
                    SuggestionKind.TAB -> ExternalIcon(colors.accent, 15.dp)
                    SuggestionKind.BOOKMARK -> BookmarkIcon(colors.textSecondary, filled = true, size = 15.dp)
                    SuggestionKind.HISTORY -> HistoryIcon(colors.textMuted, 15.dp)
                }
                Spacer(Modifier.width(10.dp))
                Column(modifier = Modifier.weight(1f)) {
                    BasicText(
                        text = item.title,
                        style = TextStyle(
                            color = colors.text,
                            fontSize = 13.sp,
                            fontWeight = FontWeight.Medium,
                        ),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    BasicText(
                        text = extractHost(item.url).ifBlank { item.url },
                        style = TextStyle(color = colors.textMuted, fontSize = 11.sp),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                if (item.kind == SuggestionKind.TAB) {
                    BasicText(
                        text = str(R.string.suggestion_switch),
                        style = TextStyle(color = colors.accent, fontSize = 11.sp, fontWeight = FontWeight.Medium),
                    )
                } else if (item.kind == SuggestionKind.BOOKMARK) {
                    BasicText(
                        text = str(R.string.suggestion_bookmark),
                        style = TextStyle(color = colors.textMuted, fontSize = 11.sp),
                    )
                }
            }
            if (idx < items.lastIndex) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 12.dp)
                        .height(1.dp)
                        .background(colors.border),
                )
            }
        }
    }
}

@Composable
fun MobileToolbar(
    colors: MirlumColors,
    displayText: String,
    currentUrl: String,
    isIncognito: Boolean,
    tabCount: Int,
    isLoading: Boolean,
    loadProgress: Int,
    onOpenSearch: () -> Unit,
    onOpenTabs: () -> Unit,
    onOpenMenu: () -> Unit,
) {
    val isHttps = currentUrl.startsWith("https://", ignoreCase = true)
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .background(colors.chrome),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(start = 10.dp, end = 4.dp, top = 7.dp, bottom = 7.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Row(
                modifier = Modifier
                    .weight(1f)
                    .height(40.dp)
                    .clip(RoundedCornerShape(10.dp))
                    .background(colors.surface)
                    .border(1.dp, colors.border, RoundedCornerShape(10.dp))
                    .clickable(onClick = onOpenSearch)
                    .padding(horizontal = 11.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                when {
                    isIncognito -> IncognitoIcon(color = colors.accent, size = 16.dp)
                    isHttps -> LockIcon(color = colors.textSecondary, size = 14.dp)
                    else -> GlobeIcon(color = colors.textMuted, size = 15.dp)
                }
                Spacer(Modifier.width(8.dp))
                BasicText(
                    text = displayText.ifEmpty { str(R.string.address_placeholder) },
                    modifier = Modifier.weight(1f),
                    style = TextStyle(
                        color = if (displayText.isNotEmpty()) colors.text else colors.textMuted,
                        fontSize = 14.sp,
                    ),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }

            Spacer(Modifier.width(4.dp))
            TabsCounterButton(colors, tabCount, onOpenTabs)
            Box(
                modifier = Modifier
                    .size(40.dp)
                    .clip(RoundedCornerShape(8.dp))
                    .clickable(onClick = onOpenMenu),
                contentAlignment = Alignment.Center,
            ) {
                MoreVerticalIcon(color = colors.text, size = 20.dp)
            }
        }

        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(2.dp)
                .background(colors.border),
        ) {
            if (isLoading) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth(fraction = (loadProgress / 100f).coerceIn(0.05f, 1f))
                        .height(2.dp)
                        .background(colors.accent),
                )
            }
        }
    }
}

@Composable
fun SearchOverlay(
    visible: Boolean,
    colors: MirlumColors,
    reducedMotion: Boolean,
    isIncognito: Boolean,
    initialText: String,
    tabs: List<BrowserTab>,
    bookmarks: List<BookmarkItem>,
    history: List<HistoryItem>,
    onSubmit: (String) -> Unit,
    onPickSuggestion: (SuggestionItem) -> Unit,
    onDismiss: () -> Unit,
) {
    val duration = if (reducedMotion) 0 else 150
    AnimatedVisibility(
        visible = visible,
        enter = fadeIn(tween(duration, easing = FastOutSlowInEasing)),
        exit = fadeOut(tween(duration, easing = FastOutSlowInEasing)),
    ) {
        val focusRequester = remember { FocusRequester() }
        var fieldValue by remember(initialText) {
            mutableStateOf(
                TextFieldValue(
                    text = initialText,
                    selection = TextRange(0, initialText.length),
                ),
            )
        }
        LaunchedEffect(Unit) {
            focusRequester.requestFocus()
        }

        val query = fieldValue.text.trim()
        val isEditingNew = query.isNotEmpty() && query != initialText.trim()
        val suggestions = remember(query, isEditingNew, tabs, bookmarks, history, isIncognito) {
            if (isEditingNew) {
                buildSuggestions(query, tabs, bookmarks, history, isIncognito, limit = 10)
            } else {
                emptyList()
            }
        }
        val recentItems = remember(isEditingNew, history) {
            if (isEditingNew) emptyList() else buildRecentSuggestions(history, limit = 15)
        }

        Column(
            modifier = Modifier
                .fillMaxSize()
                .background(colors.canvas)
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = onDismiss,
                ),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .background(colors.chrome)
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = {},
                    )
                    .padding(horizontal = 10.dp, vertical = 7.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Row(
                    modifier = Modifier
                        .weight(1f)
                        .height(42.dp)
                        .clip(RoundedCornerShape(10.dp))
                        .background(colors.surface)
                        .border(1.dp, colors.borderActive, RoundedCornerShape(10.dp))
                        .padding(start = 11.dp, end = 4.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    if (isIncognito) {
                        IncognitoIcon(color = colors.accent, size = 16.dp)
                    } else {
                        SearchIcon(color = colors.textSecondary, size = 16.dp)
                    }
                    Spacer(Modifier.width(8.dp))
                    Box(
                        modifier = Modifier.weight(1f),
                        contentAlignment = Alignment.CenterStart,
                    ) {
                        if (fieldValue.text.isEmpty()) {
                            BasicText(
                                text = str(R.string.address_placeholder),
                                style = TextStyle(color = colors.textMuted, fontSize = 15.sp),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                        BasicTextField(
                            value = fieldValue,
                            onValueChange = { fieldValue = it },
                            modifier = Modifier
                                .fillMaxWidth()
                                .focusRequester(focusRequester),
                            singleLine = true,
                            textStyle = TextStyle(color = colors.text, fontSize = 15.sp),
                            cursorBrush = SolidColor(colors.accent),
                            keyboardOptions = KeyboardOptions(
                                keyboardType = KeyboardType.Uri,
                                imeAction = ImeAction.Go,
                            ),
                            keyboardActions = KeyboardActions(
                                onGo = {
                                    if (query.isNotEmpty()) onSubmit(query)
                                },
                            ),
                        )
                    }
                    if (fieldValue.text.isNotEmpty()) {
                        Box(
                            modifier = Modifier
                                .size(32.dp)
                                .clip(CircleShape)
                                .clickable { fieldValue = TextFieldValue("") },
                            contentAlignment = Alignment.Center,
                        ) {
                            CloseIcon(color = colors.textSecondary, size = 15.dp)
                        }
                    }
                }
            }

            Box(modifier = Modifier.fillMaxWidth().height(1.dp).background(colors.border))

            LazyColumn(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f)
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = onDismiss,
                    ),
                contentPadding = PaddingValues(vertical = 8.dp),
            ) {
                if (isEditingNew) {
                    item(key = "submit_query") {
                        val directUrl = looksLikeDirectUrl(query)
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable { onSubmit(query) }
                                .padding(horizontal = 16.dp, vertical = 12.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Box(
                                modifier = Modifier
                                    .size(32.dp)
                                    .clip(CircleShape)
                                    .background(colors.accentSoft),
                                contentAlignment = Alignment.Center,
                            ) {
                                if (directUrl) {
                                    GlobeIcon(colors.accent, 16.dp)
                                } else {
                                    SearchIcon(colors.accent, 16.dp)
                                }
                            }
                            Spacer(Modifier.width(12.dp))
                            BasicText(
                                text = query,
                                modifier = Modifier.weight(1f),
                                style = TextStyle(
                                    color = colors.text,
                                    fontSize = 14.sp,
                                    fontWeight = FontWeight.Medium,
                                ),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            Spacer(Modifier.width(8.dp))
                            BasicText(
                                text = str(if (directUrl) R.string.open_address else R.string.search_for),
                                style = TextStyle(
                                    color = colors.accent,
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.Medium,
                                ),
                            )
                        }
                    }
                    items(suggestions, key = { "${it.kind}_${it.url}" }) { item ->
                        SearchOverlayRow(colors, item) { onPickSuggestion(item) }
                    }
                } else {
                    if (recentItems.isNotEmpty()) {
                        item(key = "recent_header") {
                            BasicText(
                                text = str(R.string.recent),
                                modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
                                style = TextStyle(
                                    color = colors.textMuted,
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.SemiBold,
                                ),
                            )
                        }
                        items(recentItems, key = { "rec_${it.url}" }) { item ->
                            SearchOverlayRow(colors, item) { onPickSuggestion(item) }
                        }
                    } else {
                        item(key = "no_recent") {
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(vertical = 48.dp, horizontal = 24.dp),
                                contentAlignment = Alignment.Center,
                            ) {
                                BasicText(
                                    text = str(R.string.no_history),
                                    style = TextStyle(color = colors.textMuted, fontSize = 14.sp),
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun SearchOverlayRow(
    colors: MirlumColors,
    item: SuggestionItem,
    onClick: () -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable(onClick = onClick)
            .padding(horizontal = 16.dp, vertical = 11.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .size(32.dp)
                .clip(CircleShape)
                .background(colors.surface),
            contentAlignment = Alignment.Center,
        ) {
            when (item.kind) {
                SuggestionKind.TAB -> ExternalIcon(colors.accent, 15.dp)
                SuggestionKind.BOOKMARK -> BookmarkIcon(colors.textSecondary, filled = true, size = 15.dp)
                SuggestionKind.HISTORY -> HistoryIcon(colors.textMuted, 15.dp)
            }
        }
        Spacer(Modifier.width(12.dp))
        Column(modifier = Modifier.weight(1f)) {
            BasicText(
                text = item.title,
                style = TextStyle(
                    color = colors.text,
                    fontSize = 14.sp,
                    fontWeight = FontWeight.Normal,
                ),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            BasicText(
                text = extractHost(item.url).ifBlank { item.url },
                style = TextStyle(color = colors.textMuted, fontSize = 12.sp),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        if (item.kind == SuggestionKind.TAB) {
            Spacer(Modifier.width(8.dp))
            BasicText(
                text = str(R.string.suggestion_switch),
                style = TextStyle(color = colors.accent, fontSize = 12.sp, fontWeight = FontWeight.Medium),
            )
        } else if (item.kind == SuggestionKind.BOOKMARK) {
            Spacer(Modifier.width(8.dp))
            BasicText(
                text = str(R.string.suggestion_bookmark),
                style = TextStyle(color = colors.textMuted, fontSize = 11.sp),
            )
        }
    }
}

@Composable
fun FindInPageBar(
    colors: MirlumColors,
    query: String,
    matchLabel: String,
    onQueryChange: (String) -> Unit,
    onPrev: () -> Unit,
    onNext: () -> Unit,
    onClose: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxWidth().background(colors.elevated)) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 10.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Row(
                modifier = Modifier
                    .weight(1f)
                    .height(36.dp)
                    .clip(RoundedCornerShape(8.dp))
                    .background(colors.surface)
                    .border(1.dp, colors.borderStrong, RoundedCornerShape(8.dp))
                    .padding(horizontal = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                SearchIcon(colors.textMuted, 15.dp)
                Spacer(Modifier.width(8.dp))
                Box(modifier = Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                    if (query.isEmpty()) {
                        BasicText(
                            text = str(R.string.find_placeholder),
                            style = TextStyle(color = colors.textMuted, fontSize = 13.sp),
                            maxLines = 1,
                        )
                    }
                    BasicTextField(
                        value = query,
                        onValueChange = onQueryChange,
                        modifier = Modifier.fillMaxWidth(),
                        singleLine = true,
                        textStyle = TextStyle(color = colors.text, fontSize = 13.sp),
                        cursorBrush = SolidColor(colors.accent),
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                        keyboardActions = KeyboardActions(onSearch = { onNext() }),
                    )
                }
                if (matchLabel.isNotEmpty()) {
                    Spacer(Modifier.width(6.dp))
                    BasicText(
                        text = matchLabel,
                        style = TextStyle(color = colors.textSecondary, fontSize = 11.sp),
                        maxLines = 1,
                    )
                }
            }
            Spacer(Modifier.width(4.dp))
            Box(
                modifier = Modifier
                    .size(34.dp)
                    .clip(RoundedCornerShape(8.dp))
                    .clickable(enabled = query.isNotEmpty(), onClick = onPrev),
                contentAlignment = Alignment.Center,
            ) {
                ChevronUpIcon(if (query.isNotEmpty()) colors.text else colors.textMuted, 18.dp)
            }
            Box(
                modifier = Modifier
                    .size(34.dp)
                    .clip(RoundedCornerShape(8.dp))
                    .clickable(enabled = query.isNotEmpty(), onClick = onNext),
                contentAlignment = Alignment.Center,
            ) {
                ChevronDownIcon(if (query.isNotEmpty()) colors.text else colors.textMuted, 18.dp)
            }
            Box(
                modifier = Modifier
                    .size(34.dp)
                    .clip(RoundedCornerShape(8.dp))
                    .clickable(onClick = onClose),
                contentAlignment = Alignment.Center,
            ) {
                CloseIcon(colors.textSecondary, 16.dp)
            }
        }
        Box(modifier = Modifier.fillMaxWidth().height(1.dp).background(colors.border))
    }
}

@Composable
fun StartPageView(
    colors: MirlumColors,
    isIncognito: Boolean,
    tabCount: Int,
    tiles: List<StartPageTile>,
    showAddTile: Boolean,
    onOpenSearch: () -> Unit,
    onOpenTile: (StartPageTile) -> Unit,
    onLongPressTile: (StartPageTile) -> Unit,
    onAddTile: () -> Unit,
    onToggleIncognito: () -> Unit,
    onOpenTabs: () -> Unit,
    onOpenMenu: () -> Unit,
) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(colors.canvas),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(start = 6.dp, end = 6.dp, top = 8.dp, bottom = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                modifier = Modifier
                    .size(40.dp)
                    .clip(RoundedCornerShape(8.dp))
                    .clickable(onClick = onToggleIncognito),
                contentAlignment = Alignment.Center,
            ) {
                Box(
                    modifier = Modifier
                        .size(28.dp)
                        .clip(RoundedCornerShape(7.dp))
                        .background(if (isIncognito) colors.accentSoft else Color.Transparent)
                        .border(
                            width = 1.5.dp,
                            color = if (isIncognito) colors.accent else colors.textSecondary,
                            shape = RoundedCornerShape(7.dp),
                        ),
                    contentAlignment = Alignment.Center,
                ) {
                    IncognitoIcon(
                        color = if (isIncognito) colors.accent else colors.text,
                        size = 18.dp,
                    )
                }
            }
            Spacer(Modifier.weight(1f))
            TabsCounterButton(colors, tabCount, onOpenTabs)
            Box(
                modifier = Modifier
                    .size(40.dp)
                    .clip(RoundedCornerShape(8.dp))
                    .clickable(onClick = onOpenMenu),
                contentAlignment = Alignment.Center,
            ) {
                MoreVerticalIcon(color = colors.text, size = 20.dp)
            }
        }

        Column(
            modifier = Modifier
                .fillMaxWidth()
                .weight(1f)
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 24.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Spacer(Modifier.height(52.dp))

            Image(
                painter = painterResource(R.drawable.ic_mirlum_logo),
                contentDescription = str(R.string.app_name),
                modifier = Modifier
                    .size(68.dp)
                    .clip(RoundedCornerShape(18.dp))
                    .border(1.dp, colors.borderStrong, RoundedCornerShape(18.dp)),
            )

            Spacer(Modifier.height(14.dp))

            BasicText(
                text = str(R.string.app_name).uppercase(Locale.ROOT),
                style = TextStyle(
                    color = colors.text,
                    fontSize = 19.sp,
                    fontWeight = FontWeight.SemiBold,
                    letterSpacing = 1.6.sp,
                ),
            )

            if (isIncognito) {
                Spacer(Modifier.height(6.dp))
                BasicText(
                    text = str(R.string.incognito_mode),
                    style = TextStyle(color = colors.textMuted, fontSize = 13.sp),
                )
            }

            Spacer(Modifier.height(26.dp))

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(50.dp)
                    .clip(RoundedCornerShape(12.dp))
                    .background(colors.surface)
                    .border(1.dp, colors.borderStrong, RoundedCornerShape(12.dp))
                    .clickable(onClick = onOpenSearch)
                    .padding(horizontal = 15.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                SearchIcon(colors.textSecondary, 18.dp)
                Spacer(Modifier.width(10.dp))
                BasicText(
                    text = str(R.string.address_placeholder),
                    modifier = Modifier.weight(1f),
                    style = TextStyle(color = colors.textMuted, fontSize = 15.sp),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }

            Spacer(Modifier.height(28.dp))

            if (!isIncognito) {
                val totalSlots = tiles.size + if (showAddTile) 1 else 0
                if (totalSlots > 0) {
                    val rows = (totalSlots + 3) / 4
                    Column(
                        modifier = Modifier.fillMaxWidth(),
                        verticalArrangement = Arrangement.spacedBy(16.dp),
                    ) {
                        for (r in 0 until rows) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                for (c in 0 until 4) {
                                    val idx = r * 4 + c
                                    if (idx < tiles.size) {
                                        val tile = tiles[idx]
                                        val host = extractHost(tile.url)
                                        val label = tile.title.ifBlank { host.ifBlank { tile.url } }
                                        QuickTile(
                                            modifier = Modifier.weight(1f),
                                            colors = colors,
                                            label = label,
                                            onClick = { onOpenTile(tile) },
                                            onLongClick = { onLongPressTile(tile) },
                                        ) {
                                            Box {
                                                MonogramBadge(colors, host, tile.url, sizeDp = 48)
                                                if (tile.isCustom) {
                                                    Box(
                                                        modifier = Modifier
                                                            .align(Alignment.TopEnd)
                                                            .padding(4.dp)
                                                            .size(6.dp)
                                                            .clip(CircleShape)
                                                            .background(colors.accent),
                                                    )
                                                }
                                            }
                                        }
                                    } else if (showAddTile && idx == tiles.size) {
                                        QuickTile(
                                            modifier = Modifier.weight(1f),
                                            colors = colors,
                                            label = str(R.string.add),
                                            onClick = onAddTile,
                                            onLongClick = null,
                                        ) {
                                            Box(
                                                modifier = Modifier
                                                    .size(48.dp)
                                                    .clip(RoundedCornerShape(12.dp))
                                                    .background(colors.surface)
                                                    .border(1.dp, colors.borderStrong, RoundedCornerShape(12.dp)),
                                                contentAlignment = Alignment.Center,
                                            ) {
                                                PlusIcon(colors.textSecondary, 20.dp)
                                            }
                                        }
                                    } else {
                                        Spacer(Modifier.weight(1f))
                                    }
                                }
                            }
                        }
                    }
                }

            }

            Spacer(Modifier.height(36.dp))
        }
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun QuickTile(
    modifier: Modifier = Modifier,
    colors: MirlumColors,
    label: String,
    onClick: () -> Unit,
    onLongClick: (() -> Unit)?,
    badge: @Composable () -> Unit,
) {
    Column(
        modifier = modifier
            .clip(RoundedCornerShape(12.dp))
            .then(
                if (onLongClick != null) {
                    Modifier.combinedClickable(onClick = onClick, onLongClick = onLongClick)
                } else {
                    Modifier.clickable(onClick = onClick)
                },
            )
            .padding(vertical = 4.dp, horizontal = 2.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        badge()
        Spacer(Modifier.height(6.dp))
        BasicText(
            text = label,
            style = TextStyle(color = colors.textSecondary, fontSize = 11.sp, textAlign = TextAlign.Center),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
fun TileActionDialog(
    colors: MirlumColors,
    tile: StartPageTile,
    onDismiss: () -> Unit,
    onOpenNewTab: () -> Unit,
    onEdit: () -> Unit,
    onPin: () -> Unit,
    onRemove: () -> Unit,
) {
    val host = extractHost(tile.url)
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
        val shape = RoundedCornerShape(14.dp)
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 28.dp)
                .clip(shape)
                .background(colors.elevated)
                .border(1.dp, colors.borderStrong, shape)
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = {},
                )
                .padding(vertical = 8.dp),
        ) {
            Column(modifier = Modifier.padding(horizontal = 16.dp, vertical = 10.dp)) {
                BasicText(
                    text = tile.title.ifBlank { host.ifBlank { tile.url } },
                    style = TextStyle(color = colors.text, fontSize = 15.sp, fontWeight = FontWeight.SemiBold),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Spacer(Modifier.height(2.dp))
                BasicText(
                    text = host.ifBlank { tile.url },
                    style = TextStyle(color = colors.textMuted, fontSize = 12.sp),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            Box(modifier = Modifier.fillMaxWidth().height(1.dp).background(colors.border))
            PopupMenuItem(colors, str(R.string.open_in_new_tab), onOpenNewTab) {
                ExternalIcon(colors.textSecondary, 18.dp)
            }
            if (tile.isCustom) {
                PopupMenuItem(colors, str(R.string.edit_shortcut), onEdit) {
                    EditIcon(colors.textSecondary, 17.dp)
                }
                PopupMenuItem(colors, str(R.string.remove_shortcut), onRemove, danger = true) {
                    TrashIcon(Color(0xFFD45A65), 17.dp)
                }
            } else {
                PopupMenuItem(colors, str(R.string.pin_to_home), onPin) {
                    PinIcon(colors.textSecondary, 18.dp)
                }
                PopupMenuItem(colors, str(R.string.remove_from_recent), onRemove, danger = true) {
                    TrashIcon(Color(0xFFD45A65), 17.dp)
                }
            }
        }
    }
}

@Composable
fun StartPageCustomizeOverlay(
    visible: Boolean,
    colors: MirlumColors,
    reducedMotion: Boolean,
    mode: ShortcutsMode,
    limit: Int,
    shortcuts: List<ShortcutItem>,
    onSetMode: (ShortcutsMode) -> Unit,
    onSetLimit: (Int) -> Unit,
    onAddShortcut: () -> Unit,
    onEditShortcut: (ShortcutItem) -> Unit,
    onRemoveShortcut: (Long) -> Unit,
    onDismiss: () -> Unit,
) {
    val duration = if (reducedMotion) 0 else 200
    AnimatedVisibility(
        visible = visible,
        enter = fadeIn(tween(duration, easing = FastOutSlowInEasing)),
        exit = fadeOut(tween(duration, easing = FastOutSlowInEasing)),
    ) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(colors.scrim)
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = onDismiss,
                ),
            contentAlignment = Alignment.BottomCenter,
        ) {
            val shape = RoundedCornerShape(topStart = 18.dp, topEnd = 18.dp)
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(max = 520.dp)
                    .clip(shape)
                    .background(colors.elevated)
                    .border(1.dp, colors.borderStrong, shape)
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = {},
                    )
                    .padding(horizontal = 16.dp, vertical = 14.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    BasicText(
                        text = str(R.string.customize_start_page),
                        modifier = Modifier.weight(1f),
                        style = TextStyle(color = colors.text, fontSize = 16.sp, fontWeight = FontWeight.SemiBold),
                    )
                    Box(
                        modifier = Modifier
                            .size(34.dp)
                            .clip(CircleShape)
                            .clickable(onClick = onDismiss),
                        contentAlignment = Alignment.Center,
                    ) {
                        CloseIcon(colors.textSecondary, 17.dp)
                    }
                }

                Spacer(Modifier.height(12.dp))

                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .verticalScroll(rememberScrollState()),
                    verticalArrangement = Arrangement.spacedBy(16.dp),
                ) {
                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        BasicText(
                            text = str(R.string.shortcuts_source),
                            style = TextStyle(color = colors.textSecondary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold),
                        )
                        val options = listOf(
                            ShortcutsMode.CUSTOM to str(R.string.mode_custom),
                            ShortcutsMode.RECENT to str(R.string.mode_recent),
                            ShortcutsMode.MIXED to str(R.string.mode_mixed),
                        )
                        val cardShape = RoundedCornerShape(10.dp)
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(cardShape)
                                .background(colors.surface)
                                .border(1.dp, colors.border, cardShape),
                        ) {
                            options.forEachIndexed { idx, (opt, label) ->
                                val selected = mode == opt
                                Row(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .height(42.dp)
                                        .background(if (selected) colors.active else Color.Transparent)
                                        .clickable { onSetMode(opt) }
                                        .padding(horizontal = 12.dp),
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
                                    if (selected) CheckIcon(colors.accent, 17.dp)
                                }
                                if (idx < options.lastIndex) {
                                    Box(modifier = Modifier.fillMaxWidth().height(1.dp).background(colors.border))
                                }
                            }
                        }
                    }

                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        BasicText(
                            text = str(R.string.shortcuts_count),
                            style = TextStyle(color = colors.textSecondary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold),
                        )
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(10.dp))
                                .background(colors.surface)
                                .border(1.dp, colors.border, RoundedCornerShape(10.dp))
                                .padding(3.dp),
                            horizontalArrangement = Arrangement.spacedBy(3.dp),
                        ) {
                            SHORTCUTS_LIMIT_PRESETS.forEach { count ->
                                val selected = limit == count
                                Box(
                                    modifier = Modifier
                                        .weight(1f)
                                        .clip(RoundedCornerShape(7.dp))
                                        .background(if (selected) colors.active else Color.Transparent)
                                        .border(
                                            1.dp,
                                            if (selected) colors.borderActive else Color.Transparent,
                                            RoundedCornerShape(7.dp),
                                        )
                                        .clickable { onSetLimit(count) }
                                        .padding(vertical = 8.dp),
                                    contentAlignment = Alignment.Center,
                                ) {
                                    BasicText(
                                        text = count.toString(),
                                        style = TextStyle(
                                            color = if (selected) colors.text else colors.textSecondary,
                                            fontSize = 13.sp,
                                            fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                                        ),
                                    )
                                }
                            }
                        }
                    }

                    if (mode != ShortcutsMode.RECENT) {
                        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                BasicText(
                                    text = str(R.string.custom_shortcuts),
                                    modifier = Modifier.weight(1f),
                                    style = TextStyle(
                                        color = colors.textSecondary,
                                        fontSize = 12.sp,
                                        fontWeight = FontWeight.SemiBold,
                                    ),
                                )
                                Row(
                                    modifier = Modifier
                                        .clip(RoundedCornerShape(8.dp))
                                        .background(colors.surface)
                                        .border(1.dp, colors.borderStrong, RoundedCornerShape(8.dp))
                                        .clickable(onClick = onAddShortcut)
                                        .padding(horizontal = 10.dp, vertical = 6.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    PlusIcon(colors.text, 14.dp)
                                    Spacer(Modifier.width(5.dp))
                                    BasicText(
                                        text = str(R.string.add),
                                        style = TextStyle(color = colors.text, fontSize = 12.sp, fontWeight = FontWeight.Medium),
                                    )
                                }
                            }
                            if (shortcuts.isEmpty()) {
                                BasicText(
                                    text = str(R.string.no_custom_shortcuts),
                                    style = TextStyle(color = colors.textMuted, fontSize = 13.sp),
                                    modifier = Modifier.padding(vertical = 6.dp),
                                )
                            } else {
                                shortcuts.forEach { item ->
                                    val host = extractHost(item.url)
                                    Row(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .clip(RoundedCornerShape(10.dp))
                                            .background(colors.surface)
                                            .border(1.dp, colors.border, RoundedCornerShape(10.dp))
                                            .padding(start = 10.dp, end = 4.dp, top = 7.dp, bottom = 7.dp),
                                        verticalAlignment = Alignment.CenterVertically,
                                    ) {
                                        MonogramBadge(colors, host, item.url, sizeDp = 30)
                                        Spacer(Modifier.width(10.dp))
                                        Column(modifier = Modifier.weight(1f)) {
                                            BasicText(
                                                text = item.title.ifBlank { host.ifBlank { item.url } },
                                                style = TextStyle(
                                                    color = colors.text,
                                                    fontSize = 13.sp,
                                                    fontWeight = FontWeight.Medium,
                                                ),
                                                maxLines = 1,
                                                overflow = TextOverflow.Ellipsis,
                                            )
                                            BasicText(
                                                text = host.ifBlank { item.url },
                                                style = TextStyle(color = colors.textMuted, fontSize = 11.sp),
                                                maxLines = 1,
                                                overflow = TextOverflow.Ellipsis,
                                            )
                                        }
                                        Box(
                                            modifier = Modifier
                                                .size(34.dp)
                                                .clip(CircleShape)
                                                .clickable { onEditShortcut(item) },
                                            contentAlignment = Alignment.Center,
                                        ) {
                                            EditIcon(colors.textSecondary, 15.dp)
                                        }
                                        Box(
                                            modifier = Modifier
                                                .size(34.dp)
                                                .clip(CircleShape)
                                                .clickable { onRemoveShortcut(item.id) },
                                            contentAlignment = Alignment.Center,
                                        ) {
                                            TrashIcon(colors.textSecondary, 15.dp)
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Spacer(Modifier.height(6.dp))
                }
            }
        }
    }
}

@Composable
fun TabsGridOverlay(
    visible: Boolean,
    colors: MirlumColors,
    reducedMotion: Boolean,
    tabs: List<BrowserTab>,
    activeTabId: Long,
    showingIncognito: Boolean,
    normalCount: Int,
    incognitoCount: Int,
    onSwitchMode: (Boolean) -> Unit,
    onSelectTab: (Long) -> Unit,
    onCloseTab: (Long) -> Unit,
    onCloseAllInMode: (Boolean) -> Unit,
    onNewTab: (Boolean) -> Unit,
    onDismiss: () -> Unit,
) {
    val duration = if (reducedMotion) 0 else 200
    AnimatedVisibility(
        visible = visible,
        enter = fadeIn(tween(duration, easing = FastOutSlowInEasing)) +
            slideInVertically(tween(duration, easing = FastOutSlowInEasing)) { it / 10 },
        exit = fadeOut(tween(duration, easing = FastOutSlowInEasing)) +
            slideOutVertically(tween(duration, easing = FastOutSlowInEasing)) { it / 10 },
    ) {
        val filtered = tabs.filter { it.isIncognito == showingIncognito }
        val fallbackTitle = str(R.string.new_tab)

        Column(
            modifier = Modifier
                .fillMaxSize()
                .background(colors.canvas),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .background(colors.chrome)
                    .padding(horizontal = 12.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Row(
                    modifier = Modifier
                        .weight(1f)
                        .clip(RoundedCornerShape(10.dp))
                        .background(colors.surface)
                        .border(1.dp, colors.border, RoundedCornerShape(10.dp))
                        .padding(3.dp),
                    horizontalArrangement = Arrangement.spacedBy(3.dp),
                ) {
                    ModeChip(
                        modifier = Modifier.weight(1f),
                        colors = colors,
                        selected = !showingIncognito,
                        label = "${str(R.string.tabs)} $normalCount",
                        incognitoIcon = false,
                        onClick = { onSwitchMode(false) },
                    )
                    ModeChip(
                        modifier = Modifier.weight(1f),
                        colors = colors,
                        selected = showingIncognito,
                        label = if (incognitoCount > 0) "${str(R.string.incognito)} $incognitoCount" else str(R.string.incognito),
                        incognitoIcon = true,
                        onClick = { onSwitchMode(true) },
                    )
                }

                Spacer(Modifier.width(8.dp))

                Box(
                    modifier = Modifier
                        .size(40.dp)
                        .clip(RoundedCornerShape(8.dp))
                        .clickable(onClick = onDismiss),
                    contentAlignment = Alignment.Center,
                ) {
                    CloseIcon(color = colors.text, size = 18.dp)
                }
            }

            Box(modifier = Modifier.fillMaxWidth().height(1.dp).background(colors.border))

            if (filtered.isEmpty() && showingIncognito) {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f)
                        .padding(24.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.Center,
                ) {
                    IncognitoIcon(color = colors.textSecondary, size = 36.dp)
                    Spacer(Modifier.height(12.dp))
                    BasicText(
                        text = str(R.string.no_incognito_tabs),
                        style = TextStyle(color = colors.textSecondary, fontSize = 15.sp),
                    )
                    Spacer(Modifier.height(16.dp))
                    Row(
                        modifier = Modifier
                            .clip(RoundedCornerShape(10.dp))
                            .background(colors.surface)
                            .border(1.dp, colors.borderStrong, RoundedCornerShape(10.dp))
                            .clickable { onNewTab(true) }
                            .padding(horizontal = 16.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        PlusIcon(color = colors.text, size = 16.dp)
                        Spacer(Modifier.width(8.dp))
                        BasicText(
                            text = str(R.string.new_incognito_tab),
                            style = TextStyle(
                                color = colors.text,
                                fontSize = 14.sp,
                                fontWeight = FontWeight.Medium,
                            ),
                        )
                    }
                }
            } else {
                LazyVerticalGrid(
                    columns = GridCells.Adaptive(minSize = 156.dp),
                    modifier = Modifier.fillMaxWidth().weight(1f),
                    contentPadding = PaddingValues(12.dp),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    items(filtered, key = { it.id }) { tab ->
                        TabCard(
                            modifier = Modifier.animateItem(),
                            colors = colors,
                            tab = tab,
                            title = tabDisplayTitle(tab, fallbackTitle),
                            isActive = tab.id == activeTabId,
                            onSelect = { onSelectTab(tab.id) },
                            onClose = { onCloseTab(tab.id) },
                        )
                    }
                }
            }

            Box(modifier = Modifier.fillMaxWidth().height(1.dp).background(colors.border))

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .background(colors.chrome)
                    .padding(horizontal = 12.dp, vertical = 10.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (filtered.isNotEmpty()) {
                    Row(
                        modifier = Modifier
                            .weight(1f)
                            .height(44.dp)
                            .clip(RoundedCornerShape(12.dp))
                            .background(colors.surface)
                            .border(1.dp, colors.border, RoundedCornerShape(12.dp))
                            .clickable { onCloseAllInMode(showingIncognito) }
                            .padding(horizontal = 12.dp),
                        horizontalArrangement = Arrangement.Center,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        TrashIcon(color = colors.textSecondary, size = 16.dp)
                        Spacer(Modifier.width(7.dp))
                        BasicText(
                            text = str(R.string.close_all),
                            style = TextStyle(
                                color = colors.textSecondary,
                                fontSize = 14.sp,
                                fontWeight = FontWeight.Medium,
                            ),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
                Row(
                    modifier = Modifier
                        .weight(1f)
                        .height(44.dp)
                        .clip(RoundedCornerShape(12.dp))
                        .background(colors.surface)
                        .border(1.dp, colors.borderStrong, RoundedCornerShape(12.dp))
                        .clickable { onNewTab(showingIncognito) }
                        .padding(horizontal = 12.dp),
                    horizontalArrangement = Arrangement.Center,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    PlusIcon(color = colors.text, size = 18.dp)
                    Spacer(Modifier.width(7.dp))
                    BasicText(
                        text = str(R.string.new_tab),
                        style = TextStyle(
                            color = colors.text,
                            fontSize = 14.sp,
                            fontWeight = FontWeight.Medium,
                        ),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
        }
    }
}

@Composable
private fun ModeChip(
    modifier: Modifier = Modifier,
    colors: MirlumColors,
    selected: Boolean,
    label: String,
    incognitoIcon: Boolean,
    onClick: () -> Unit,
) {
    Row(
        modifier = modifier
            .clip(RoundedCornerShape(8.dp))
            .background(if (selected) colors.active else Color.Transparent)
            .clickable(onClick = onClick)
            .padding(horizontal = 10.dp, vertical = 7.dp),
        horizontalArrangement = Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (incognitoIcon) {
            IncognitoIcon(
                color = if (selected) colors.accent else colors.textSecondary,
                size = 15.dp,
            )
            Spacer(Modifier.width(6.dp))
        }
        BasicText(
            text = label,
            style = TextStyle(
                color = if (selected) colors.text else colors.textSecondary,
                fontSize = 13.sp,
                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
            ),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
private fun TabCard(
    modifier: Modifier = Modifier,
    colors: MirlumColors,
    tab: BrowserTab,
    title: String,
    isActive: Boolean,
    onSelect: () -> Unit,
    onClose: () -> Unit,
) {
    val host = extractHost(tab.url)
    val shape = RoundedCornerShape(12.dp)
    val offsetX = remember(tab.id) { Animatable(0f) }
    val scope = rememberCoroutineScope()
    var cardWidthPx by remember(tab.id) { mutableStateOf(0f) }

    Column(
        modifier = modifier
            .fillMaxWidth()
            .height(212.dp)
            .onSizeChanged { cardWidthPx = it.width.toFloat() }
            .graphicsLayer {
                val dx = offsetX.value
                translationX = dx
                val ref = if (cardWidthPx > 0f) cardWidthPx else 360f
                alpha = (1f - (abs(dx) / ref) * 0.7f).coerceIn(0.2f, 1f)
            }
            .pointerInput(tab.id) {
                detectHorizontalDragGestures(
                    onDragEnd = {
                        val ref = if (cardWidthPx > 0f) cardWidthPx else 360f
                        val dx = offsetX.value
                        if (abs(dx) > ref * 0.35f) {
                            val target = if (dx >= 0f) ref * 1.25f else -ref * 1.25f
                            scope.launch {
                                offsetX.animateTo(target, tween(140))
                                onClose()
                            }
                        } else {
                            scope.launch {
                                offsetX.animateTo(0f, spring())
                            }
                        }
                    },
                    onDragCancel = {
                        scope.launch {
                            offsetX.animateTo(0f, spring())
                        }
                    },
                    onHorizontalDrag = { change, dragAmount ->
                        change.consume()
                        scope.launch {
                            offsetX.snapTo(offsetX.value + dragAmount)
                        }
                    },
                )
            }
            .clip(shape)
            .background(if (isActive) colors.hover else colors.surface)
            .border(
                width = if (isActive) 2.dp else 1.dp,
                color = if (isActive) colors.accent else colors.border,
                shape = shape,
            )
            .clickable(onClick = onSelect),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .background(colors.elevated)
                .padding(start = 10.dp, end = 4.dp, top = 6.dp, bottom = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            MonogramBadge(colors, host, tab.url, sizeDp = 22)
            Spacer(Modifier.width(8.dp))
            BasicText(
                text = title,
                modifier = Modifier.weight(1f),
                style = TextStyle(
                    color = colors.text,
                    fontSize = 12.sp,
                    fontWeight = if (isActive) FontWeight.SemiBold else FontWeight.Medium,
                ),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Box(
                modifier = Modifier
                    .size(28.dp)
                    .clip(CircleShape)
                    .clickable(onClick = onClose),
                contentAlignment = Alignment.Center,
            ) {
                CloseIcon(color = colors.textSecondary, size = 14.dp)
            }
        }

        Box(modifier = Modifier.fillMaxWidth().height(1.dp).background(colors.border))

        val preview = tab.thumbnail
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .weight(1f)
                .background(colors.canvas),
            contentAlignment = Alignment.Center,
        ) {
            when {
                preview != null && !preview.isRecycled -> {
                    Image(
                        bitmap = preview.asImageBitmap(),
                        contentDescription = null,
                        contentScale = ContentScale.Crop,
                        alignment = Alignment.TopCenter,
                        modifier = Modifier.fillMaxSize(),
                    )
                }
                isStartPage(tab.url) -> {
                    Column(
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.Center,
                    ) {
                        if (tab.isIncognito) {
                            IncognitoIcon(color = colors.accent, size = 28.dp)
                            Spacer(Modifier.height(6.dp))
                            BasicText(
                                text = str(R.string.incognito_mode),
                                style = TextStyle(color = colors.textSecondary, fontSize = 11.sp),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        } else {
                            Image(
                                painter = painterResource(R.drawable.ic_mirlum_logo),
                                contentDescription = null,
                                modifier = Modifier
                                    .size(38.dp)
                                    .clip(RoundedCornerShape(10.dp))
                                    .border(1.dp, colors.borderStrong, RoundedCornerShape(10.dp)),
                            )
                            Spacer(Modifier.height(6.dp))
                            BasicText(
                                text = str(R.string.app_name),
                                style = TextStyle(
                                    color = colors.textSecondary,
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.Medium,
                                ),
                                maxLines = 1,
                            )
                        }
                    }
                }
                else -> {
                    Column(
                        modifier = Modifier.padding(12.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.Center,
                    ) {
                        if (tab.isIncognito) {
                            IncognitoIcon(color = colors.textMuted, size = 24.dp)
                        } else {
                            GlobeIcon(color = colors.textMuted, size = 24.dp)
                        }
                        Spacer(Modifier.height(6.dp))
                        BasicText(
                            text = if (host.isNotBlank()) host else str(R.string.new_tab),
                            style = TextStyle(color = colors.textSecondary, fontSize = 12.sp),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
            }
        }
    }
}

@Composable
fun MenuPopupOverlay(
    visible: Boolean,
    colors: MirlumColors,
    reducedMotion: Boolean,
    onStartPage: Boolean,
    canGoBack: Boolean,
    canGoForward: Boolean,
    isLoading: Boolean,
    canShareOrBookmark: Boolean,
    isBookmarked: Boolean,
    adblockEnabled: Boolean,
    onBack: () -> Unit,
    onForward: () -> Unit,
    onReloadOrStop: () -> Unit,
    onToggleBookmark: () -> Unit,
    onShare: () -> Unit,
    onNewTab: () -> Unit,
    onNewIncognitoTab: () -> Unit,
    onOpenBookmarks: () -> Unit,
    onOpenHistory: () -> Unit,
    onOpenDownloads: () -> Unit,
    onFindInPage: () -> Unit,
    onCustomizeStartPage: () -> Unit,
    onToggleAdblock: () -> Unit,
    onOpenSettings: () -> Unit,
    onDismiss: () -> Unit,
) {
    val duration = if (reducedMotion) 0 else 160
    AnimatedVisibility(
        visible = visible,
        enter = fadeIn(tween(duration, easing = FastOutSlowInEasing)),
        exit = fadeOut(tween(duration, easing = FastOutSlowInEasing)),
    ) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = onDismiss,
                ),
        )
    }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .padding(top = 52.dp, end = 8.dp),
        contentAlignment = Alignment.TopEnd,
    ) {
        AnimatedVisibility(
            visible = visible,
            enter = fadeIn(tween(duration, easing = FastOutSlowInEasing)) +
                scaleIn(
                    animationSpec = tween(duration, easing = FastOutSlowInEasing),
                    initialScale = 0.92f,
                    transformOrigin = TransformOrigin(1f, 0f),
                ),
            exit = fadeOut(tween(duration, easing = FastOutSlowInEasing)) +
                scaleOut(
                    animationSpec = tween(duration, easing = FastOutSlowInEasing),
                    targetScale = 0.94f,
                    transformOrigin = TransformOrigin(1f, 0f),
                ),
        ) {
            val shape = RoundedCornerShape(14.dp)
            Column(
                modifier = Modifier
                    .widthIn(min = 248.dp, max = 286.dp)
                    .clip(shape)
                    .background(colors.elevated)
                    .border(1.dp, colors.borderStrong, shape)
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = {},
                    )
                    .padding(vertical = 6.dp),
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 6.dp, vertical = 2.dp),
                    horizontalArrangement = Arrangement.SpaceEvenly,
                ) {
                    QuickActionButton(Modifier.weight(1f), colors, canGoBack, onBack) { BackIcon(it, 19.dp) }
                    QuickActionButton(Modifier.weight(1f), colors, canGoForward, onForward) { ForwardIcon(it, 19.dp) }
                    QuickActionButton(Modifier.weight(1f), colors, canShareOrBookmark, onReloadOrStop) {
                        if (isLoading) CloseIcon(it, 16.dp) else ReloadIcon(it, 18.dp)
                    }
                    QuickActionButton(
                        Modifier.weight(1f),
                        colors,
                        canShareOrBookmark,
                        onToggleBookmark,
                        activeColor = if (isBookmarked) colors.accent else null,
                    ) { BookmarkIcon(it, filled = isBookmarked, size = 18.dp) }
                    QuickActionButton(Modifier.weight(1f), colors, canShareOrBookmark, onShare) {
                        ShareIcon(it, 18.dp)
                    }
                }

                MenuDivider(colors)

                PopupMenuItem(colors, str(R.string.new_tab), onNewTab) {
                    PlusIcon(colors.textSecondary, 18.dp)
                }
                PopupMenuItem(colors, str(R.string.new_incognito_tab), onNewIncognitoTab) {
                    IncognitoIcon(colors.textSecondary, 18.dp)
                }

                MenuDivider(colors)

                PopupMenuItem(colors, str(R.string.bookmarks), onOpenBookmarks) {
                    BookmarkIcon(colors.textSecondary, filled = false, size = 18.dp)
                }
                PopupMenuItem(colors, str(R.string.history), onOpenHistory) {
                    HistoryIcon(colors.textSecondary, 18.dp)
                }
                PopupMenuItem(colors, str(R.string.downloads), onOpenDownloads) {
                    DownloadIcon(colors.textSecondary, 18.dp)
                }

                MenuDivider(colors)

                if (!onStartPage) {
                    PopupMenuItem(colors, str(R.string.find_in_page), onFindInPage) {
                        SearchIcon(colors.textSecondary, 17.dp)
                    }
                }

                PopupMenuItem(
                    colors = colors,
                    label = str(R.string.adblock_enabled),
                    onClick = onToggleAdblock,
                    trailing = {
                        Box(
                            modifier = Modifier
                                .clip(RoundedCornerShape(6.dp))
                                .background(if (adblockEnabled) colors.accentSoft else colors.surface)
                                .border(
                                    1.dp,
                                    if (adblockEnabled) colors.borderActive else colors.border,
                                    RoundedCornerShape(6.dp),
                                )
                                .padding(horizontal = 7.dp, vertical = 2.dp),
                        ) {
                            BasicText(
                                text = str(if (adblockEnabled) R.string.adblock_on else R.string.adblock_off),
                                style = TextStyle(
                                    color = if (adblockEnabled) colors.accent else colors.textMuted,
                                    fontSize = 11.sp,
                                    fontWeight = FontWeight.SemiBold,
                                ),
                            )
                        }
                    },
                ) {
                    ShieldIcon(if (adblockEnabled) colors.accent else colors.textSecondary, 18.dp)
                }

                MenuDivider(colors)

                PopupMenuItem(colors, str(R.string.customize_start_page), onCustomizeStartPage) {
                    EditIcon(colors.textSecondary, 16.dp)
                }
                PopupMenuItem(colors, str(R.string.settings), onOpenSettings) {
                    SettingsIcon(colors.textSecondary, 18.dp)
                }
            }
        }
    }
}

@Composable
private fun MenuDivider(colors: MirlumColors) {
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 12.dp, vertical = 4.dp)
            .height(1.dp)
            .background(colors.border),
    )
}

@Composable
private fun QuickActionButton(
    modifier: Modifier = Modifier,
    colors: MirlumColors,
    enabled: Boolean,
    onClick: () -> Unit,
    activeColor: Color? = null,
    icon: @Composable (Color) -> Unit,
) {
    val tint = when {
        !enabled -> colors.textMuted
        activeColor != null -> activeColor
        else -> colors.text
    }
    Box(
        modifier = modifier
            .height(40.dp)
            .clip(RoundedCornerShape(8.dp))
            .clickable(enabled = enabled, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        icon(tint)
    }
}

@Composable
private fun PopupMenuItem(
    colors: MirlumColors,
    label: String,
    onClick: () -> Unit,
    danger: Boolean = false,
    trailing: (@Composable () -> Unit)? = null,
    icon: @Composable () -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .height(42.dp)
            .clickable(onClick = onClick)
            .padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        icon()
        Spacer(Modifier.width(12.dp))
        BasicText(
            text = label,
            modifier = Modifier.weight(1f),
            style = TextStyle(
                color = if (danger) Color(0xFFD45A65) else colors.text,
                fontSize = 14.sp,
            ),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        if (trailing != null) {
            Spacer(Modifier.width(8.dp))
            trailing()
        }
    }
}
