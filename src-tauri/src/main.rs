#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod locales;
mod notch;
mod platform;
mod theme;
mod tray;

use config::{ConfigState, get_config, set_hover_delay, set_language, set_theme};
use notch::{NotchState, notch_hover, place_initial};
use tauri::{Manager, WindowEvent};
use theme::{ThemeRegistry, list_themes, theme_asset};

fn main() {
    let config = config::load();
    tauri::Builder::default()
        .manage(ConfigState::new(config))
        .setup(|app| {
            let themes = ThemeRegistry::discover(app.handle());
            {
                let state = app.state::<ConfigState>();
                if !themes.contains(&state.get().theme) {
                    if let Some(id) = themes.fallback_id() {
                        state.replace_theme(id.to_string());
                    }
                }
            }
            app.manage(themes);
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
            set_theme,
            list_themes,
            theme_asset,
            notch_hover
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar Yelmo");
}
