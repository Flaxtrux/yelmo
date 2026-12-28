#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agents;
mod config;
mod controls;
mod locales;
mod music;
mod notch;
mod platform;
mod theme;
mod tray;

use agents::{agent_states, list_agents};
use config::{
    ConfigState, get_config, set_agent_enabled, set_agents_enabled, set_hover_delay,
    set_language, set_module_enabled, set_module_order, set_theme,
};
use controls::{
    get_quick_controls, mixer_sessions, set_app_muted, set_app_volume, set_master_muted,
    set_master_volume, set_monitor_brightness, toggle_focus_session,
};
use music::{music_control, music_state};
use notch::{NotchState, notch_hover, notch_resize, place_initial};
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
            agents::start_monitor(app.handle());
            {
                let state = app.state::<ConfigState>();
                let config = state.get();
                crate::agents::sync(app.handle(), &config.agents);
                music::start(app.handle(), config.modules.is_enabled("music"));
            }
            app.manage(NotchState::default());
            for window_config in app.config().app.windows.iter() {
                tauri::WebviewWindowBuilder::from_config(app.handle(), window_config)?.build()?;
            }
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
            set_agent_enabled,
            set_agents_enabled,
            set_module_enabled,
            set_module_order,
            list_themes,
            theme_asset,
            list_agents,
            agent_states,
            notch_hover,
            notch_resize,
            music_state,
            music_control,
            get_quick_controls,
            set_master_volume,
            set_master_muted,
            set_monitor_brightness,
            toggle_focus_session,
            mixer_sessions,
            set_app_volume,
            set_app_muted
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar Yelmo");
}
