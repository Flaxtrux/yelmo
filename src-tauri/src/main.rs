mod config;

use config::{get_config, set_language};
use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                if let Ok(Some(monitor)) = window.current_monitor() {
                    if let Ok(size) = window.outer_size() {
                        let x = monitor.position().x
                            + monitor.size().width.saturating_sub(size.width) as i32 / 2;
                        let _ = window.set_position(tauri::PhysicalPosition::new(
                            x,
                            monitor.position().y,
                        ));
                    }
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![get_config, set_language])
        .run(tauri::generate_context!())
        .expect("error al iniciar Yelmo");
}
