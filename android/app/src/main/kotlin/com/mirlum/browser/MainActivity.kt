package com.mirlum.browser

import android.content.Intent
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

class MainActivity : ComponentActivity() {
    private lateinit var runtime: GeckoRuntime
    private lateinit var storage: MirlumStorage
    private val ioExecutor = Executors.newSingleThreadExecutor()

    private var geckoView: GeckoView? = null
    private var nextTabId = 1L
    private var nextBookmarkId = 1L
    private var nextDownloadId = 1L

    private val tabs = mutableStateListOf<BrowserTab>()
    private var activeTabId by mutableLongStateOf(0L)
    private var addressText by mutableStateOf("")
    private var startQuery by mutableStateOf("")
    private var isAddressFocused by mutableStateOf(false)
    private var isStartFocused by mutableStateOf(false)

    private var activeScreen by mutableStateOf(ActiveScreen.BROWSER)
    private var showTabsGrid by mutableStateOf(false)
    private var tabsGridIncognito by mutableStateOf(false)
    private var showMenuSheet by mutableStateOf(false)
    private var settingsStatus by mutableStateOf<String?>(null)

    private var editingBookmark by mutableStateOf<BookmarkItem?>(null)
    private var showBookmarkDialog by mutableStateOf(false)

    private val bookmarks = mutableStateListOf<BookmarkItem>()
    private val history = mutableStateListOf<HistoryItem>()
    private val downloads = mutableStateListOf<DownloadItem>()
    private var settings by mutableStateOf(AppSettings())

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        storage = MirlumStorage(this)
        settings = storage.loadSettings()
        bookmarks.addAll(storage.loadBookmarks())
        nextBookmarkId = (bookmarks.maxOfOrNull { it.id } ?: 0L) + 1L
        history.addAll(storage.loadHistory())
        downloads.addAll(storage.loadDownloads())
        nextDownloadId = (downloads.maxOfOrNull { it.id } ?: 0L) + 1L

        runtime = GeckoRuntime.getDefault(this)
        val initialTab = createTab(incognito = false)
        activeTabId = initialTab.id
        addressText = unfocusedDisplayUrl(initialTab.url)

        setContent {
            val resources = remember(settings.language) { localizedResources(this, settings.language) }
            val systemDark = isSystemInDarkTheme()
            val effectiveDark = when (settings.themeMode) {
                ThemeMode.SYSTEM -> systemDark
                ThemeMode.DARK -> true
                ThemeMode.LIGHT -> false
            }
            val activeTab = tabs.firstOrNull { it.id == activeTabId } ?: tabs.first()
            val colors = mirlumColors(effectiveDark, activeTab.isIncognito)
            val reducedMotion = rememberReducedMotion()
            val focusManager = LocalFocusManager.current
            val keyboardController = LocalSoftwareKeyboardController.current
            val onStartPage = isStartPage(activeTab.url)

            SideEffect {
                val barArgb = colors.chrome.toArgb()
                val style = if (colors.isDark) {
                    SystemBarStyle.dark(barArgb)
                } else {
                    SystemBarStyle.light(barArgb, barArgb)
                }
                enableEdgeToEdge(statusBarStyle = style, navigationBarStyle = style)
            }

            BackHandler(
                enabled = showBookmarkDialog || showMenuSheet || activeScreen != ActiveScreen.BROWSER ||
                    showTabsGrid || activeTab.canGoBack,
            ) {
                when {
                    showBookmarkDialog -> {
                        showBookmarkDialog = false
                        editingBookmark = null
                    }
                    showMenuSheet -> showMenuSheet = false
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
            val showGecko = activeScreen == ActiveScreen.BROWSER && !showTabsGrid && !onStartPage

            CompositionLocalProvider(LocalMirlumResources provides resources) {
                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .background(if (onStartPage && activeScreen == ActiveScreen.BROWSER) colors.canvas else colors.chrome)
                        .statusBarsPadding()
                        .navigationBarsPadding()
                        .imePadding(),
                ) {
                    Column(modifier = Modifier.fillMaxSize()) {
                        if (!onStartPage) {
                            MobileToolbar(
                                colors = colors,
                                addressText = addressText,
                                currentUrl = activeTab.url,
                                isAddressFocused = isAddressFocused,
                                isIncognito = activeTab.isIncognito,
                                tabCount = visibleTabCount,
                                isLoading = activeTab.isLoading,
                                loadProgress = activeTab.loadProgress,
                                onAddressChange = { addressText = it },
                                onFocusChange = { focused ->
                                    isAddressFocused = focused
                                    addressText = if (focused) activeTab.url else unfocusedDisplayUrl(activeTab.url)
                                },
                                onSubmit = {
                                    val target = resolveTargetUrl(addressText, settings.searchEngine)
                                        ?: return@MobileToolbar
                                    activeTab.session.loadUri(target)
                                    focusManager.clearFocus()
                                    keyboardController?.hide()
                                },
                                onOpenTabs = {
                                    focusManager.clearFocus()
                                    keyboardController?.hide()
                                    showMenuSheet = false
                                    tabsGridIncognito = activeTab.isIncognito
                                    showTabsGrid = true
                                },
                                onOpenMenu = {
                                    focusManager.clearFocus()
                                    keyboardController?.hide()
                                    showMenuSheet = true
                                },
                            )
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
                                    query = startQuery,
                                    isFocused = isStartFocused,
                                    bookmarks = bookmarks,
                                    onQueryChange = { startQuery = it },
                                    onFocusChange = { isStartFocused = it },
                                    onSubmit = {
                                        val target = resolveTargetUrl(startQuery, settings.searchEngine)
                                            ?: return@StartPageView
                                        startQuery = ""
                                        focusManager.clearFocus()
                                        keyboardController?.hide()
                                        activeTab.session.loadUri(target)
                                    },
                                    onOpenBookmark = { url ->
                                        focusManager.clearFocus()
                                        keyboardController?.hide()
                                        activeTab.session.loadUri(url)
                                    },
                                    onAddTile = {
                                        editingBookmark = null
                                        showBookmarkDialog = true
                                    },
                                    onOpenTabs = {
                                        focusManager.clearFocus()
                                        keyboardController?.hide()
                                        tabsGridIncognito = activeTab.isIncognito
                                        showTabsGrid = true
                                    },
                                    onOpenMenu = {
                                        focusManager.clearFocus()
                                        keyboardController?.hide()
                                        showMenuSheet = true
                                    },
                                )
                            }
                        }
                    }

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
                            val created = createTab(incognito)
                            selectTab(created.id)
                            showTabsGrid = false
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
                                activeTab.session.loadUri(url)
                                activeScreen = ActiveScreen.BROWSER
                            },
                            onAddClick = {
                                editingBookmark = null
                                showBookmarkDialog = true
                            },
                            onEditClick = { item ->
                                editingBookmark = item
                                showBookmarkDialog = true
                            },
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
                            onSetTheme = { mode ->
                                settings = settings.copy(themeMode = mode)
                                storage.saveSettings(settings)
                            },
                            onSetLanguage = { lang ->
                                settings = settings.copy(language = lang)
                                storage.saveSettings(settings)
                            },
                            onSetSearchEngine = { engine ->
                                settings = settings.copy(searchEngine = engine)
                                storage.saveSettings(settings)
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

                    MenuBottomSheetOverlay(
                        visible = showMenuSheet,
                        colors = colors,
                        reducedMotion = reducedMotion,
                        canGoBack = activeTab.canGoBack,
                        canGoForward = activeTab.canGoForward,
                        isLoading = activeTab.isLoading,
                        canShareOrBookmark = canBookmark,
                        isBookmarked = isBookmarked,
                        onBack = {
                            activeTab.session.goBack()
                            showMenuSheet = false
                        },
                        onForward = {
                            activeTab.session.goForward()
                            showMenuSheet = false
                        },
                        onReloadOrStop = {
                            if (activeTab.isLoading) activeTab.session.stop() else activeTab.session.reload()
                            showMenuSheet = false
                        },
                        onToggleBookmark = {
                            toggleBookmark(activeTab)
                            showMenuSheet = false
                        },
                        onShare = {
                            shareUrl(activeTab.url, activeTab.title)
                            showMenuSheet = false
                        },
                        onNewIncognitoTab = {
                            val created = createTab(incognito = true)
                            selectTab(created.id)
                            activeScreen = ActiveScreen.BROWSER
                            showMenuSheet = false
                        },
                        onOpenBookmarks = {
                            showMenuSheet = false
                            activeScreen = ActiveScreen.BOOKMARKS
                        },
                        onOpenHistory = {
                            showMenuSheet = false
                            activeScreen = ActiveScreen.HISTORY
                        },
                        onOpenDownloads = {
                            showMenuSheet = false
                            activeScreen = ActiveScreen.DOWNLOADS
                        },
                        onOpenSettings = {
                            showMenuSheet = false
                            settingsStatus = null
                            activeScreen = ActiveScreen.SETTINGS
                        },
                        onDismiss = { showMenuSheet = false },
                    )

                    if (showBookmarkDialog) {
                        val existing = editingBookmark
                        BookmarkEditDialog(
                            colors = colors,
                            initialTitle = existing?.title.orEmpty(),
                            initialUrl = existing?.url.orEmpty(),
                            isEditing = existing != null,
                            onDismiss = {
                                showBookmarkDialog = false
                                editingBookmark = null
                            },
                            onSave = { rawTitle, rawUrl ->
                                val resolved = normalizeBookmarkUrl(rawUrl)
                                if (resolved != null) {
                                    if (existing != null) {
                                        val idx = bookmarks.indexOfFirst { it.id == existing.id }
                                        if (idx >= 0) {
                                            bookmarks[idx] = existing.copy(
                                                title = rawTitle,
                                                url = resolved,
                                            )
                                        }
                                    } else {
                                        bookmarks.add(
                                            BookmarkItem(
                                                id = nextBookmarkId++,
                                                url = resolved,
                                                title = rawTitle,
                                            ),
                                        )
                                    }
                                    persistBookmarks()
                                }
                                showBookmarkDialog = false
                                editingBookmark = null
                            },
                        )
                    }
                }
            }
        }
    }

    private fun createTab(incognito: Boolean): BrowserTab {
        val id = nextTabId++
        val sessionSettings = GeckoSessionSettings.Builder()
            .usePrivateMode(incognito)
            .build()
        val session = GeckoSession(sessionSettings)
        val tab = BrowserTab(id = id, session = session, isIncognito = incognito)

        session.progressDelegate = object : GeckoSession.ProgressDelegate {
            override fun onPageStart(session: GeckoSession, url: String) {
                tab.isLoading = true
                tab.loadProgress = 0
            }

            override fun onPageStop(session: GeckoSession, success: Boolean) {
                tab.isLoading = false
                tab.loadProgress = 0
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
                }
            }

            override fun onExternalResponse(session: GeckoSession, response: WebResponse) {
                handleDownload(response)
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
                tab.url = resolved
                if (tab.id == activeTabId && !isAddressFocused) {
                    addressText = unfocusedDisplayUrl(resolved)
                }
                recordHistory(tab, resolved)
            }

            override fun onCanGoBack(session: GeckoSession, canGoBack: Boolean) {
                tab.canGoBack = canGoBack
            }

            override fun onCanGoForward(session: GeckoSession, canGoForward: Boolean) {
                tab.canGoForward = canGoForward
            }
        }

        session.open(runtime)
        session.loadUri(START_PAGE)
        tabs.add(tab)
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
        activeTabId = target.id
        if (!isAddressFocused) {
            addressText = unfocusedDisplayUrl(target.url)
        }
    }

    private fun closeTab(id: Long) {
        val idx = tabs.indexOfFirst { it.id == id }
        if (idx < 0) return
        val removed = tabs.removeAt(idx)

        if (tabs.isEmpty()) {
            val replacement = createTab(incognito = false)
            tabsGridIncognito = false
            selectTab(replacement.id)
        } else if (activeTabId == removed.id) {
            val sameMode = tabs.firstOrNull { it.isIncognito == removed.isIncognito }
            val next = sameMode ?: tabs.first()
            if (sameMode == null) tabsGridIncognito = next.isIncognito
            selectTab(next.id)
        }

        disposeSession(removed.session)
    }

    private fun closeAllTabs(incognito: Boolean) {
        val toClose = tabs.filter { it.isIncognito == incognito }
        if (toClose.isEmpty()) return
        tabs.removeAll { it.isIncognito == incognito }
        if (tabs.isEmpty()) {
            val replacement = createTab(incognito = false)
            tabsGridIncognito = false
            selectTab(replacement.id)
        } else if (toClose.any { it.id == activeTabId }) {
            val next = tabs.first()
            tabsGridIncognito = next.isIncognito
            selectTab(next.id)
        }
        for (tab in toClose) {
            disposeSession(tab.session)
        }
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
        if (history.firstOrNull()?.url == url) return
        history.removeAll { it.url == url }
        history.add(0, HistoryItem(url = url, title = tab.title, visitedAtMs = System.currentTimeMillis()))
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

    private fun persistHistory() {
        val snapshot = history.toList()
        ioExecutor.execute { storage.saveHistory(snapshot) }
    }

    private fun persistDownloads() {
        val snapshot = downloads.toList()
        ioExecutor.execute { storage.saveDownloads(snapshot) }
    }

    override fun onDestroy() {
        geckoView?.releaseSession()
        geckoView?.tag = null
        geckoView = null
        for (tab in tabs) {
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
