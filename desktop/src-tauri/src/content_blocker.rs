#[derive(Clone)]
pub struct FilterSpec {
    pub name: String,
    pub chunk_count: usize,
    pub chunks: Option<Vec<String>>,
}

#[cfg(target_os = "linux")]
mod linux {
    use std::collections::{HashMap, HashSet};
    use std::ffi::{CStr, CString};
    use std::path::Path;
    use std::ptr;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex, OnceLock};

    use glib::translate::ToGlibPtr;
    use tauri::Webview;
    use webkit2gtk::{
        UserContentInjectedFrames, UserContentManager, UserContentManagerExt, UserScript,
        UserScriptInjectionTime, UserStyleLevel, UserStyleSheet, WebViewExt,
    };

    use super::FilterSpec;

    static ATTACHED_IDS: OnceLock<Mutex<HashMap<String, HashSet<String>>>> = OnceLock::new();

    pub fn remove_webview(label: &str) {
        if let Some(map) = ATTACHED_IDS.get() {
            if let Ok(mut guard) = map.lock() {
                guard.remove(label);
            }
        }
    }

    struct Completion {
        remaining: AtomicUsize,
        failed_lists: Mutex<Vec<String>>,
        on_done: Mutex<Option<Box<dyn FnOnce(Vec<String>) + Send>>>,
    }

    impl Completion {
        fn new(total: usize, on_done: Option<Box<dyn FnOnce(Vec<String>) + Send>>) -> Arc<Self> {
            Arc::new(Self {
                remaining: AtomicUsize::new(total),
                failed_lists: Mutex::new(Vec::new()),
                on_done: Mutex::new(on_done),
            })
        }

        fn mark_failed(&self, list_name: &str) {
            if let Ok(mut guard) = self.failed_lists.lock() {
                if !guard.iter().any(|item| item == list_name) {
                    guard.push(list_name.to_string());
                }
            }
        }

        fn finish_one(&self) {
            if self.remaining.fetch_sub(1, Ordering::AcqRel) == 1 {
                let failed = self
                    .failed_lists
                    .lock()
                    .map(|mut guard| std::mem::take(&mut *guard))
                    .unwrap_or_default();
                let callback = self.on_done.lock().ok().and_then(|mut guard| guard.take());
                if let Some(cb) = callback {
                    cb(failed);
                }
            }
        }
    }

    struct FilterCtx {
        id: CString,
        list_name: String,
        size: usize,
        manager: UserContentManager,
        store: *mut webkit2gtk_sys::WebKitUserContentFilterStore,
        completion: Arc<Completion>,
    }

    enum PayloadData {
        Load,
        Save(Vec<u8>),
    }

    struct Payload {
        id_str: String,
        id_c: CString,
        list_name: String,
        data: PayloadData,
    }

    unsafe fn finish_filter(
        ctx: Box<FilterCtx>,
        filter: *mut webkit2gtk_sys::WebKitUserContentFilter,
        error: *mut glib_sys::GError,
        op: &str,
    ) {
        let id_text = ctx.id.to_string_lossy();
        if !filter.is_null() {
            let manager_ptr: *mut webkit2gtk_sys::WebKitUserContentManager =
                ctx.manager.to_glib_none().0;
            webkit2gtk_sys::webkit_user_content_manager_remove_filter_by_id(
                manager_ptr,
                ctx.id.as_ptr(),
            );
            webkit2gtk_sys::webkit_user_content_manager_add_filter(manager_ptr, filter);
            webkit2gtk_sys::webkit_user_content_filter_unref(filter);
            if ctx.size > 0 {
                eprintln!(
                    "adblock content blocker {op}: {id_text} ({} bytes)",
                    ctx.size
                );
            } else {
                eprintln!("adblock content blocker {op}: {id_text}");
            }
        } else if !error.is_null() {
            let msg = if (*error).message.is_null() {
                "unknown error".to_string()
            } else {
                CStr::from_ptr((*error).message)
                    .to_string_lossy()
                    .into_owned()
            };
            glib_sys::g_error_free(error);
            ctx.completion.mark_failed(&ctx.list_name);
            eprintln!("adblock content blocker {op} error ({id_text}): {msg}");
        } else {
            ctx.completion.mark_failed(&ctx.list_name);
            eprintln!("adblock content blocker {op} error ({id_text}): null filter");
        }
        gobject_sys::g_object_unref(ctx.store.cast());
        ctx.completion.finish_one();
    }

    unsafe extern "C" fn on_filter_saved(
        _source: *mut gobject_sys::GObject,
        result: *mut gio_sys::GAsyncResult,
        user_data: glib_sys::gpointer,
    ) {
        let ctx = Box::from_raw(user_data.cast::<FilterCtx>());
        let mut error: *mut glib_sys::GError = ptr::null_mut();
        let filter = webkit2gtk_sys::webkit_user_content_filter_store_save_finish(
            ctx.store, result, &mut error,
        );
        finish_filter(ctx, filter, error, "saved");
    }

    unsafe extern "C" fn on_filter_loaded(
        _source: *mut gobject_sys::GObject,
        result: *mut gio_sys::GAsyncResult,
        user_data: glib_sys::gpointer,
    ) {
        let ctx = Box::from_raw(user_data.cast::<FilterCtx>());
        let mut error: *mut glib_sys::GError = ptr::null_mut();
        let filter = webkit2gtk_sys::webkit_user_content_filter_store_load_finish(
            ctx.store, result, &mut error,
        );
        finish_filter(ctx, filter, error, "loaded");
    }

    pub fn attach_lists(
        webview: &Webview,
        storage_dir: &Path,
        specs: &[FilterSpec],
        on_done: Option<Box<dyn FnOnce(Vec<String>) + Send>>,
    ) -> Result<(), String> {
        std::fs::create_dir_all(storage_dir).map_err(|e| e.to_string())?;
        let dir_str = storage_dir
            .to_str()
            .ok_or_else(|| "invalid cache directory path".to_string())?;
        let dir_c = CString::new(dir_str).map_err(|e| e.to_string())?;
        let label = webview.label().to_string();

        let mut payloads = Vec::new();
        for spec in specs {
            if let Some(chunks) = &spec.chunks {
                for (index, json) in chunks.iter().enumerate() {
                    let id_str = format!("mirlum-{}-{index}", spec.name);
                    let id_c = CString::new(id_str.as_str()).map_err(|e| e.to_string())?;
                    payloads.push(Payload {
                        id_str,
                        id_c,
                        list_name: spec.name.clone(),
                        data: PayloadData::Save(json.as_bytes().to_vec()),
                    });
                }
            } else {
                for index in 0..spec.chunk_count {
                    let id_str = format!("mirlum-{}-{index}", spec.name);
                    let id_c = CString::new(id_str.as_str()).map_err(|e| e.to_string())?;
                    payloads.push(Payload {
                        id_str,
                        id_c,
                        list_name: spec.name.clone(),
                        data: PayloadData::Load,
                    });
                }
            }
        }

        let completion = Completion::new(payloads.len(), on_done);

        webview
            .with_webview(move |platform| {
                let Some(manager) = platform.inner().user_content_manager() else {
                    eprintln!("adblock content blocker error: missing user content manager");
                    let callback = completion
                        .on_done
                        .lock()
                        .ok()
                        .and_then(|mut guard| guard.take());
                    if let Some(cb) = callback {
                        cb(Vec::new());
                    }
                    return;
                };
                let next_ids: HashSet<String> =
                    payloads.iter().map(|item| item.id_str.clone()).collect();
                let prev_ids = ATTACHED_IDS
                    .get_or_init(|| Mutex::new(HashMap::new()))
                    .lock()
                    .map(|mut guard| guard.insert(label, next_ids.clone()).unwrap_or_default())
                    .unwrap_or_default();
                unsafe {
                    let manager_ptr: *mut webkit2gtk_sys::WebKitUserContentManager =
                        manager.to_glib_none().0;
                    for stale_name in prev_ids.difference(&next_ids) {
                        if let Ok(stale_id) = CString::new(stale_name.as_str()) {
                            webkit2gtk_sys::webkit_user_content_manager_remove_filter_by_id(
                                manager_ptr,
                                stale_id.as_ptr(),
                            );
                            eprintln!("adblock content blocker removed stale: {stale_name}");
                        }
                    }

                    if payloads.is_empty() {
                        let callback = completion
                            .on_done
                            .lock()
                            .ok()
                            .and_then(|mut guard| guard.take());
                        if let Some(cb) = callback {
                            cb(Vec::new());
                        }
                        return;
                    }

                    let store =
                        webkit2gtk_sys::webkit_user_content_filter_store_new(dir_c.as_ptr());
                    for payload in payloads {
                        let id_c = payload.id_c;
                        match payload.data {
                            PayloadData::Save(json_bytes) => {
                                let size = json_bytes.len();
                                let bytes = glib_sys::g_bytes_new(json_bytes.as_ptr().cast(), size);
                                let ctx = Box::new(FilterCtx {
                                    id: id_c.clone(),
                                    list_name: payload.list_name,
                                    size,
                                    manager: manager.clone(),
                                    store,
                                    completion: Arc::clone(&completion),
                                });
                                gobject_sys::g_object_ref(store.cast());
                                webkit2gtk_sys::webkit_user_content_filter_store_save(
                                    store,
                                    id_c.as_ptr(),
                                    bytes,
                                    ptr::null_mut(),
                                    Some(on_filter_saved),
                                    Box::into_raw(ctx).cast(),
                                );
                                glib_sys::g_bytes_unref(bytes);
                            }
                            PayloadData::Load => {
                                let ctx = Box::new(FilterCtx {
                                    id: id_c.clone(),
                                    list_name: payload.list_name,
                                    size: 0,
                                    manager: manager.clone(),
                                    store,
                                    completion: Arc::clone(&completion),
                                });
                                gobject_sys::g_object_ref(store.cast());
                                webkit2gtk_sys::webkit_user_content_filter_store_load(
                                    store,
                                    id_c.as_ptr(),
                                    ptr::null_mut(),
                                    Some(on_filter_loaded),
                                    Box::into_raw(ctx).cast(),
                                );
                            }
                        }
                    }
                    gobject_sys::g_object_unref(store.cast());
                }
            })
            .map_err(|e| e.to_string())
    }

    pub fn apply_cosmetic(
        webview: &Webview,
        css: String,
        selector_count: usize,
        script: String,
    ) -> Result<(), String> {
        webview
            .with_webview(move |platform| {
                let Some(manager) = platform.inner().user_content_manager() else {
                    eprintln!("adblock cosmetic error: missing user content manager");
                    return;
                };
                manager.remove_all_style_sheets();
                manager.remove_all_scripts();

                let has_css = !css.is_empty();
                if has_css {
                    let sheet = UserStyleSheet::new(
                        &css,
                        UserContentInjectedFrames::AllFrames,
                        UserStyleLevel::User,
                        &[],
                        &[],
                    );
                    manager.add_style_sheet(&sheet);
                }

                let has_script = !script.is_empty();
                if has_script {
                    let user_script = UserScript::new(
                        &script,
                        UserContentInjectedFrames::AllFrames,
                        UserScriptInjectionTime::Start,
                        &[],
                        &[],
                    );
                    manager.add_script(&user_script);
                }

                if has_css || has_script {
                    eprintln!(
                        "adblock cosmetic applied: {selector_count} selector(s), script={has_script}"
                    );
                }
            })
            .map_err(|e| e.to_string())
    }
}

#[cfg(target_os = "linux")]
pub use linux::{apply_cosmetic, attach_lists, remove_webview};

#[cfg(not(target_os = "linux"))]
pub fn remove_webview(_label: &str) {}

#[cfg(not(target_os = "linux"))]
pub fn attach_lists(
    _webview: &tauri::Webview,
    _storage_dir: &std::path::Path,
    _specs: &[FilterSpec],
    on_done: Option<Box<dyn FnOnce(Vec<String>) + Send>>,
) -> Result<(), String> {
    if let Some(cb) = on_done {
        cb(Vec::new());
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
pub fn apply_cosmetic(
    _webview: &tauri::Webview,
    _css: String,
    _selector_count: usize,
    _script: String,
) -> Result<(), String> {
    Ok(())
}
