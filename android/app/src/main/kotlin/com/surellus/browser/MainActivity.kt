package com.surellus.browser

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import org.mozilla.geckoview.GeckoRuntime
import org.mozilla.geckoview.GeckoSession
import org.mozilla.geckoview.GeckoView
import java.net.URLEncoder
import java.nio.charset.StandardCharsets

private const val START_PAGE = "about:blank"
private const val BAR_BACKGROUND = 0xFF10151B.toInt()

class MainActivity : ComponentActivity() {
    private lateinit var session: GeckoSession
    private var geckoView: GeckoView? = null

    private var addressText by mutableStateOf("")
    private var currentUrl by mutableStateOf(START_PAGE)
    private var isAddressFocused by mutableStateOf(false)
    private var canGoBack by mutableStateOf(false)
    private var isLoading by mutableStateOf(false)
    private var loadProgress by mutableIntStateOf(0)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        enableEdgeToEdge(
            statusBarStyle = SystemBarStyle.dark(BAR_BACKGROUND),
            navigationBarStyle = SystemBarStyle.dark(BAR_BACKGROUND),
        )

        session = GeckoSession().apply {
            progressDelegate = object : GeckoSession.ProgressDelegate {
                override fun onPageStart(session: GeckoSession, url: String) {
                    isLoading = true
                    loadProgress = 0
                }

                override fun onPageStop(session: GeckoSession, success: Boolean) {
                    isLoading = false
                    loadProgress = 0
                }

                override fun onProgressChange(session: GeckoSession, progress: Int) {
                    loadProgress = progress.coerceIn(0, 100)
                }
            }

            navigationDelegate = object : GeckoSession.NavigationDelegate {
                override fun onLocationChange(
                    session: GeckoSession,
                    url: String?,
                    perms: List<GeckoSession.PermissionDelegate.ContentPermission>,
                    hasUserGesture: Boolean,
                ) {
                    val resolved = url.orEmpty()
                    currentUrl = resolved
                    if (!isAddressFocused) {
                        addressText = displayUrl(resolved)
                    }
                }

                override fun onCanGoBack(session: GeckoSession, canGoBack: Boolean) {
                    this@MainActivity.canGoBack = canGoBack
                }
            }
        }

        val runtime = GeckoRuntime.getDefault(this)
        session.open(runtime)
        session.loadUri(START_PAGE)

        setContent {
            val focusManager = LocalFocusManager.current
            val keyboardController = LocalSoftwareKeyboardController.current

            BackHandler(enabled = canGoBack) {
                session.goBack()
            }

            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .background(Color(BAR_BACKGROUND))
                    .statusBarsPadding()
                    .navigationBarsPadding()
                    .imePadding(),
            ) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 12.dp, vertical = 8.dp)
                        .background(Color(0xFF182029), RoundedCornerShape(8.dp))
                        .padding(horizontal = 12.dp, vertical = 10.dp),
                ) {
                    BasicTextField(
                        value = addressText,
                        onValueChange = { addressText = it },
                        modifier = Modifier
                            .fillMaxWidth()
                            .onFocusChanged { state ->
                                isAddressFocused = state.isFocused
                                if (!state.isFocused) {
                                    addressText = displayUrl(currentUrl)
                                }
                            },
                        singleLine = true,
                        textStyle = TextStyle(
                            color = Color(0xFFD6DEE6),
                            fontSize = 14.sp,
                        ),
                        cursorBrush = SolidColor(Color(0xFF7B93AA)),
                        keyboardOptions = KeyboardOptions(
                            keyboardType = KeyboardType.Uri,
                            imeAction = ImeAction.Go,
                        ),
                        keyboardActions = KeyboardActions(
                            onGo = {
                                val target = resolveTargetUrl(addressText) ?: return@KeyboardActions
                                session.loadUri(target)
                                focusManager.clearFocus()
                                keyboardController?.hide()
                            },
                        ),
                    )
                }

                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(2.dp),
                ) {
                    if (isLoading) {
                        Box(
                            modifier = Modifier
                                .fillMaxWidth(fraction = (loadProgress / 100f).coerceIn(0f, 1f))
                                .height(2.dp)
                                .background(Color(0xFF5D7894)),
                        )
                    }
                }

                AndroidView(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f),
                    factory = { context ->
                        GeckoView(context).also { view ->
                            geckoView = view
                            view.setSession(session)
                        }
                    },
                )
            }
        }
    }

    override fun onDestroy() {
        session.progressDelegate = null
        session.navigationDelegate = null
        geckoView?.releaseSession()
        geckoView = null
        session.close()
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
