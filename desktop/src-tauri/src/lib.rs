pub mod adblock;
pub mod content_blocker;

use serde::Serialize;
use tauri::webview::{Color, PageLoadEvent, WebviewBuilder};
use tauri::window::WindowBuilder;
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Url, WebviewUrl, Window, WindowEvent,
};

const WINDOW_LABEL: &str = "main";
const UI_LABEL: &str = "ui";
const CONTENT_LABEL: &str = "content";
const TOOLBAR_HEIGHT: f64 = 48.0;
const BG_COLOR: Color = Color(0x10, 0x15, 0x1B, 0xFF);

#[derive(Clone, Serialize)]
struct NavState {
    url: String,
    loading: bool,
    can_go_back: bool,
    can_go_forward: bool,
}

fn resolve_target_url(raw: &str) -> Option<Url> {
    let input = raw.trim();
    if input.is_empty() {
        return None;
    }

    let lower = input.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return Url::parse(input).ok();
    }

    let looks_like_domain = !input.chars().any(char::is_whitespace)
        && input.contains('.')
        && !input.starts_with('.')
        && !input.ends_with('.');

    if looks_like_domain {
        Url::parse(&format!("https://{input}")).ok()
    } else {
        Url::parse_with_params("https://duckduckgo.com/", &[("q", input)]).ok()
    }
}

fn logical_bounds(window: &Window) -> (f64, f64, f64) {
    let scale = window.scale_factor().unwrap_or(1.0);
    let size = window.inner_size().unwrap_or_default();
    let width = (size.width as f64 / scale).max(1.0);
    let height = (size.height as f64 / scale).max(TOOLBAR_HEIGHT);
    let ui_height = TOOLBAR_HEIGHT.min(height);
    let content_height = (height - ui_height).max(0.0);
    (width, ui_height, content_height)
}

fn sync_layout(window: &Window) {
    let (width, ui_height, content_height) = logical_bounds(window);
    if let Some(ui) = window.get_webview(UI_LABEL) {
        let _ = ui.set_position(LogicalPosition::new(0.0, 0.0));
        let _ = ui.set_size(LogicalSize::new(width, ui_height));
    }
    if let Some(content) = window.get_webview(CONTENT_LABEL) {
        let _ = content.set_position(LogicalPosition::new(0.0, ui_height));
        let _ = content.set_size(LogicalSize::new(width, content_height));
    }
}

fn emit_nav_state(app: &AppHandle, url: String, loading: bool) {
    #[cfg(target_os = "linux")]
    if let Some(content) = app.get_webview(CONTENT_LABEL) {
        let app_handle = app.clone();
        let next_url = url.clone();
        let res = content.with_webview(move |platform| {
            use webkit2gtk::WebViewExt;
            let view = platform.inner();
            let state = NavState {
                url: next_url,
                loading,
                can_go_back: view.can_go_back(),
                can_go_forward: view.can_go_forward(),
            };
            let _ = app_handle.emit_to(UI_LABEL, "nav-state", state);
        });
        if res.is_ok() {
            return;
        }
    }

    let state = NavState {
        url,
        loading,
        can_go_back: false,
        can_go_forward: false,
    };
    let _ = app.emit_to(UI_LABEL, "nav-state", state);
}

#[tauri::command]
fn navigate(app: AppHandle, url: String) -> Result<(), String> {
    let target = resolve_target_url(&url).ok_or_else(|| "invalid url".to_string())?;
    if let Some(content) = app.get_webview(CONTENT_LABEL) {
        content.navigate(target).map_err(|e| e.to_string())?;
        return Ok(());
    }

    let window = app
        .get_window(WINDOW_LABEL)
        .ok_or_else(|| "window not found".to_string())?;
    let (width, ui_height, content_height) = logical_bounds(&window);

    let nav_app = app.clone();
    let load_app = app.clone();
    let content_builder = WebviewBuilder::new(CONTENT_LABEL, WebviewUrl::External(target.clone()))
        .background_color(BG_COLOR)
        .on_navigation(move |next_url| {
            let next = next_url.as_str();
            if adblock::should_block(next, next, "document", "GET") {
                eprintln!("adblock blocked: {next}");
                let current = nav_app
                    .get_webview(CONTENT_LABEL)
                    .and_then(|wv| wv.url().ok())
                    .map(|u| u.to_string())
                    .unwrap_or_default();
                emit_nav_state(&nav_app, current, false);
                return false;
            }
            emit_nav_state(&nav_app, next_url.to_string(), true);
            true
        })
        .on_page_load(move |_wv, payload| {
            let loading = matches!(payload.event(), PageLoadEvent::Started);
            emit_nav_state(&load_app, payload.url().to_string(), loading);
        });

    let content_webview = window
        .add_child(
            content_builder,
            LogicalPosition::new(0.0, ui_height),
            LogicalSize::new(width, content_height),
        )
        .map_err(|e| e.to_string())?;

    match (app.path().app_cache_dir(), adblock::content_blocking_json()) {
        (Ok(cache_dir), Ok(rules_json)) => {
            let filter_dir = cache_dir.join("content-filters");
            if let Err(err) = content_blocker::attach(&content_webview, &filter_dir, &rules_json) {
                eprintln!("adblock content blocker error: {err}");
            }
        }
        (Err(err), _) => eprintln!("adblock content blocker error: {err}"),
        (_, Err(err)) => eprintln!("adblock content blocker error: {err}"),
    }

    emit_nav_state(&app, target.to_string(), true);
    Ok(())
}

#[tauri::command]
fn go_back(app: AppHandle) -> Result<(), String> {
    let Some(content) = app.get_webview(CONTENT_LABEL) else {
        return Ok(());
    };
    #[cfg(target_os = "linux")]
    {
        content
            .with_webview(|platform| {
                use webkit2gtk::WebViewExt;
                platform.inner().go_back();
            })
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "linux"))]
    {
        content
            .eval("window.history.back()")
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn go_forward(app: AppHandle) -> Result<(), String> {
    let Some(content) = app.get_webview(CONTENT_LABEL) else {
        return Ok(());
    };
    #[cfg(target_os = "linux")]
    {
        content
            .with_webview(|platform| {
                use webkit2gtk::WebViewExt;
                platform.inner().go_forward();
            })
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "linux"))]
    {
        content
            .eval("window.history.forward()")
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn reload(app: AppHandle) -> Result<(), String> {
    let Some(content) = app.get_webview(CONTENT_LABEL) else {
        return Ok(());
    };
    content.reload().map_err(|e| e.to_string())
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let window = WindowBuilder::new(app, WINDOW_LABEL)
                .title("Mirlum")
                .inner_size(1200.0, 800.0)
                .min_inner_size(640.0, 420.0)
                .background_color(BG_COLOR)
                .build()?;

            let (width, ui_height, _) = logical_bounds(&window);
            let ui_builder =
                WebviewBuilder::new(UI_LABEL, WebviewUrl::App("index.html".into()))
                    .background_color(BG_COLOR);

            window.add_child(
                ui_builder,
                LogicalPosition::new(0.0, 0.0),
                LogicalSize::new(width, ui_height),
            )?;

            let win = window.clone();
            window.on_window_event(move |event| {
                if matches!(
                    event,
                    WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }
                ) {
                    sync_layout(&win);
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            navigate,
            go_back,
            go_forward,
            reload
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
