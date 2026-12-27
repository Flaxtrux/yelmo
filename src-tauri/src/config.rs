use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};

pub const DEFAULT_HOVER_DELAY_MS: u32 = 300;
pub const MAX_HOVER_DELAY_MS: u32 = 2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Es,
}

fn default_hover_delay() -> u32 {
    DEFAULT_HOVER_DELAY_MS
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub language: Language,
    #[serde(default = "default_hover_delay")]
    pub hover_delay_ms: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            language: Language::En,
            hover_delay_ms: DEFAULT_HOVER_DELAY_MS,
        }
    }
}

pub struct ConfigState(Mutex<Config>);

impl ConfigState {
    pub fn new(config: Config) -> Self {
        Self(Mutex::new(config))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Config> {
        self.0.lock().unwrap_or_else(|error| error.into_inner())
    }

    pub fn get(&self) -> Config {
        self.lock().clone()
    }

    pub fn replace(&self, config: Config) {
        *self.lock() = config;
    }

    pub fn hover_delay_ms(&self) -> u32 {
        self.lock().hover_delay_ms.min(MAX_HOVER_DELAY_MS)
    }
}

fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .config_dir()
        .map_err(|error| error.to_string())?
        .join("Yelmo");
    Ok(dir.join("config.json"))
}

pub fn load(app: &AppHandle) -> Config {
    let Ok(path) = config_path(app) else {
        return Config::default();
    };
    let mut config: Config = fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    config.hover_delay_ms = config.hover_delay_ms.min(MAX_HOVER_DELAY_MS);
    config
}

fn save(app: &AppHandle, config: &Config) -> Result<(), String> {
    let path = config_path(app)?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    }
    let text = serde_json::to_string_pretty(config).map_err(|error| error.to_string())?;
    fs::write(path, format!("{text}\n")).map_err(|error| error.to_string())
}

fn emit_changed(app: &AppHandle, config: &Config) {
    let _ = app.emit("config-changed", config);
}

#[tauri::command]
pub fn get_config(state: State<ConfigState>) -> Config {
    state.get()
}

#[tauri::command]
pub fn set_language(app: AppHandle, state: State<ConfigState>, language: Language) -> Result<Config, String> {
    let mut next = state.get();
    next.language = language;
    save(&app, &next)?;
    state.replace(next.clone());
    crate::tray::refresh(&app);
    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.set_title(&crate::locales::text(language, "settings.title"));
    }
    emit_changed(&app, &next);
    Ok(next)
}

#[tauri::command]
pub fn set_hover_delay(app: AppHandle, state: State<ConfigState>, delay_ms: u32) -> Result<Config, String> {
    let mut next = state.get();
    next.hover_delay_ms = delay_ms.min(MAX_HOVER_DELAY_MS);
    save(&app, &next)?;
    state.replace(next.clone());
    emit_changed(&app, &next);
    Ok(next)
}
