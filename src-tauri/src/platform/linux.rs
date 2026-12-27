use tauri::WebviewWindow;

pub fn show_notch(window: &WebviewWindow) -> Result<(), String> {
    window.show().map_err(|error| error.to_string())
}
