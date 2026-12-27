use crate::config::ConfigState;
use crate::locales;
use crate::notch;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Manager, Wry};

pub struct TrayMenu {
    settings: MenuItem<Wry>,
    pause: MenuItem<Wry>,
    quit: MenuItem<Wry>,
}

pub fn setup(app: &App) -> tauri::Result<()> {
    let language = app.state::<ConfigState>().get().language;
    let settings = MenuItem::with_id(
        app,
        "settings",
        locales::text(language, "tray.settings"),
        true,
        None::<&str>,
    )?;
    let pause = MenuItem::with_id(
        app,
        "pause",
        locales::text(language, "tray.pause"),
        true,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(
        app,
        "quit",
        locales::text(language, "tray.quit"),
        true,
        None::<&str>,
    )?;
    let separator = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&settings, &pause, &separator, &quit])?;
    let mut builder = TrayIconBuilder::with_id("main")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip(locales::text(language, "app.name"))
        .on_menu_event(|app, event| match event.id().as_ref() {
            "settings" => show_settings(app),
            "pause" => notch::toggle_pause(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_settings(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    app.manage(TrayMenu {
        settings,
        pause,
        quit,
    });
    Ok(())
}

pub fn show_settings(app: &AppHandle) {
    let Some(window) = app.get_webview_window("settings") else {
        return;
    };
    let language = app.state::<ConfigState>().get().language;
    let _ = window.set_title(&locales::text(language, "settings.title"));
    let _ = window.show();
    let _ = window.unminimize();
    let _ = window.set_focus();
}

pub fn refresh(app: &AppHandle) {
    let Some(menu) = app.try_state::<TrayMenu>() else {
        return;
    };
    let config = app.state::<ConfigState>().get();
    let paused = notch::is_paused(app);
    let _ = menu
        .settings
        .set_text(locales::text(config.language, "tray.settings"));
    let pause_key = if paused { "tray.resume" } else { "tray.pause" };
    let _ = menu.pause.set_text(locales::text(config.language, pause_key));
    let _ = menu.quit.set_text(locales::text(config.language, "tray.quit"));
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_tooltip(Some(locales::text(config.language, "app.name")));
    }
}
