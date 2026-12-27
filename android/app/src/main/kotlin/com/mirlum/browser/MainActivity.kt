package com.mirlum.browser

import android.content.ComponentCallbacks2
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
import android.net.Uri
import android.os.Bundle
import android.view.View
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.background
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.viewinterop.AndroidView
import org.mozilla.geckoview.GeckoRuntime
import org.mozilla.geckoview.GeckoSession
import org.mozilla.geckoview.GeckoSessionSettings
import org.mozilla.geckoview.GeckoView
import org.mozilla.geckoview.StorageController
import org.mozilla.geckoview.WebResponse
import java.util.concurrent.Executors

internal const val START_PAGE = "about:blank"

private sealed interface LinkDialogMode {
    data class AddBookmark(val unused: Boolean = false) : LinkDialogMode
    data class EditBookmark(val item: BookmarkItem) : LinkDialogMode
    data class AddShortcut(val unused: Boolean = false) : LinkDialogMode
    data class EditShortcut(val item: ShortcutItem) : LinkDialogMode
}

class MainActivity : ComponentActivity() {
    private lateinit var runtime: GeckoRuntime
    private lateinit var storage: MirlumStorage
    private val ioExecutor = Executors.newSingleThreadExecutor()
    private var restoringSession = false

    private var geckoView: GeckoView? = null
    private var nextTabId = 1L
    private var nextBookmarkId = 1L
    private var nextShortcutId = 1L
    private var nextDownloadId = 1L

    private val tabs = mutableStateListOf<BrowserTab>()
    private var activeTabId by mutableLongStateOf(0L)
    private var searchOpen by mutableStateOf(false)
    private var searchInitialText by mutableStateOf("")

    private var activeScreen by mutableStateOf(ActiveScreen.BROWSER)
    private var showTabsGrid by mutableStateOf(false)
    private var tabsGridIncognito by mutableStateOf(false)
    private var showMenuPopup by mutableStateOf(false)
    private var showCustomizeSheet by mutableStateOf(false)
    private var activeTileMenu by mutableStateOf<StartPageTile?>(null)
    private var settingsStatus by mutableStateOf<String?>(null)

    private var findOpen by mutableStateOf(false)
    private var findQuery by mutableStateOf("")
    private var findMatchLabel by mutableStateOf("")

    private var linkDialogMode by mutableStateOf<LinkDialogMode?>(null)

    private val bookmarks = mutableStateListOf<BookmarkItem>()
    private val shortcuts = mutableStateListOf<ShortcutItem>()
    private val history = mutableStateListOf<HistoryItem>()
    private val downloads = mutableStateListOf<DownloadItem>()
    private var settings by mutableStateOf(AppSettings())

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        storage = MirlumStorage(this)
        settings = storage.loadSettings()
        bookmarks.addAll(storage.loadBookmarks())
        nextBookmarkId = (bookmarks.maxOfOrNull { it.id } ?: 0L) + 1L
        shortcuts.addAll(storage.loadShortcuts(bookmarks))
        nextShortcutId = (shortcuts.maxOfOrNull { it.id } ?: 0L) + 1L
        history.addAll(storage.loadHistory())
        downloads.addAll(storage.loadDownloads())
        nextDownloadId = (downloads.maxOfOrNull { it.id } ?: 0L) + 1L

        runtime = GeckoRuntime.getDefault(this)

        val savedSession = if (settings.startupMode == StartupMode.RESTORE) storage.loadSession() else SavedSession()
        if (savedSession.tabs.isNotEmpty()) {
            restoringSession = true
            try {
                val activeIdx = savedSession.activeIndex.coerceIn(0, savedSession.tabs.lastIndex)
                savedSession.tabs.forEachIndexed { idx, entry ->
                    val isActive = idx == activeIdx
                    val tab = createTab(
                        incognito = false,
                        initialUrl = entry.url,
                        initialTitle = entry.title,
                        loadImmediately = isActive,
                    )
                    if (isActive) {
                        activeTabId = tab.id
                    }
                }
            } finally {
                restoringSession = false
            }
            persistSession()
        } else {
            val initialTab = createTab(incognito = false, initialUrl = newTabUrl())
            activeTabId = initialTab.id
        }
        syncSessionPriorities()

        setContent {
            val resources = remember(settings.language) { localizedResources(this, settings.language) }
            val systemDark = isSystemInDarkTheme()
            val activeTab = tabs.firstOrNull { it.id == activeTabId } ?: tabs.first()
            val colors = mirlumColors(settings.themeMode, systemDark, activeTab.isIncognito)
            val reducedMotion = rememberReducedMotion()
            val focusManager = LocalFocusManager.current
            val keyboardController = LocalSoftwareKeyboardController.current
            val onStartPage = isStartPage(activeTab.url)

            val useCanvasBars = searchOpen ||
                (onStartPage && activeScreen == ActiveScreen.BROWSER && !showTabsGrid)
            SideEffect {
                val barArgb = if (useCanvasBars) colors.canvas.toArgb() else colors.chrome.toArgb()
                val style = if (colors.isDark) {
                    SystemBarStyle.dark(barArgb)
                } else {
                    SystemBarStyle.light(barArgb, barArgb)
                }
                enableEdgeToEdge(statusBarStyle = style, navigationBarStyle = style)
            }

            BackHandler(
                enabled = linkDialogMode != null || activeTileMenu != null || showCustomizeSheet ||
                    showMenuPopup || searchOpen || findOpen || activeScreen != ActiveScreen.BROWSER ||
                    showTabsGrid || activeTab.canGoBack,
            ) {
                when {
                    linkDialogMode != null -> linkDialogMode = null
                    activeTileMenu != null -> activeTileMenu = null
                    showCustomizeSheet -> showCustomizeSheet = false
                    showMenuPopup -> showMenuPopup = false
                    searchOpen -> {
                        searchOpen = false
                        focusManager.clearFocus()
                        keyboardController?.hide()
                    }
                    findOpen -> closeFind(activeTab)
                    activeScreen != ActiveScreen.BROWSER -> {
                        activeScreen = ActiveScreen.BROWSER
                        settingsStatus = null
                    }
                    showTabsGrid -> showTabsGrid = false
                    activeTab.canGoBack -> activeTab.session.goBack()
                }
            }

            val visibleTabCount = tabs.count { it.isIncognito == activeTab.isIncognito }
            val normalCount = tabs.count { !it.isIncognito }
            val incognitoCount = tabs.count { it.isIncognito }
            val canBookmark = !onStartPage
            val isBookmarked = canBookmark && bookmarks.any { it.url == activeTab.url }
            val showGecko = activeScreen == ActiveScreen.BROWSER && !showTabsGrid && !onStartPage && !searchOpen

            val startTiles = remember(
                shortcuts.toList(),
                history.toList(),
                settings.shortcutsMode,
                settings.shortcutsLimit,
            ) {
                buildStartPageTiles(shortcuts, history, settings.shortcutsMode, settings.shortcutsLimit)
            }

            CompositionLocalProvider(LocalMirlumResources provides resources) {
                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .background(if (useCanvasBars) colors.canvas else colors.chrome)
                        .statusBarsPadding()
                        .navigationBarsPadding()
                        .imePadding(),
                ) {
                    Column(modifier = Modifier.fillMaxSize()) {
                        if (!onStartPage) {
                            MobileToolbar(
                                colors = colors,
                                displayText = unfocusedDisplayUrl(activeTab.url),
                                currentUrl = activeTab.url,
                                isIncognito = activeTab.isIncognito,
                                tabCount = visibleTabCount,
                                isLoading = activeTab.isLoading,
                                loadProgress = activeTab.loadProgress,
                                onOpenSearch = {
                                    showMenuPopup = false
                                    openSearchOverlay(activeTab)
                                },
                                onOpenTabs = {
                                    focusManager.clearFocus()
                                    keyboardController?.hide()
                                    showMenuPopup = false
                                    openTabsGrid(activeTab)
                                },
                                onOpenMenu = {
                                    focusManager.clearFocus()
                                    keyboardController?.hide()
                                    showMenuPopup = !showMenuPopup
                                },
                            )

                            if (findOpen) {
                                FindInPageBar(
                                    colors = colors,
                                    query = findQuery,
                                    matchLabel = findMatchLabel,
                                    onQueryChange = { q ->
                                        findQuery = q
                                        runFind(activeTab, q, backwards = false)
                                    },
                                    onPrev = { runFind(activeTab, findQuery, backwards = true) },
                                    onNext = { runFind(activeTab, findQuery, backwards = false) },
                                    onClose = { closeFind(activeTab) },
                                )
                            }
                        }

                        Box(modifier = Modifier.fillMaxWidth().weight(1f)) {
                            AndroidView(
                                modifier = Modifier
                                    .fillMaxSize()
                                    .background(colors.canvas),
                                factory = { context ->
                                    GeckoView(context).also { view ->
                                        geckoView = view
                                        view.tag = activeTab.session
                                        view.setSession(activeTab.session)
                                    }
                                },
                                update = { view ->
                                    view.visibility = if (showGecko) View.VISIBLE else View.INVISIBLE
                                    if (view.tag !== activeTab.session) {
                                        view.releaseSession()
                                        view.tag = activeTab.session
                                        view.setSession(activeTab.session)
                                    }
                                },
                            )

                            if (onStartPage) {
                                StartPageView(
                                    colors = colors,
                                    isIncognito = activeTab.isIncognito,
                                    tabCount = visibleTabCount,
                                    tiles = startTiles,
                                    showAddTile = settings.shortcutsMode != ShortcutsMode.RECENT,
                                    onOpenSearch = {
                                        showMenuPopup = false
                                        openSearchOverlay(activeTab)
                                    },
                                    onOpenTile = { tile ->
                                        activeTab.pendingUrl = null
                                        activeTab.session.loadUri(tile.url)
                                    },
                                    onLongPressTile = { tile ->
                                        activeTileMenu = tile
                                    },
                                    onAddTile = {
                                        linkDialogMode = LinkDialogMode.AddShortcut()
                                    },
                                    onToggleIncognito = {
                                        toggleStartPageIncognito(activeTab)
                                    },
                                    onOpenTabs = {
                                        showMenuPopup = false
                                        openTabsGrid(activeTab)
                                    },
                                    onOpenMenu = {
                                        showMenuPopup = !showMenuPopup
                                    },
                                )
                            }
                        }
                    }

                    SearchOverlay(
                        visible = searchOpen,
                        colors = colors,
                        reducedMotion = reducedMotion,
                        isIncognito = activeTab.isIncognito,
                        initialText = searchInitialText,
                        tabs = tabs.toList(),
                        bookmarks = bookmarks.toList(),
                        history = history.toList(),
                        onSubmit = { raw ->
                            val target = resolveTargetUrl(raw, settings.searchEngine)
                                ?: return@SearchOverlay
                            searchOpen = false
                            focusManager.clearFocus()
                            keyboardController?.hide()
                            activeTab.pendingUrl = null
                            activeTab.session.loadUri(target)
                        },
                        onPickSuggestion = { item ->
                            searchOpen = false
                            focusManager.clearFocus()
                            keyboardController?.hide()
                            if (item.kind == SuggestionKind.TAB && item.tabId != null) {
                                selectTab(item.tabId)
                            } else {
                                activeTab.pendingUrl = null
                                activeTab.session.loadUri(item.url)
                            }
                        },
                        onDismiss = {
                            searchOpen = false
                            focusManager.clearFocus()
                            keyboardController?.hide()
                        },
                    )

                    TabsGridOverlay(
                        visible = showTabsGrid,
                        colors = colors,
                        reducedMotion = reducedMotion,
                        tabs = tabs,
                        activeTabId = activeTab.id,
                        showingIncognito = tabsGridIncognito,
                        normalCount = normalCount,
                        incognitoCount = incognitoCount,
                        onSwitchMode = { tabsGridIncognito = it },
                        onSelectTab = { id ->
                            selectTab(id)
                            showTabsGrid = false
                        },
                        onCloseTab = { id -> closeTab(id) },
                        onCloseAllInMode = { incognito -> closeAllTabs(incognito) },
                        onNewTab = { incognito ->
                            openNewTabOrReuse(incognito)
                        },
                        onDismiss = { showTabsGrid = false },
                    )

                    when (activeScreen) {
                        ActiveScreen.BROWSER -> Unit
                        ActiveScreen.BOOKMARKS -> BookmarksScreen(
                            colors = colors,
                            bookmarks = bookmarks,
                            onBack = { activeScreen = ActiveScreen.BROWSER },
                            onOpenUrl = { url ->
                                activeTab.pendingUrl = null
                                activeTab.session.loadUri(url)
                                activeScreen = ActiveScreen.BROWSER
                            },
                            onAddClick = { linkDialogMode = LinkDialogMode.AddBookmark() },
                            onEditClick = { item -> linkDialogMode = LinkDialogMode.EditBookmark(item) },
                            onDelete = { id ->
                                bookmarks.removeAll { it.id == id }
                                persistBookmarks()
                            },
                        )

                        ActiveScreen.HISTORY -> HistoryScreen(
                            colors = colors,
                            history = history,
                            onBack = { activeScreen = ActiveScreen.BROWSER },
                            onOpenUrl = { url ->
                                activeTab.pendingUrl = null
                                activeTab.session.loadUri(url)
                                activeScreen = ActiveScreen.BROWSER
                            },
                            onDeleteItem = { item ->
                                history.removeAll { it.url == item.url && it.visitedAtMs == item.visitedAtMs }
                                persistHistory()
                            },
                            onClearAll = {
                                history.clear()
                                persistHistory()
                            },
                        )

                        ActiveScreen.DOWNLOADS -> DownloadsScreen(
                            colors = colors,
                            downloads = downloads,
                            onBack = { activeScreen = ActiveScreen.BROWSER },
                            onOpenDownload = { item -> openDownload(item, resources) },
                            onDeleteDownload = { id ->
                                downloads.removeAll { it.id == id }
                                persistDownloads()
                            },
                        )

                        ActiveScreen.SETTINGS -> SettingsScreen(
                            colors = colors,
                            settings = settings,
                            statusMessage = settingsStatus,
                            onBack = {
                                activeScreen = ActiveScreen.BROWSER
                                settingsStatus = null
                            },
                            onUpdateSettings = { next ->
                                applySettings(next)
                            },
                            onOpenIncognito = {
                                val created = createTab(incognito = true)
                                selectTab(created.id)
                                settingsStatus = null
                                activeScreen = ActiveScreen.BROWSER
                            },
                            onClearHistory = {
                                history.clear()
                                persistHistory()
                                settingsStatus = resources.getString(R.string.history_cleared)
                            },
                            onClearCacheCookies = {
                                val flags = StorageController.ClearFlags.COOKIES or
                                    StorageController.ClearFlags.ALL_CACHES or
                                    StorageController.ClearFlags.DOM_STORAGES
                                runtime.storageController.clearData(flags).accept({
                                    settingsStatus = resources.getString(R.string.cache_cookies_cleared)
                                })
                            },
                        )
                    }

                    StartPageCustomizeOverlay(
                        visible = showCustomizeSheet,
                        colors = colors,
                        reducedMotion = reducedMotion,
                        mode = settings.shortcutsMode,
                        limit = settings.shortcutsLimit,
                        shortcuts = shortcuts,
                        onSetMode = { mode -> applySettings(settings.copy(shortcutsMode = mode)) },
                        onSetLimit = { limit -> applySettings(settings.copy(shortcutsLimit = limit)) },
                        onAddShortcut = { linkDialogMode = LinkDialogMode.AddShortcut() },
                        onEditShortcut = { item -> linkDialogMode = LinkDialogMode.EditShortcut(item) },
                        onRemoveShortcut = { id ->
                            shortcuts.removeAll { it.id == id }
                            persistShortcuts()
                        },
                        onDismiss = { showCustomizeSheet = false },
                    )

                    MenuPopupOverlay(
                        visible = showMenuPopup,
                        colors = colors,
                        reducedMotion = reducedMotion,
                        onStartPage = onStartPage,
                        canGoBack = activeTab.canGoBack,
                        canGoForward = activeTab.canGoForward,
                        isLoading = activeTab.isLoading,
                        canShareOrBookmark = canBookmark,
                        isBookmarked = isBookmarked,
                        adblockEnabled = settings.adblockEnabled,
                        onBack = {
                            activeTab.session.goBack()
                            showMenuPopup = false
                        },
                        onForward = {
                            activeTab.session.goForward()
                            showMenuPopup = false
                        },
                        onReloadOrStop = {
                            if (activeTab.isLoading) activeTab.session.stop() else activeTab.session.reload()
                            showMenuPopup = false
                        },
                        onToggleBookmark = {
                            toggleBookmark(activeTab)
                            showMenuPopup = false
                        },
                        onShare = {
                            shareUrl(activeTab.url, activeTab.title)
                            showMenuPopup = false
                        },
                        onNewTab = {
                            openNewTabOrReuse(incognito = false)
                        },
                        onNewIncognitoTab = {
                            openNewTabOrReuse(incognito = true)
                        },
                        onOpenBookmarks = {
                            showMenuPopup = false
                            activeScreen = ActiveScreen.BOOKMARKS
                        },
                        onOpenHistory = {
                            showMenuPopup = false
                            activeScreen = ActiveScreen.HISTORY
                        },
                        onOpenDownloads = {
                            showMenuPopup = false
                            activeScreen = ActiveScreen.DOWNLOADS
                        },
                        onFindInPage = {
                            showMenuPopup = false
                            findOpen = true
                            if (findQuery.isNotEmpty()) {
                                runFind(activeTab, findQuery, backwards = false)
                            }
                        },
                        onCustomizeStartPage = {
                            showMenuPopup = false
                            showCustomizeSheet = true
                        },
                        onToggleAdblock = {
                            applySettings(settings.copy(adblockEnabled = !settings.adblockEnabled))
                        },
                        onOpenSettings = {
                            showMenuPopup = false
                            settingsStatus = null
                            activeScreen = ActiveScreen.SETTINGS
                        },
                        onDismiss = { showMenuPopup = false },
                    )

                    activeTileMenu?.let { tile ->
                        TileActionDialog(
                            colors = colors,
                            tile = tile,
                            onDismiss = { activeTileMenu = null },
                            onOpenNewTab = {
                                val created = createTab(incognito = false, initialUrl = tile.url)
                                selectTab(created.id)
                                activeTileMenu = null
                            },
                            onEdit = {
                                val existing = shortcuts.firstOrNull { it.id == tile.shortcutId }
                                activeTileMenu = null
                                if (existing != null) {
                                    linkDialogMode = LinkDialogMode.EditShortcut(existing)
                                }
                            },
                            onPin = {
                                shortcuts.add(
                                    ShortcutItem(
                                        id = nextShortcutId++,
                                        url = tile.url,
                                        title = tile.title.ifBlank { extractHost(tile.url) },
                                    ),
                                )
                                persistShortcuts()
                                activeTileMenu = null
                            },
                            onRemove = {
                                if (tile.isCustom && tile.shortcutId != null) {
                                    shortcuts.removeAll { it.id == tile.shortcutId }
                                    persistShortcuts()
                                } else {
                                    history.removeAll { normalizeTileUrl(it.url) == normalizeTileUrl(tile.url) }
                                    persistHistory()
                                }
                                activeTileMenu = null
                            },
                        )
                    }

                    linkDialogMode?.let { mode ->
                        val (titleRes, initTitle, initUrl) = when (mode) {
                            is LinkDialogMode.AddBookmark -> Triple(R.string.add_bookmark, "", "")
                            is LinkDialogMode.EditBookmark -> Triple(R.string.edit_bookmark, mode.item.title, mode.item.url)
                            is LinkDialogMode.AddShortcut -> Triple(R.string.add_shortcut, "", "")
                            is LinkDialogMode.EditShortcut -> Triple(R.string.edit_shortcut, mode.item.title, mode.item.url)
                        }
                        LinkEditDialog(
                            colors = colors,
                            dialogTitle = resources.getString(titleRes),
                            initialTitle = initTitle,
                            initialUrl = initUrl,
                            onDismiss = { linkDialogMode = null },
                            onSave = { rawTitle, rawUrl ->
                                val resolved = normalizeBookmarkUrl(rawUrl)
                                if (resolved != null) {
                                    when (mode) {
                                        is LinkDialogMode.AddBookmark -> {
                                            bookmarks.add(
                                                BookmarkItem(
                                                    id = nextBookmarkId++,
                                                    url = resolved,
                                                    title = rawTitle,
                                                ),
                                            )
                                            persistBookmarks()
                                        }
                                        is LinkDialogMode.EditBookmark -> {
                                            val idx = bookmarks.indexOfFirst { it.id == mode.item.id }
                                            if (idx >= 0) {
                                                bookmarks[idx] = mode.item.copy(title = rawTitle, url = resolved)
                                                persistBookmarks()
                                            }
                                        }
                                        is LinkDialogMode.AddShortcut -> {
                                            shortcuts.add(
                                                ShortcutItem(
                                                    id = nextShortcutId++,
                                                    url = resolved,
                                                    title = rawTitle,
                                                ),
                                            )
                                            persistShortcuts()
                                        }
                                        is LinkDialogMode.EditShortcut -> {
                                            val idx = shortcuts.indexOfFirst { it.id == mode.item.id }
                                            if (idx >= 0) {
                                                shortcuts[idx] = mode.item.copy(title = rawTitle, url = resolved)
                                                persistShortcuts()
                                            }
                                        }
                                    }
                                }
                                linkDialogMode = null
                            },
                        )
                    }
                }
            }
        }
    }

    private fun openSearchOverlay(activeTab: BrowserTab) {
        if (findOpen) closeFind(activeTab)
        searchInitialText = if (isStartPage(activeTab.url)) "" else activeTab.url
        searchOpen = true
    }

    private fun openTabsGrid(activeTab: BrowserTab) {
        tabsGridIncognito = activeTab.isIncognito
        captureTabThumbnail(activeTab) {
            showTabsGrid = true
        }
    }

    private fun captureTabThumbnail(tab: BrowserTab, onDone: (() -> Unit)? = null) {
        val view = geckoView
        if (view == null || tab.id != activeTabId || isStartPage(tab.url) ||
            tab.pendingUrl != null || view.visibility != View.VISIBLE ||
            view.width <= 0 || view.height <= 0
        ) {
            onDone?.invoke()
            return
        }
        var finished = false
        val finish = Runnable {
            if (!finished) {
                finished = true
                onDone?.invoke()
            }
        }
        if (onDone != null) {
            // Avoid hanging tab-switcher open if GeckoView drops a frame callback.
            view.postDelayed(finish, 200L)
        }
        try {
            view.capturePixels().accept(
                { raw ->
                    val scaled = if (raw != null && !raw.isRecycled) {
                        val copy = scaleThumbnail(raw, maxWidth = 360)
                        raw.recycle()
                        copy
                    } else {
                        null
                    }
                    runOnUiThread {
                        if (scaled != null && tabs.any { it.id == tab.id } && !isStartPage(tab.url)) {
                            tab.thumbnail = scaled
                        }
                        finish.run()
                    }
                },
                {
                    runOnUiThread { finish.run() }
                },
            )
        } catch (_: Throwable) {
            finish.run()
        }
    }

    private fun scaleThumbnail(src: Bitmap, maxWidth: Int): Bitmap {
        val ratio = if (src.width > maxWidth && src.width > 0) maxWidth.toFloat() / src.width else 1f
        val targetW = (src.width * ratio).toInt().coerceAtLeast(1)
        val targetH = (src.height * ratio).toInt().coerceAtLeast(1)
        // RGB_565 halves thumbnail memory versus ARGB_8888 for opaque page previews.
        val out = Bitmap.createBitmap(targetW, targetH, Bitmap.Config.RGB_565)
        Canvas(out).drawBitmap(src, null, Rect(0, 0, targetW, targetH), Paint(Paint.FILTER_BITMAP_FLAG))
        return out
    }

    private fun toggleStartPageIncognito(activeTab: BrowserTab) {
        if (!activeTab.isIncognito) {
            val created = createTab(incognito = true)
            tabs.remove(activeTab)
            activeTab.thumbnail = null
            selectTab(created.id)
            disposeSession(activeTab.session)
        } else {
            val target = tabs.firstOrNull { !it.isIncognito && isStartPage(it.url) }
                ?: createTab(incognito = false, initialUrl = newTabUrl())
            tabs.remove(activeTab)
            activeTab.thumbnail = null
            selectTab(target.id)
            disposeSession(activeTab.session)
        }
        persistSession()
    }

    private fun openNewTabOrReuse(incognito: Boolean) {
        val active = tabs.firstOrNull { it.id == activeTabId }
        if (active != null && active.isIncognito == incognito && isStartPage(active.url)) {
            activeScreen = ActiveScreen.BROWSER
            showTabsGrid = false
            showMenuPopup = false
            return
        }
        val created = createTab(
            incognito = incognito,
            initialUrl = if (incognito) START_PAGE else newTabUrl(),
        )
        selectTab(created.id)
        activeScreen = ActiveScreen.BROWSER
        showTabsGrid = false
        showMenuPopup = false
    }

    private fun newTabUrl(): String {
        val raw = settings.homePage.trim()
        if (raw.isEmpty()) return START_PAGE
        return normalizeBookmarkUrl(raw) ?: START_PAGE
    }

    private fun applySettings(next: AppSettings) {
        val prevAdblock = settings.adblockEnabled
        settings = next
        storage.saveSettings(next)
        if (prevAdblock != next.adblockEnabled) {
            for (tab in tabs) {
                tab.session.settings.useTrackingProtection = next.adblockEnabled
                if (!isStartPage(tab.url) && tab.pendingUrl == null) {
                    tab.session.reload()
                }
            }
        }
    }

    private fun runFind(tab: BrowserTab, query: String, backwards: Boolean) {
        if (query.isEmpty()) {
            tab.session.finder.clear()
            findMatchLabel = ""
            return
        }
        val flags = if (backwards) {
            GeckoSession.FINDER_FIND_BACKWARDS
        } else {
            GeckoSession.FINDER_FIND_FORWARD
        }
        val expectedQuery = query
        tab.session.finder.find(query, flags).accept({ res ->
            runOnUiThread {
                if (!findOpen || tab.id != activeTabId || findQuery != expectedQuery) return@runOnUiThread
                findMatchLabel = when {
                    res != null && res.found && res.total > 0 -> "${res.current}/${res.total}"
                    res != null && res.found -> "${res.current}"
                    else -> "0/0"
                }
            }
        })
    }

    private fun closeFind(tab: BrowserTab) {
        findOpen = false
        findQuery = ""
        findMatchLabel = ""
        tab.session.finder.clear()
    }

    private fun createTab(
        incognito: Boolean,
        initialUrl: String = START_PAGE,
        initialTitle: String = "",
        loadImmediately: Boolean = true,
    ): BrowserTab {
        val id = nextTabId++
        val sessionSettings = GeckoSessionSettings.Builder()
            .usePrivateMode(incognito)
            .useTrackingProtection(settings.adblockEnabled)
            .build()
        val session = GeckoSession(sessionSettings)
        val pending = if (!loadImmediately && !isStartPage(initialUrl)) initialUrl else null
        val tab = BrowserTab(
            id = id,
            session = session,
            isIncognito = incognito,
            initialUrl = initialUrl,
            initialTitle = initialTitle,
            pendingUrl = pending,
        )

        session.progressDelegate = object : GeckoSession.ProgressDelegate {
            override fun onPageStart(session: GeckoSession, url: String) {
                tab.isLoading = true
                tab.loadProgress = 0
                tab.title = ""
            }

            override fun onPageStop(session: GeckoSession, success: Boolean) {
                tab.isLoading = false
                tab.loadProgress = 0
                if (success && !isStartPage(tab.url)) {
                    geckoView?.postDelayed({ captureTabThumbnail(tab) }, 250L)
                }
            }

            override fun onProgressChange(session: GeckoSession, progress: Int) {
                tab.loadProgress = progress.coerceIn(0, 100)
            }
        }

        session.contentDelegate = object : GeckoSession.ContentDelegate {
            override fun onTitleChange(session: GeckoSession, title: String?) {
                val clean = title.orEmpty().trim()
                tab.title = clean
                if (!tab.isIncognito && clean.isNotEmpty() && !isStartPage(tab.url)) {
                    val idx = history.indexOfFirst { it.url == tab.url }
                    if (idx >= 0 && history[idx].title != clean) {
                        history[idx] = history[idx].copy(title = clean)
                        persistHistory()
                    }
                    persistSession()
                }
            }

            override fun onExternalResponse(session: GeckoSession, response: WebResponse) {
                if (!tab.isIncognito) {
                    handleDownload(response)
                } else {
                    response.body?.close()
                }
            }
        }

        session.navigationDelegate = object : GeckoSession.NavigationDelegate {
            override fun onLocationChange(
                session: GeckoSession,
                url: String?,
                perms: List<GeckoSession.PermissionDelegate.ContentPermission>,
                hasUserGesture: Boolean,
            ) {
                val resolved = url.orEmpty()
                if (tab.pendingUrl != null && isStartPage(resolved)) {
                    return
                }
                tab.url = resolved
                if (isStartPage(resolved)) {
                    tab.thumbnail = null
                }
                recordHistory(tab, resolved)
                persistSession()
            }

            override fun onCanGoBack(session: GeckoSession, canGoBack: Boolean) {
                tab.canGoBack = canGoBack
            }

            override fun onCanGoForward(session: GeckoSession, canGoForward: Boolean) {
                tab.canGoForward = canGoForward
            }
        }

        session.open(runtime)
        session.setActive(false)
        session.setPriorityHint(GeckoSession.PRIORITY_DEFAULT)
        if (loadImmediately && !isStartPage(initialUrl)) {
            session.loadUri(initialUrl)
        } else {
            session.loadUri(START_PAGE)
        }
        tabs.add(tab)
        persistSession()
        return tab
    }

    private fun handleDownload(response: WebResponse) {
        val fileName = guessFileName(response)
        val mimeType = guessMimeType(response)
        val id = nextDownloadId++
        val entry = DownloadItem(
            id = id,
            fileName = fileName,
            url = response.uri,
            uriString = "",
            mimeType = mimeType,
            bytes = 0L,
            status = DownloadStatus.DOWNLOADING,
            createdAtMs = System.currentTimeMillis(),
        )
        downloads.add(0, entry)
        persistDownloads()
        val locRes = localizedResources(this, settings.language)
        Toast.makeText(this, "${locRes.getString(R.string.download_started)}: $fileName", Toast.LENGTH_SHORT).show()

        ioExecutor.execute {
            try {
                val (uriString, size) = saveWebResponseToDisk(this, response, fileName, mimeType)
                runOnUiThread {
                    val idx = downloads.indexOfFirst { it.id == id }
                    if (idx >= 0) {
                        downloads[idx] = downloads[idx].copy(
                            uriString = uriString,
                            bytes = size,
                            status = DownloadStatus.COMPLETED,
                        )
                        persistDownloads()
                    }
                }
            } catch (_: Throwable) {
                runOnUiThread {
                    val idx = downloads.indexOfFirst { it.id == id }
                    if (idx >= 0) {
                        downloads[idx] = downloads[idx].copy(status = DownloadStatus.FAILED)
                        persistDownloads()
                    }
                }
            }
        }
    }

    private fun openDownload(item: DownloadItem, resources: android.content.res.Resources) {
        if (item.status != DownloadStatus.COMPLETED || item.uriString.isBlank()) {
            Toast.makeText(this, resources.getString(R.string.file_unavailable), Toast.LENGTH_SHORT).show()
            return
        }
        try {
            val uri = Uri.parse(item.uriString)
            contentResolver.openFileDescriptor(uri, "r")?.close()
                ?: error("missing")
            val intent = Intent(Intent.ACTION_VIEW).apply {
                setDataAndType(uri, item.mimeType)
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }
            startActivity(intent)
        } catch (_: Throwable) {
            Toast.makeText(this, resources.getString(R.string.file_unavailable), Toast.LENGTH_SHORT).show()
        }
    }

    private fun shareUrl(url: String, title: String) {
        if (isStartPage(url)) return
        val intent = Intent(Intent.ACTION_SEND).apply {
            type = "text/plain"
            putExtra(Intent.EXTRA_TEXT, url)
            if (title.isNotBlank()) putExtra(Intent.EXTRA_SUBJECT, title)
        }
        startActivity(Intent.createChooser(intent, null))
    }

    private fun selectTab(id: Long) {
        val target = tabs.firstOrNull { it.id == id } ?: return
        val prev = tabs.firstOrNull { it.id == activeTabId }
        activeTabId = target.id
        if (findOpen) {
            closeFind(prev ?: target)
        }
        val deferred = target.pendingUrl
        syncSessionPriorities()
        if (deferred != null) {
            target.pendingUrl = null
            target.session.loadUri(deferred)
        }
        persistSession()
    }

    private fun closeTab(id: Long) {
        val idx = tabs.indexOfFirst { it.id == id }
        if (idx < 0) return
        val removed = tabs.removeAt(idx)

        if (tabs.isEmpty()) {
            val replacement = createTab(incognito = false, initialUrl = newTabUrl())
            tabsGridIncognito = false
            selectTab(replacement.id)
        } else if (activeTabId == removed.id) {
            val sameMode = tabs.firstOrNull { it.isIncognito == removed.isIncognito }
            val next = sameMode ?: tabs.first()
            if (sameMode == null) tabsGridIncognito = next.isIncognito
            selectTab(next.id)
        }

        removed.thumbnail = null
        disposeSession(removed.session)
        persistSession()
    }

    private fun closeAllTabs(incognito: Boolean) {
        val toClose = tabs.filter { it.isIncognito == incognito }
        if (toClose.isEmpty()) return
        tabs.removeAll { it.isIncognito == incognito }
        if (tabs.isEmpty()) {
            val replacement = createTab(incognito = false, initialUrl = newTabUrl())
            tabsGridIncognito = false
            selectTab(replacement.id)
        } else if (toClose.any { it.id == activeTabId }) {
            val next = tabs.first()
            tabsGridIncognito = next.isIncognito
            selectTab(next.id)
        }
        for (tab in toClose) {
            tab.thumbnail = null
            disposeSession(tab.session)
        }
        persistSession()
    }

    private fun disposeSession(session: GeckoSession) {
        if (geckoView?.tag === session) {
            geckoView?.releaseSession()
            geckoView?.tag = null
        }
        session.progressDelegate = null
        session.contentDelegate = null
        session.navigationDelegate = null
        session.close()
    }

    private fun recordHistory(tab: BrowserTab, url: String) {
        if (tab.isIncognito || isStartPage(url)) return
        val key = normalizeTileUrl(url)
        val existingIdx = history.indexOfFirst { normalizeTileUrl(it.url) == key }
        val prevCount = if (existingIdx >= 0) history[existingIdx].visitCount else 0
        if (existingIdx >= 0) history.removeAt(existingIdx)
        history.add(
            0,
            HistoryItem(
                url = url,
                title = tab.title,
                visitedAtMs = System.currentTimeMillis(),
                visitCount = prevCount + 1,
            ),
        )
        if (history.size > 500) {
            history.removeAt(history.lastIndex)
        }
        persistHistory()
    }

    private fun toggleBookmark(tab: BrowserTab) {
        if (isStartPage(tab.url)) return
        val existingIdx = bookmarks.indexOfFirst { it.url == tab.url }
        if (existingIdx >= 0) {
            bookmarks.removeAt(existingIdx)
        } else {
            bookmarks.add(
                BookmarkItem(
                    id = nextBookmarkId++,
                    url = tab.url,
                    title = tab.title.ifBlank { extractHost(tab.url) },
                ),
            )
        }
        persistBookmarks()
    }

    private fun persistBookmarks() {
        val snapshot = bookmarks.toList()
        ioExecutor.execute { storage.saveBookmarks(snapshot) }
    }

    private fun persistShortcuts() {
        val snapshot = shortcuts.toList()
        ioExecutor.execute { storage.saveShortcuts(snapshot) }
    }

    private fun persistHistory() {
        val snapshot = history.toList()
        ioExecutor.execute { storage.saveHistory(snapshot) }
    }

    private fun persistDownloads() {
        val snapshot = downloads.toList()
        ioExecutor.execute { storage.saveDownloads(snapshot) }
    }

    private fun persistSession() {
        if (restoringSession) return
        val normalTabs = tabs.filter { !it.isIncognito }
        val activeIdx = normalTabs.indexOfFirst { it.id == activeTabId }.coerceAtLeast(0)
        val snapshot = SavedSession(
            activeIndex = activeIdx,
            tabs = normalTabs.map { SavedSessionTab(url = it.url, title = it.title) },
        )
        ioExecutor.execute { storage.saveSession(snapshot) }
    }

    private fun syncSessionPriorities() {
        for (tab in tabs) {
            val isActive = tab.id == activeTabId
            tab.session.setActive(isActive)
            tab.session.setPriorityHint(
                if (isActive) GeckoSession.PRIORITY_HIGH else GeckoSession.PRIORITY_DEFAULT,
            )
        }
    }

    private fun discardInactiveTabs(clearThumbnails: Boolean) {
        for (tab in tabs) {
            if (tab.id == activeTabId) continue
            if (!isStartPage(tab.url) && tab.pendingUrl == null) {
                tab.pendingUrl = tab.url
                tab.isLoading = false
                tab.loadProgress = 0
                tab.session.setActive(false)
                tab.session.setPriorityHint(GeckoSession.PRIORITY_DEFAULT)
                tab.session.loadUri(START_PAGE)
            }
            if (clearThumbnails) {
                tab.thumbnail = null
            }
        }
    }

    override fun onResume() {
        super.onResume()
        syncSessionPriorities()
    }

    override fun onStop() {
        persistSession()
        for (tab in tabs) {
            tab.session.setActive(false)
            tab.session.setPriorityHint(GeckoSession.PRIORITY_DEFAULT)
        }
        super.onStop()
    }

    override fun onTrimMemory(level: Int) {
        super.onTrimMemory(level)
        if (level >= ComponentCallbacks2.TRIM_MEMORY_BACKGROUND) {
            discardInactiveTabs(clearThumbnails = level >= ComponentCallbacks2.TRIM_MEMORY_COMPLETE)
        }
    }

    override fun onDestroy() {
        geckoView?.releaseSession()
        geckoView?.tag = null
        geckoView = null
        for (tab in tabs) {
            tab.thumbnail = null
            tab.session.progressDelegate = null
            tab.session.contentDelegate = null
            tab.session.navigationDelegate = null
            tab.session.close()
        }
        tabs.clear()
        ioExecutor.shutdown()
        super.onDestroy()
    }
}

private fun unfocusedDisplayUrl(url: String): String {
    if (isStartPage(url)) return ""
    return extractHost(url).ifBlank { url }
}

private fun normalizeBookmarkUrl(raw: String): String? {
    val input = raw.trim()
    if (input.isEmpty()) return null
    return if (input.startsWith("http://", ignoreCase = true) ||
        input.startsWith("https://", ignoreCase = true)
    ) {
        input
    } else {
        "https://$input"
    }
}

private fun resolveTargetUrl(raw: String, engine: SearchEngine): String? {
    val input = raw.trim()
    if (input.isEmpty()) return null
    if (input.startsWith("http://", ignoreCase = true) ||
        input.startsWith("https://", ignoreCase = true)
    ) {
        return input
    }
    val looksLikeDomain = input.none(Char::isWhitespace) &&
        input.contains('.') &&
        !input.startsWith('.') &&
        !input.endsWith('.')
    return if (looksLikeDomain) "https://$input" else engine.queryUrl(input)
}
