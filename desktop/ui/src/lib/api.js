export function invoke(cmd, args = {}) {
  const core = window.__TAURI__?.core;
  if (!core?.invoke) {
    return Promise.reject(new Error("Tauri API unavailable"));
  }
  return core.invoke(cmd, args);
}

export function listen(event, handler) {
  const ev = window.__TAURI__?.event;
  if (!ev?.listen) {
    return Promise.resolve(() => {});
  }
  return ev.listen(event, handler);
}
