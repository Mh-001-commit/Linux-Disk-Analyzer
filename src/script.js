// Loaded by the start page (index.html).
// `window.__TAURI__` exists because `build.withGlobalTauri` is true in tauri.conf.json.
const invoke = window.__TAURI__.invoke;

// Calls the scan command without a path. The result is not used.
invoke("my_custom_command");
