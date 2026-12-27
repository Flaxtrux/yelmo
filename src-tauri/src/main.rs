#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod locales;
mod notch;
mod platform;
mod tray;

use config::{ConfigState, get_config, set_hover_delay, set_language};
use notch::{NotchState, notch_hover, place_initial};
use tauri::{Manager, WindowEvent};

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle();
            app.manage(ConfigState::new(config::load(handle)));
            app.manage(NotchState::default());
            if let Some(window) = app.get_webview_window("main") {
                if let Err(error) = place_initial(&window) {
                    eprintln!("No se pudo colocar el notch: {error}");
                }
                if let Err(error) = platform::prepare_notch(&window) {
                    eprintln!("No se pudo preparar el notch: {error}");
                }
                let _ = window.show();
            }
            tray::setup(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "settings" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            set_language,
            set_hover_delay,
            notch_hover
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar Yelmo");
}
