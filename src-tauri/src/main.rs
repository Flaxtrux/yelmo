#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod locales;
mod notch;
mod platform;
mod tray;

use config::{Config, ConfigState, get_config, set_hover_delay, set_language};
use notch::{NotchState, notch_hover, place_initial};
use tauri::{Emitter, Manager, WindowEvent};

fn main() {
    tauri::Builder::default()
        .manage(ConfigState::new(Config::default()))
        .setup(|app| {
            let handle = app.handle();
            let loaded = config::load(handle);
            app.state::<ConfigState>().replace(loaded.clone());
            let _ = app.emit("config-changed", &loaded);
            app.manage(NotchState::default());
            if let Some(window) = app.get_webview_window("main") {
                if let Err(error) = place_initial(&window) {
                    eprintln!("No se pudo colocar el notch: {error}");
                }
                if let Err(error) = platform::show_notch(&window) {
                    eprintln!("No se pudo mostrar el notch: {error}");
                }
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
