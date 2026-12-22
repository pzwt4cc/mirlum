pub mod adblock;
pub mod content_blocker;
pub mod filter_lists;

use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::webview::{Color, PageLoadEvent, WebviewBuilder};
use tauri::window::WindowBuilder;
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Url, Webview, WebviewUrl, Window,
    WindowEvent,
};

const WINDOW_LABEL: &str = "main";
const UI_LABEL: &str = "ui";
const CONTENT_LABEL: &str = "content";
const TOOLBAR_HEIGHT: f64 = 48.0;
const BG_COLOR: Color = Color(0x10, 0x15, 0x1B, 0xFF);
const INITIAL_NAV_TIMEOUT: Duration = Duration::from_secs(8);
const MANIFEST_FILE: &str = "manifest.tsv";

#[derive(Default)]
struct InitialNavGate {
    pending_url: Option<Url>,
    released: bool,
}

impl InitialNavGate {
    fn queue_or_update(&mut self, url: Url) -> bool {
        if self.released {
            return false;
        }
        self.pending_url = Some(url);
        true
    }

    fn release(&mut self) -> Option<Url> {
        if self.released {
            return None;
        }
        self.released = true;
        self.pending_url.take()
    }
}

#[derive(Default)]
struct FilterInner {
    specs: Vec<content_blocker::FilterSpec>,
    pending_manifest: HashMap<String, filter_lists::ManifestEntry>,
    cache_scanned: bool,
    gate: InitialNavGate,
}

#[derive(Default)]
struct FilterState(Mutex<FilterInner>);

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

fn inject_cosmetic(webview: &Webview, url: &str) {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return;
    }
    let res = adblock::cosmetic_resources(url);
    if let Err(err) =
        content_blocker::apply_cosmetic(webview, res.css, res.selector_count, res.injected_script)
    {
        eprintln!("adblock cosmetic error: {err}");
    }
}

fn is_initial_nav_released(app: &AppHandle) -> bool {
    app.state::<FilterState>()
        .0
        .lock()
        .map(|guard| guard.gate.released)
        .unwrap_or(true)
}

fn release_initial_navigation(app: &AppHandle, reason: &str) {
    let pending = app
        .state::<FilterState>()
        .0
        .lock()
        .ok()
        .and_then(|mut guard| guard.gate.release());
    let Some(target) = pending else {
        return;
    };
    eprintln!("adblock initial navigation released ({reason}): {target}");
    if let Some(content) = app.get_webview(CONTENT_LABEL) {
        inject_cosmetic(&content, target.as_str());
        if let Err(err) = content.navigate(target) {
            eprintln!("adblock initial navigation error: {err}");
        }
    }
}

fn update_manifest_after_attach(
    filter_dir: &Path,
    saved_entries: &HashMap<String, filter_lists::ManifestEntry>,
    failed_lists: &[String],
) {
    if saved_entries.is_empty() && failed_lists.is_empty() {
        return;
    }
    let manifest_path = filter_dir.join(MANIFEST_FILE);
    let mut manifest = filter_lists::read_manifest(&manifest_path);
    let mut changed = false;

    for (name, entry) in saved_entries {
        if failed_lists.iter().any(|failed| failed == name) {
            continue;
        }
        if manifest.get(name) != Some(entry) {
            manifest.insert(name.clone(), entry.clone());
            changed = true;
        }
    }
    for name in failed_lists {
        if manifest.remove(name).is_some() {
            changed = true;
        }
    }

    if changed {
        if let Err(err) = filter_lists::write_manifest(&manifest_path, &manifest) {
            eprintln!("adblock manifest write error: {err}");
        }
    }
}

fn attach_specs(
    app: &AppHandle,
    webview: &Webview,
    filter_dir: &Path,
    specs: &[content_blocker::FilterSpec],
    saved_entries: HashMap<String, filter_lists::ManifestEntry>,
    release_on_done: bool,
) {
    let done_app = app.clone();
    let done_dir = filter_dir.to_path_buf();
    let on_done: Box<dyn FnOnce(Vec<String>) + Send> = Box::new(move |failed_lists| {
        update_manifest_after_attach(&done_dir, &saved_entries, &failed_lists);
        if release_on_done {
            release_initial_navigation(&done_app, "filters ready");
        }
    });
    if let Err(err) = content_blocker::attach_lists(webview, filter_dir, specs, Some(on_done)) {
        eprintln!("adblock content blocker error: {err}");
        if release_on_done {
            release_initial_navigation(app, "attach error");
        }
    }
}

fn default_filter_spec() -> Vec<content_blocker::FilterSpec> {
    adblock::compile_content_blocking_chunks(adblock::DEFAULT_FILTERS, adblock::MAX_RULES_PER_LIST)
        .map(|(chunks, _, _)| {
            vec![content_blocker::FilterSpec {
                name: "default".to_string(),
                chunk_count: chunks.len(),
                chunks: Some(chunks),
            }]
        })
        .unwrap_or_default()
}

fn apply_filter_lists(app: &AppHandle, filter_dir: &Path, lists: &[filter_lists::FilterList]) {
    if lists.is_empty() {
        return;
    }
    let combined = lists
        .iter()
        .map(|list| list.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    adblock::replace_engine(&combined);

    let manifest = filter_lists::read_manifest(&filter_dir.join(MANIFEST_FILE));
    let mut specs = Vec::new();
    let mut pending_manifest = HashMap::new();

    for list in lists {
        if let Some(stamp) = list.stamp {
            if let Some(entry) = manifest.get(&list.name) {
                if entry.stamp == stamp && entry.chunk_count > 0 {
                    eprintln!(
                        "adblock reusing cached {}: {} chunk(s)",
                        list.name, entry.chunk_count
                    );
                    specs.push(content_blocker::FilterSpec {
                        name: list.name.clone(),
                        chunk_count: entry.chunk_count,
                        chunks: None,
                    });
                    continue;
                }
            }
        }

        match adblock::compile_content_blocking_chunks(&list.content, adblock::MAX_RULES_PER_LIST) {
            Ok((chunks, total_rules, ignore_rules)) => {
                let total_bytes: usize = chunks.iter().map(String::len).sum();
                let chunk_count = chunks.len();
                eprintln!(
                    "adblock compiled {}: {total_rules} rules, {ignore_rules} ignore-previous-rules, {chunk_count} chunk(s) ({total_bytes} bytes)",
                    list.name
                );
                if let Some(stamp) = list.stamp {
                    pending_manifest.insert(
                        list.name.clone(),
                        filter_lists::ManifestEntry { chunk_count, stamp },
                    );
                }
                specs.push(content_blocker::FilterSpec {
                    name: list.name.clone(),
                    chunk_count,
                    chunks: Some(chunks),
                });
            }
            Err(err) => eprintln!("adblock compile error ({}): {err}", list.name),
        }
    }

    if specs.is_empty() {
        return;
    }

    let should_release = if let Ok(mut guard) = app.state::<FilterState>().0.lock() {
        guard.specs = specs.clone();
        guard.pending_manifest = pending_manifest.clone();
        guard.cache_scanned = true;
        !guard.gate.released && guard.gate.pending_url.is_some()
    } else {
        false
    };

    if let Some(content) = app.get_webview(CONTENT_LABEL) {
        attach_specs(
            app,
            &content,
            filter_dir,
            &specs,
            pending_manifest,
            should_release,
        );
        if !should_release {
            if let Ok(current_url) = content.url() {
                inject_cosmetic(&content, current_url.as_str());
            }
        }
    }
}

fn start_filter_sync(app: AppHandle) {
    std::thread::spawn(move || {
        let cache_root = match app.path().app_cache_dir() {
            Ok(dir) => dir,
            Err(err) => {
                eprintln!("adblock cache dir error: {err}");
                if let Ok(mut guard) = app.state::<FilterState>().0.lock() {
                    guard.cache_scanned = true;
                }
                release_initial_navigation(&app, "cache dir error");
                return;
            }
        };
        let lists_dir = cache_root.join("filter-lists");
        let filter_dir = cache_root.join("content-filters");

        let cached = filter_lists::read_cached(&lists_dir);
        if !cached.is_empty() {
            apply_filter_lists(&app, &filter_dir, &cached);
        } else {
            let defaults = default_filter_spec();
            let should_release = if let Ok(mut guard) = app.state::<FilterState>().0.lock() {
                guard.specs = defaults.clone();
                guard.pending_manifest.clear();
                guard.cache_scanned = true;
                !guard.gate.released && guard.gate.pending_url.is_some()
            } else {
                false
            };
            if let Some(content) = app.get_webview(CONTENT_LABEL) {
                attach_specs(
                    &app,
                    &content,
                    &filter_dir,
                    &defaults,
                    HashMap::new(),
                    should_release,
                );
            }
        }

        if filter_lists::needs_refresh(&lists_dir) {
            match filter_lists::refresh_cache(&lists_dir) {
                Ok(updated) => apply_filter_lists(&app, &filter_dir, &updated),
                Err(err) => eprintln!("adblock filter sync fallback: {err}"),
            }
        }
    });
}

fn spawn_initial_nav_timeout(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(INITIAL_NAV_TIMEOUT);
        release_initial_navigation(&app, "timeout");
    });
}

#[tauri::command]
fn navigate(app: AppHandle, url: String) -> Result<(), String> {
    let target = resolve_target_url(&url).ok_or_else(|| "invalid url".to_string())?;
    if let Some(content) = app.get_webview(CONTENT_LABEL) {
        let deferred = app
            .state::<FilterState>()
            .0
            .lock()
            .map(|mut guard| guard.gate.queue_or_update(target.clone()))
            .unwrap_or(false);
        if deferred {
            emit_nav_state(&app, target.to_string(), true);
            return Ok(());
        }
        content.navigate(target).map_err(|e| e.to_string())?;
        return Ok(());
    }

    let window = app
        .get_window(WINDOW_LABEL)
        .ok_or_else(|| "window not found".to_string())?;
    let (width, ui_height, content_height) = logical_bounds(&window);

    let blank = Url::parse("about:blank").map_err(|e| e.to_string())?;
    let nav_app = app.clone();
    let load_app = app.clone();
    let content_builder = WebviewBuilder::new(CONTENT_LABEL, WebviewUrl::External(blank))
        .background_color(BG_COLOR)
        .on_navigation(move |next_url| {
            let next = next_url.as_str();
            if next == "about:blank" && !is_initial_nav_released(&nav_app) {
                return true;
            }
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
            if let Some(content) = nav_app.get_webview(CONTENT_LABEL) {
                inject_cosmetic(&content, next);
            }
            emit_nav_state(&nav_app, next_url.to_string(), true);
            true
        })
        .on_page_load(move |_wv, payload| {
            let url_str = payload.url().to_string();
            if url_str == "about:blank" && !is_initial_nav_released(&load_app) {
                return;
            }
            let loading = matches!(payload.event(), PageLoadEvent::Started);
            emit_nav_state(&load_app, url_str, loading);
        });

    let content_webview = window
        .add_child(
            content_builder,
            LogicalPosition::new(0.0, ui_height),
            LogicalSize::new(width, content_height),
        )
        .map_err(|e| e.to_string())?;

    let (cache_scanned, specs, pending_manifest) = app
        .state::<FilterState>()
        .0
        .lock()
        .map(|mut guard| {
            guard.gate.queue_or_update(target.clone());
            (
                guard.cache_scanned,
                guard.specs.clone(),
                guard.pending_manifest.clone(),
            )
        })
        .unwrap_or((false, Vec::new(), HashMap::new()));

    emit_nav_state(&app, target.to_string(), true);
    spawn_initial_nav_timeout(app.clone());

    if cache_scanned {
        if let Ok(cache_dir) = app.path().app_cache_dir() {
            let filter_dir = cache_dir.join("content-filters");
            attach_specs(
                &app,
                &content_webview,
                &filter_dir,
                &specs,
                pending_manifest,
                true,
            );
        } else {
            release_initial_navigation(&app, "cache dir unavailable");
        }
    }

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
        .manage(FilterState::default())
        .setup(|app| {
            let window = WindowBuilder::new(app, WINDOW_LABEL)
                .title("Mirlum")
                .inner_size(1200.0, 800.0)
                .min_inner_size(640.0, 420.0)
                .background_color(BG_COLOR)
                .build()?;

            let (width, ui_height, _) = logical_bounds(&window);
            let ui_builder = WebviewBuilder::new(UI_LABEL, WebviewUrl::App("index.html".into()))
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

            start_filter_sync(app.handle().clone());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            navigate, go_back, go_forward, reload
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::InitialNavGate;
    use tauri::Url;

    #[test]
    fn defers_initial_navigation_until_released_once() {
        let mut gate = InitialNavGate::default();
        let first = Url::parse("https://first.example/").unwrap();
        let second = Url::parse("https://second.example/").unwrap();

        assert!(gate.queue_or_update(first));
        assert!(gate.queue_or_update(second.clone()));
        assert_eq!(gate.release(), Some(second));
        assert_eq!(gate.release(), None);
        assert!(!gate.queue_or_update(Url::parse("https://third.example/").unwrap()));
    }
}
