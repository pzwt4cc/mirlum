package com.mirlum.browser

import android.os.Bundle
import android.view.View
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
import androidx.compose.runtimeruntime.SideEffectSideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateListOfmutableLongStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.toArgbtoArgb
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.viewinterop.AndroidView
import org.mozilla.geckoview.GeckoRuntime
import org.mozilla.geckoview.GeckoSession
import org.mozilla.geckoview.GeckoSessionSettings
import org.mozilla.geckoview.GeckoView
import java.net.URLEncoder
import java.nio.charset.StandardCharsets

internalinternal const val START_PAGE = "about:blank"

class MainActivity : ComponentActivity() {
    private lateinit var runtimeruntime: GeckoRuntimeGeckoRuntime
    private var geckoView: GeckoView? = null
    private var nextTabId = 1L

    private val tabs = mutableStateListOf<BrowserTab>()
    private var activeTabId by mutableLongStateOf(0L)
    private var addressText by mutableStateOf("")
    private var isAddressFocused by mutableStateOf(false)

    private var showTabsGrid by mutableStateOf(false)
    private var tabsGridIncognito by mutableStateOf(false)
    private var showMenuSheet by mutableStateOf(false)
    private var sheetView by mutableStateOf(SheetView.MAIN)
    private var themeMode by mutableStateOf(ThemeMode.SYSTEM)

    // shortcut: in-memory MVP lists, persist to disk when Android storage layer is added
    private val bookmarks = mutableStateListOf<SavedEntry>()
    private val history = mutableStateListOf<SavedEntry>()

    private var showTabsGrid by mutableStateOf(false)
    private var tabsGridIncognito by mutableStateOf(false)
    private var showMenuSheet by mutableStateOf(false)
    private var sheetView by mutableStateOf(SheetView.MAIN)
    private var themeMode by mutableStateOf(ThemeMode.SYSTEM)

    // shortcut: in-memory MVP lists, persist to disk when Android storage layer is added
    private val bookmarks = mutableStateListOf<SavedEntry>()
    private val history = mutableStateListOf<SavedEntry>()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        runtime = GeckoRuntime.getDefault(this)
        val initialTab = createTab(incognito = false)
        activeTabId = initialTab.id
        addressText = displayUrl(initialTab.url)
        runtime = GeckoRuntime.getDefault(this)
        val initialTab = createTab(incognito = false)
        activeTabId = initialTab.id
        addressText = displayUrl(initialTab.url)

        setContent {
            val systemDark = isSystemInDarkTheme()
            val effectiveDark = when (themeMode) {
                ThemeMode.SYSTEM -> systemDark
                ThemeMode.DARK -> true
                ThemeMode.LIGHT -> false
            }
            val activeTab = tabs.firstOrNull { it.id == activeTabId } ?: tabs.first()
            val colors = mirlumColors(effectiveDark, activeTab.isIncognito)
            val reducedMotion = rememberReducedMotion()
            val focusManager = LocalFocusManager.current
            val keyboardController = LocalSoftwareKeyboardController.current

            SideEffectSideEffect {
                val barArgb = colorsval barArgb = colors.chrome.toArgbchrome.toArgb()
                val style = if (colors.isDark) {
                    SystemBarStyle.dark(barArgb)
                } else {
                    SystemBarStyle.light(barArgb, barArgb)
                }
                enableEdgeToEdge(statusBarStyle = style, navigationBarStyle = style)
            }

            BackHandler(enabled = showMenuSheet || showTabsGrid || activeTab.canGoBack) {
                when {
                    showMenuSheet && sheetView != SheetView.MAIN -> sheetView = SheetView.MAIN
                    showMenuSheet -> showMenuSheet = false
                    showTabsGrid -> showTabsGrid = false
                    activeTab.canGoBack -> activeTab.session.goBack()
                }
            }

            val visibleTabCount = tabs.count { it.isIncognito == activeTab.isIncognito }
            val normalCount = tabs.count { !it.isIncognito }
            val incognitoCount = tabs.count { it.isIncognito }
            val canBookmark = activeTab.url.isNotBlank() && activeTab.url != START_PAGE
            val isBookmarked = canBookmark && bookmarks.any { it.url == activeTab.url }

            Box(
            BackHandler(enabled = showMenuSheet || showTabsGrid || activeTab.canGoBack) {
                when {
                    showMenuSheet && sheetView != SheetView.MAIN -> sheetView = SheetView.MAIN
                    showMenuSheet -> showMenuSheet = false
                    showTabsGrid -> showTabsGrid = false
                    activeTab.canGoBack -> activeTab.session.goBack()
                }
            }

            val visibleTabCount = tabs.count { it.isIncognito == activeTab.isIncognito }
            val normalCount = tabs.count { !it.isIncognito }
            val incognitoCount = tabs.count { it.isIncognito }
            val canBookmark = activeTab.url.isNotBlank() && activeTab.url != START_PAGE
            val isBookmarked = canBookmark && bookmarks.any { it.url == activeTab.url }

            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .background(colors.chrome)colors.chrome)
                    .statusBarsPadding()
                    .navigationBarsPadding()
                    .imePadding(),
            ) {
                Column(modifier = Modifier.fillMaxSize()) {
                    MobileToolbar(
                        colors = colors,
                        addressText = addressText,
                        isAddressFocused = isAddressFocused,
                        isIncognito = activeTab.isIncognito,
                        tabCount = visibleTabCount,
                        isLoading = activeTab.isLoading,
                        loadProgress = activeTab.loadProgress,
                        onAddressChange = { addressText = it },
                        onFocusChange = { focused ->
                            isAddressFocused = focused
                            if (!focused) {
                                addressText = displayUrl(activeTab.url)
                            }
                        },
                        onSubmit = {
                            val target = resolveTargetUrl(addressText) ?: return@MobileToolbar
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
                            sheetView = SheetView.MAIN
                            showMenuSheet = true
                        },
                    )

                    AndroidView(
                Column(modifier = Modifier.fillMaxSize()) {
                    MobileToolbar(
                        colors = colors,
                        addressText = addressText,
                        isAddressFocused = isAddressFocused,
                        isIncognito = activeTab.isIncognito,
                        tabCount = visibleTabCount,
                        isLoading = activeTab.isLoading,
                        loadProgress = activeTab.loadProgress,
                        onAddressChange = { addressText = it },
                        onFocusChange = { focused ->
                            isAddressFocused = focused
                            if (!focused) {
                                addressText = displayUrl(activeTab.url)
                            }
                        },
                        onSubmit = {
                            val target = resolveTargetUrl(addressText) ?: return@MobileToolbar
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
                            sheetView = SheetView.MAIN
                            showMenuSheet = true
                        },
                    )

                    AndroidView(
                        modifier = Modifier
                            .fillMaxWidth()
                            .weight(1f)
                            .background(colors.canvas),
                        factory = { context ->
                            GeckoView(context).also { view ->
                                geckoView = view
                                view.tag = activeTab.session
                                view.setSession(activeTab.session)
                            }
                        },
                        update = { view ->
                            if (view.tag !== activeTab.session) {
                                view.releaseSession()
                                view.tag = activeTab.session
                                view.setSession(activeTab.session)
                            }
                        },
                            .weight(1f)
                            .background(colors.canvas),
                        factory = { context ->
                            GeckoView(context).also { view ->
                                geckoView = view
                                view.tag = activeTab.session
                                view.setSession(activeTab.session)
                            }
                        },
                        update = { view ->
                            view.visibility = if (showTabsGrid) View.INVISIBLE else View.VISIBLE
                            if (view.tag !== activeTab.session) {
                                view.releaseSession()
                                view.tag = activeTab.session
                                view.setSession(activeTab.session)
                            }
                        },
                    )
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
                    onNewTab = { incognito ->
                        val created = createTab(incognito)
                        selectTab(created.id)
                        showTabsGrid = false
                    },
                    onDismiss = { showTabsGrid = false },
                )

                MenuBottomSheetOverlay(
                    visible = showMenuSheet,
                    colors = colors,
                    reducedMotion = reducedMotion,
                    sheetView = sheetView,
                    canGoBack = activeTab.canGoBack,
                    canGoForward = activeTab.canGoForward,
                    isLoading = activeTab.isLoading,
                    canBookmark = canBookmark,
                    isBookmarked = isBookmarked,
                    bookmarks = bookmarks,
                    history = history,
                    themeMode = themeMode,
                    onChangeView = { sheetView = it },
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
                    onNewIncognitoTab = {
                        val created = createTab(incognito = true)
                        selectTab(created.id)
                        showMenuSheet = false
                    },
                    onOpenUrl = { url ->
                        activeTab.session.loadUri(url)
                        showMenuSheet = false
                    },
                    onRemoveBookmark = { url ->
                        bookmarks.removeAll { it.url == url }
                    },
                    onClearHistory = { history.clear() },
                    onSetTheme = { themeMode = it },
                    onDismiss = { showMenuSheet = false },
                )
            }
        }
    }

    private fun createTab(incognito: Boolean): BrowserTab {
        val id = nextTabId++
        val settings = GeckoSessionSettings.Builder()
            .usePrivateMode(incognito)
            .build()
        val session = GeckoSession(settings)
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
                if (!tab.isIncognito && clean.isNotEmpty() && tab.url != START_PAGE) {
                    val idx = history.indexOfFirst { it.url == tab.url }
                    if (idx >= 0) {
                        history[idx] = history[idx].copy(title = clean)
                    }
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
                tab.url = resolved
                if (tab.id == activeTabId && !isAddressFocused) {
                    addressText = displayUrl(resolved)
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

    private fun selectTab(id: Long) {
        val target = tabs.firstOrNull { it.id == id } ?: return
        activeTabId = target.id
        if (!isAddressFocused) {
            addressText = displayUrl(target.url)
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
            if (sameMode == null) {
                tabsGridIncognito = next.isIncognito
            }
            selectTab(next.id)
        }

        if (geckoView?.tag === removed.session) {
            geckoView?.releaseSession()
            geckoView?.tag = null
        }
        removed.session.progressDelegate = null
        removed.session.contentDelegate = null
        removed.session.navigationDelegate = null
        removed.session.close()
    }

    private fun recordHistory(tab: BrowserTab, url: String) {
        if (tab.isIncognito || url.isBlank() || url == START_PAGE) return
        if (history.firstOrNull()?.url == url) return
        history.removeAll { it.url == url }
        history.add(0, SavedEntry(url = url, title = tab.title))
        if (history.size > 200) {
            history.removeAt(history.lastIndex)
        }
    }

    private fun toggleBookmark(tab: BrowserTab) {
        if (tab.url.isBlank() || tab.url == START_PAGE) return
        val existingIdx = bookmarks.indexOfFirst { it.url == tab.url }
        if (existingIdx >= 0) {
            bookmarks.removeAt(existingIdx)
        } else {
            bookmarks.add(0, SavedEntry(url = tab.url, title = tab.title))
        }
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
        super.onDestroy()
    }
}

private fun displayUrl(url: String): String {
    return if (url == START_PAGE) "" else url
}

private fun resolveTargetUrl(raw: String): String? {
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

    return if (looksLikeDomain) {
        "https://$input"
    } else {
        "https://duckduckgo.com/?q=${URLEncoder.encode(input, StandardCharsets.UTF_8.name())}"
    }
}
