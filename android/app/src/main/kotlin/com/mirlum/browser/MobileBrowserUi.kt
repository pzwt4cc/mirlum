package com.mirlum.browser

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.draggable
import androidx.compose.foundation.gestures.rememberDraggableState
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
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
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
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.launch
import org.mozilla.geckoview.GeckoSession
import java.net.URI
import kotlin.math.roundToInt

class BrowserTab(
    val id: Long,
    val session: GeckoSession,
    val isIncognito: Boolean,
    initialUrl: String = START_PAGE,
) {
    var url by mutableStateOf(initialUrl)
    var title by mutableStateOf("")
    var canGoBack by mutableStateOf(false)
    var canGoForward by mutableStateOf(false)
    var isLoading by mutableStateOf(false)
    var loadProgress by mutableIntStateOf(0)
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
fun MobileToolbar(
    colors: MirlumColors,
    addressText: String,
    currentUrl: String,
    isAddressFocused: Boolean,
    isIncognito: Boolean,
    tabCount: Int,
    isLoading: Boolean,
    loadProgress: Int,
    onAddressChange: (String) -> Unit,
    onFocusChange: (Boolean) -> Unit,
    onSubmit: () -> Unit,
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
                    .border(
                        width = 1.dp,
                        color = if (isAddressFocused) colors.borderActive else colors.border,
                        shape = RoundedCornerShape(10.dp),
                    )
                    .padding(horizontal = 11.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                when {
                    isIncognito -> IncognitoIcon(color = colors.accent, size = 16.dp)
                    isHttps -> LockIcon(color = colors.textSecondary, size = 14.dp)
                    else -> GlobeIcon(color = colors.textMuted, size = 15.dp)
                }
                Spacer(Modifier.width(8.dp))
                Box(
                    modifier = Modifier.weight(1f),
                    contentAlignment = Alignment.CenterStart,
                ) {
                    if (addressText.isEmpty()) {
                        BasicText(
                            text = str(R.string.address_placeholder),
                            style = TextStyle(color = colors.textMuted, fontSize = 14.sp),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    BasicTextField(
                        value = addressText,
                        onValueChange = onAddressChange,
                        modifier = Modifier
                            .fillMaxWidth()
                            .onFocusChanged { onFocusChange(it.isFocused) },
                        singleLine = true,
                        textStyle = TextStyle(color = colors.text, fontSize = 14.sp),
                        cursorBrush = SolidColor(colors.accent),
                        keyboardOptions = KeyboardOptions(
                            keyboardType = KeyboardType.Uri,
                            imeAction = ImeAction.Go,
                        ),
                        keyboardActions = KeyboardActions(onGo = { onSubmit() }),
                    )
                }
                if (isAddressFocused && addressText.isNotEmpty()) {
                    Box(
                        modifier = Modifier
                            .size(28.dp)
                            .clip(CircleShape)
                            .clickable { onAddressChange("") },
                        contentAlignment = Alignment.Center,
                    ) {
                        CloseIcon(color = colors.textSecondary, size = 14.dp)
                    }
                }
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
fun StartPageView(
    colors: MirlumColors,
    isIncognito: Boolean,
    tabCount: Int,
    query: String,
    isFocused: Boolean,
    bookmarks: List<BookmarkItem>,
    onQueryChange: (String) -> Unit,
    onFocusChange: (Boolean) -> Unit,
    onSubmit: () -> Unit,
    onOpenBookmark: (String) -> Unit,
    onAddTile: () -> Unit,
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
                .padding(start = 14.dp, end = 6.dp, top = 8.dp, bottom = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (isIncognito) {
                Row(
                    modifier = Modifier
                        .clip(RoundedCornerShape(20.dp))
                        .background(colors.accentSoft)
                        .border(1.dp, colors.borderActive, RoundedCornerShape(20.dp))
                        .padding(horizontal = 10.dp, vertical = 5.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    IncognitoIcon(colors.accent, 14.dp)
                    Spacer(Modifier.width(6.dp))
                    BasicText(
                        text = str(R.string.incognito),
                        style = TextStyle(
                            color = colors.text,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.Medium,
                        ),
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
                    .size(72.dp)
                    .clip(RoundedCornerShape(18.dp))
                    .border(1.dp, colors.borderStrong, RoundedCornerShape(18.dp)),
            )

            Spacer(Modifier.height(14.dp))

            BasicText(
                text = str(R.string.app_name),
                style = TextStyle(
                    color = colors.text,
                    fontSize = 23.sp,
                    fontWeight = FontWeight.SemiBold,
                    letterSpacing = 0.4.sp,
                ),
            )

            if (isIncognito) {
                Spacer(Modifier.height(6.dp))
                BasicText(
                    text = str(R.string.incognito_mode),
                    style = TextStyle(color = colors.textMuted, fontSize = 13.sp),
                )
            }

            Spacer(Modifier.height(28.dp))

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(50.dp)
                    .clip(RoundedCornerShape(14.dp))
                    .background(colors.surface)
                    .border(
                        width = 1.dp,
                        color = if (isFocused) colors.borderActive else colors.borderStrong,
                        shape = RoundedCornerShape(14.dp),
                    )
                    .padding(horizontal = 15.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                SearchIcon(colors.textSecondary, 18.dp)
                Spacer(Modifier.width(10.dp))
                Box(modifier = Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                    if (query.isEmpty()) {
                        BasicText(
                            text = str(R.string.address_placeholder),
                            style = TextStyle(color = colors.textMuted, fontSize = 15.sp),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    BasicTextField(
                        value = query,
                        onValueChange = onQueryChange,
                        modifier = Modifier
                            .fillMaxWidth()
                            .onFocusChanged { onFocusChange(it.isFocused) },
                        singleLine = true,
                        textStyle = TextStyle(color = colors.text, fontSize = 15.sp),
                        cursorBrush = SolidColor(colors.accent),
                        keyboardOptions = KeyboardOptions(
                            keyboardType = KeyboardType.Uri,
                            imeAction = ImeAction.Go,
                        ),
                        keyboardActions = KeyboardActions(onGo = { onSubmit() }),
                    )
                }
                if (query.isNotEmpty()) {
                    Box(
                        modifier = Modifier
                            .size(28.dp)
                            .clip(CircleShape)
                            .clickable { onQueryChange("") },
                        contentAlignment = Alignment.Center,
                    ) {
                        CloseIcon(colors.textSecondary, 14.dp)
                    }
                }
            }

            Spacer(Modifier.height(30.dp))

            val tiles = bookmarks.take(7)
            val totalSlots = tiles.size + 1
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
                                val bm = tiles[idx]
                                val host = extractHost(bm.url)
                                val label = bm.title.ifBlank { host.ifBlank { bm.url } }
                                QuickTile(
                                    modifier = Modifier.weight(1f),
                                    colors = colors,
                                    label = label,
                                    onClick = { onOpenBookmark(bm.url) },
                                ) {
                                    MonogramBadge(colors, host, bm.url, sizeDp = 46)
                                }
                            } else if (idx == tiles.size) {
                                QuickTile(
                                    modifier = Modifier.weight(1f),
                                    colors = colors,
                                    label = str(R.string.add),
                                    onClick = onAddTile,
                                ) {
                                    Box(
                                        modifier = Modifier
                                            .size(46.dp)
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

            Spacer(Modifier.height(36.dp))
        }
    }
}

@Composable
private fun QuickTile(
    modifier: Modifier = Modifier,
    colors: MirlumColors,
    label: String,
    onClick: () -> Unit,
    badge: @Composable () -> Unit,
) {
    Column(
        modifier = modifier
            .clip(RoundedCornerShape(12.dp))
            .clickable(onClick = onClick)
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
                        .clip(RoundedCornerShape(10.dp))
                        .background(colors.surface)
                        .border(1.dp, colors.border, RoundedCornerShape(10.dp))
                        .padding(3.dp),
                    horizontalArrangement = Arrangement.spacedBy(2.dp),
                ) {
                    ModeChip(
                        colors = colors,
                        selected = !showingIncognito,
                        label = "${str(R.string.tabs)} $normalCount",
                        incognitoIcon = false,
                        onClick = { onSwitchMode(false) },
                    )
                    ModeChip(
                        colors = colors,
                        selected = showingIncognito,
                        label = if (incognitoCount > 0) "$incognitoCount" else str(R.string.incognito),
                        incognitoIcon = true,
                        onClick = { onSwitchMode(true) },
                    )
                }

                Spacer(Modifier.weight(1f))

                if (filtered.isNotEmpty()) {
                    Box(
                        modifier = Modifier
                            .clip(RoundedCornerShape(8.dp))
                            .clickable { onCloseAllInMode(showingIncognito) }
                            .padding(horizontal = 10.dp, vertical = 6.dp),
                    ) {
                        BasicText(
                            text = str(R.string.close_all),
                            style = TextStyle(
                                color = colors.textSecondary,
                                fontSize = 12.sp,
                                fontWeight = FontWeight.Medium,
                            ),
                        )
                    }
                }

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
                    .padding(horizontal = 16.dp, vertical = 10.dp),
                horizontalArrangement = Arrangement.End,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Row(
                    modifier = Modifier
                        .clip(RoundedCornerShape(12.dp))
                        .background(colors.surface)
                        .border(1.dp, colors.borderStrong, RoundedCornerShape(12.dp))
                        .clickable { onNewTab(showingIncognito) }
                        .padding(horizontal = 16.dp, vertical = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    PlusIcon(color = colors.text, size = 18.dp)
                    Spacer(Modifier.width(8.dp))
                    BasicText(
                        text = str(if (showingIncognito) R.string.new_incognito_tab else R.string.new_tab),
                        style = TextStyle(
                            color = colors.text,
                            fontSize = 14.sp,
                            fontWeight = FontWeight.Medium,
                        ),
                    )
                }
            }
        }
    }
}

@Composable
private fun ModeChip(
    colors: MirlumColors,
    selected: Boolean,
    label: String,
    incognitoIcon: Boolean,
    onClick: () -> Unit,
) {
    Row(
        modifier = Modifier
            .clip(RoundedCornerShape(8.dp))
            .background(if (selected) colors.active else Color.Transparent)
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 7.dp),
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
        )
    }
}

@Composable
private fun TabCard(
    colors: MirlumColors,
    tab: BrowserTab,
    title: String,
    isActive: Boolean,
    onSelect: () -> Unit,
    onClose: () -> Unit,
) {
    val host = extractHost(tab.url)
    val shape = RoundedCornerShape(12.dp)
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .height(148.dp)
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

        Column(
            modifier = Modifier.fillMaxWidth().weight(1f).padding(12.dp),
            verticalArrangement = Arrangement.Center,
            horizontalAlignment = Alignment.CenterHorizontally,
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

@Composable
fun MenuBottomSheetOverlay(
    visible: Boolean,
    colors: MirlumColors,
    reducedMotion: Boolean,
    canGoBack: Boolean,
    canGoForward: Boolean,
    isLoading: Boolean,
    canShareOrBookmark: Boolean,
    isBookmarked: Boolean,
    onBack: () -> Unit,
    onForward: () -> Unit,
    onReloadOrStop: () -> Unit,
    onToggleBookmark: () -> Unit,
    onShare: () -> Unit,
    onNewIncognitoTab: () -> Unit,
    onOpenBookmarks: () -> Unit,
    onOpenHistory: () -> Unit,
    onOpenDownloads: () -> Unit,
    onOpenSettings: () -> Unit,
    onDismiss: () -> Unit,
) {
    val duration = if (reducedMotion) 0 else 220
    val maxSheetHeight = (LocalConfiguration.current.screenHeightDp * 0.5f).dp
    val dismissThresholdPx = with(LocalDensity.current) { 72.dp.toPx() }
    val dragOffset = remember { Animatable(0f) }
    val scope = rememberCoroutineScope()

    LaunchedEffect(visible) {
        if (visible) dragOffset.snapTo(0f)
    }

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
        )
    }

    Box(
        modifier = Modifier.fillMaxSize(),
        contentAlignment = Alignment.BottomCenter,
    ) {
        AnimatedVisibility(
            visible = visible,
            enter = slideInVertically(tween(duration, easing = FastOutSlowInEasing)) { it } +
                fadeIn(tween(duration, easing = FastOutSlowInEasing)),
            exit = slideOutVertically(tween(duration, easing = FastOutSlowInEasing)) { it } +
                fadeOut(tween(duration, easing = FastOutSlowInEasing)),
        ) {
            val shape = RoundedCornerShape(topStart = 18.dp, topEnd = 18.dp)
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(max = maxSheetHeight)
                    .offset { IntOffset(0, dragOffset.value.roundToInt().coerceAtLeast(0)) }
                    .clip(shape)
                    .background(colors.elevated)
                    .border(1.dp, colors.borderStrong, shape)
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = {},
                    )
                    .draggable(
                        orientation = Orientation.Vertical,
                        state = rememberDraggableState { delta ->
                            scope.launch {
                                dragOffset.snapTo((dragOffset.value + delta).coerceAtLeast(0f))
                            }
                        },
                        onDragStopped = { velocity ->
                            if (dragOffset.value > dismissThresholdPx || velocity > 900f) {
                                onDismiss()
                            } else {
                                dragOffset.animateTo(0f, tween(if (reducedMotion) 0 else 160))
                            }
                        },
                    )
                    .padding(bottom = 10.dp),
            ) {
                Box(
                    modifier = Modifier.fillMaxWidth().padding(top = 10.dp, bottom = 8.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Box(
                        modifier = Modifier
                            .width(36.dp)
                            .height(4.dp)
                            .clip(RoundedCornerShape(2.dp))
                            .background(colors.borderStrong),
                    )
                }

                Row(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 6.dp, vertical = 4.dp),
                    horizontalArrangement = Arrangement.SpaceEvenly,
                ) {
                    QuickActionButton(Modifier.weight(1f), colors, canGoBack, onBack) { BackIcon(it, 21.dp) }
                    QuickActionButton(Modifier.weight(1f), colors, canGoForward, onForward) { ForwardIcon(it, 21.dp) }
                    QuickActionButton(Modifier.weight(1f), colors, canShareOrBookmark, onReloadOrStop) {
                        if (isLoading) CloseIcon(it, 18.dp) else ReloadIcon(it, 20.dp)
                    }
                    QuickActionButton(
                        Modifier.weight(1f),
                        colors,
                        canShareOrBookmark,
                        onToggleBookmark,
                        activeColor = if (isBookmarked) colors.accent else null,
                    ) { BookmarkIcon(it, filled = isBookmarked, size = 20.dp) }
                    QuickActionButton(Modifier.weight(1f), colors, canShareOrBookmark, onShare) {
                        ShareIcon(it, 19.dp)
                    }
                }

                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 14.dp, vertical = 4.dp)
                        .height(1.dp)
                        .background(colors.border),
                )

                SheetMenuItem(colors, str(R.string.new_incognito_tab), onNewIncognitoTab) {
                    IncognitoIcon(colors.textSecondary, 20.dp)
                }
                SheetMenuItem(colors, str(R.string.bookmarks), onOpenBookmarks) {
                    BookmarkIcon(colors.textSecondary, filled = false, size = 20.dp)
                }
                SheetMenuItem(colors, str(R.string.history), onOpenHistory) {
                    HistoryIcon(colors.textSecondary, 20.dp)
                }
                SheetMenuItem(colors, str(R.string.downloads), onOpenDownloads) {
                    DownloadIcon(colors.textSecondary, 20.dp)
                }
                SheetMenuItem(colors, str(R.string.settings), onOpenSettings) {
                    SettingsIcon(colors.textSecondary, 20.dp)
                }
            }
        }
    }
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
            .height(44.dp)
            .clip(RoundedCornerShape(10.dp))
            .clickable(enabled = enabled, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        icon(tint)
    }
}

@Composable
private fun SheetMenuItem(
    colors: MirlumColors,
    label: String,
    onClick: () -> Unit,
    icon: @Composable () -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .height(45.dp)
            .clickable(onClick = onClick)
            .padding(horizontal = 18.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        icon()
        Spacer(Modifier.width(14.dp))
        BasicText(
            text = label,
            style = TextStyle(color = colors.text, fontSize = 15.sp),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}
