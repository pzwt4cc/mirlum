#[cfg(target_os = "linux")]
mod linux {
    use std::ffi::{CStr, CString};
    use std::path::Path;
    use std::ptr;

    use glib::translate::ToGlibPtr;
    use tauri::Webview;
    use webkit2gtk::{UserContentManager, WebViewExt};

    const FILTER_ID: &str = "mirlum-default";

    struct SaveCtx {
        manager: UserContentManager,
        store: *mut webkit2gtk_sys::WebKitUserContentFilterStore,
    }

    unsafe extern "C" fn on_filter_saved(
        _source: *mut gobject_sys::GObject,
        result: *mut gio_sys::GAsyncResult,
        user_data: glib_sys::gpointer,
    ) {
        let ctx = Box::from_raw(user_data.cast::<SaveCtx>());
        let mut error: *mut glib_sys::GError = ptr::null_mut();
        let filter =
            webkit2gtk_sys::webkit_user_content_filter_store_save_finish(ctx.store, result, &mut error);
        if !filter.is_null() {
            let manager_ptr: *mut webkit2gtk_sys::WebKitUserContentManager =
                ctx.manager.to_glib_none().0;
            webkit2gtk_sys::webkit_user_content_manager_add_filter(manager_ptr, filter);
            webkit2gtk_sys::webkit_user_content_filter_unref(filter);
            eprintln!("adblock content blocker attached");
        } else if !error.is_null() {
            let msg = if (*error).message.is_null() {
                "unknown error".to_string()
            } else {
                CStr::from_ptr((*error).message)
                    .to_string_lossy()
                    .into_owned()
            };
            glib_sys::g_error_free(error);
            eprintln!("adblock content blocker error: {msg}");
        } else {
            eprintln!("adblock content blocker error: null filter");
        }
        gobject_sys::g_object_unref(ctx.store.cast());
    }

    pub fn attach(webview: &Webview, storage_dir: &Path, rules_json: &str) -> Result<(), String> {
        std::fs::create_dir_all(storage_dir).map_err(|e| e.to_string())?;
        let dir_str = storage_dir
            .to_str()
            .ok_or_else(|| "invalid cache directory path".to_string())?;
        let dir_c = CString::new(dir_str).map_err(|e| e.to_string())?;
        let id_c = CString::new(FILTER_ID).map_err(|e| e.to_string())?;
        let json_bytes = rules_json.as_bytes().to_vec();

        webview
            .with_webview(move |platform| {
                let Some(manager) = platform.inner().user_content_manager() else {
                    eprintln!("adblock content blocker error: missing user content manager");
                    return;
                };
                unsafe {
                    let store = webkit2gtk_sys::webkit_user_content_filter_store_new(dir_c.as_ptr());
                    let bytes = glib_sys::g_bytes_new(json_bytes.as_ptr().cast(), json_bytes.len());
                    let ctx = Box::new(SaveCtx { manager, store });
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
            })
            .map_err(|e| e.to_string())
    }
}

#[cfg(target_os = "linux")]
pub use linux::attach;

#[cfg(not(target_os = "linux"))]
pub fn attach(
    _webview: &tauri::Webview,
    _storage_dir: &std::path::Path,
    _rules_json: &str,
) -> Result<(), String> {
    Ok(())
}
