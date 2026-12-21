#[cfg(target_os = "linux")]
mod linux {
    use std::collections::HashSet;
    use std::ffi::{CStr, CString};
    use std::path::Path;
    use std::ptr;
    use std::sync::{Mutex, OnceLock};

    use glib::translate::ToGlibPtr;
    use tauri::Webview;
    use webkit2gtk::{UserContentManager, WebViewExt};

    static ATTACHED_IDS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

    struct SaveCtx {
        id: CString,
        size: usize,
        manager: UserContentManager,
        store: *mut webkit2gtk_sys::WebKitUserContentFilterStore,
    }

    unsafe extern "C" fn on_filter_saved(
        _source: *mut gobject_sys::GObject,
        result: *mut gio_sys::GAsyncResult,
        user_data: glib_sys::gpointer,
    ) {
        let ctx = Box::from_raw(user_data.cast::<SaveCtx>());
        let id_text = ctx.id.to_string_lossy();
        let mut error: *mut glib_sys::GError = ptr::null_mut();
        let filter = webkit2gtk_sys::webkit_user_content_filter_store_save_finish(
            ctx.store, result, &mut error,
        );
        if !filter.is_null() {
            let manager_ptr: *mut webkit2gtk_sys::WebKitUserContentManager =
                ctx.manager.to_glib_none().0;
            webkit2gtk_sys::webkit_user_content_manager_remove_filter_by_id(
                manager_ptr,
                ctx.id.as_ptr(),
            );
            webkit2gtk_sys::webkit_user_content_manager_add_filter(manager_ptr, filter);
            webkit2gtk_sys::webkit_user_content_filter_unref(filter);
            eprintln!(
                "adblock content blocker attached: {id_text} ({} bytes)",
                ctx.size
            );
        } else if !error.is_null() {
            let msg = if (*error).message.is_null() {
                "unknown error".to_string()
            } else {
                CStr::from_ptr((*error).message)
                    .to_string_lossy()
                    .into_owned()
            };
            glib_sys::g_error_free(error);
            eprintln!(
                "adblock content blocker error ({id_text}, {} bytes): {msg}",
                ctx.size
            );
        } else {
            eprintln!("adblock content blocker error ({id_text}): null filter");
        }
        gobject_sys::g_object_unref(ctx.store.cast());
    }

    pub fn attach_lists(
        webview: &Webview,
        storage_dir: &Path,
        lists: &[(String, Vec<String>)],
    ) -> Result<(), String> {
        std::fs::create_dir_all(storage_dir).map_err(|e| e.to_string())?;
        let dir_str = storage_dir
            .to_str()
            .ok_or_else(|| "invalid cache directory path".to_string())?;
        let dir_c = CString::new(dir_str).map_err(|e| e.to_string())?;

        let mut payloads = Vec::new();
        for (name, chunks) in lists {
            for (index, json) in chunks.iter().enumerate() {
                let id_str = format!("mirlum-{name}-{index}");
                let id_c = CString::new(id_str.as_str()).map_err(|e| e.to_string())?;
                payloads.push((id_str, id_c, json.as_bytes().to_vec()));
            }
        }

        webview
            .with_webview(move |platform| {
                let Some(manager) = platform.inner().user_content_manager() else {
                    eprintln!("adblock content blocker error: missing user content manager");
                    return;
                };
                let next_ids: HashSet<String> =
                    payloads.iter().map(|(id, _, _)| id.clone()).collect();
                let prev_ids = ATTACHED_IDS
                    .get_or_init(|| Mutex::new(HashSet::new()))
                    .lock()
                    .map(|mut guard| std::mem::replace(&mut *guard, next_ids.clone()))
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

                    let store =
                        webkit2gtk_sys::webkit_user_content_filter_store_new(dir_c.as_ptr());
                    for (_id_str, id_c, json_bytes) in payloads {
                        let size = json_bytes.len();
                        let bytes = glib_sys::g_bytes_new(json_bytes.as_ptr().cast(), size);
                        let ctx = Box::new(SaveCtx {
                            id: id_c.clone(),
                            size,
                            manager: manager.clone(),
                            store,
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
                    gobject_sys::g_object_unref(store.cast());
                }
            })
            .map_err(|e| e.to_string())
    }
}

#[cfg(target_os = "linux")]
pub use linux::attach_lists;

#[cfg(not(target_os = "linux"))]
pub fn attach_lists(
    _webview: &tauri::Webview,
    _storage_dir: &std::path::Path,
    _lists: &[(String, Vec<String>)],
) -> Result<(), String> {
    Ok(())
}
