use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};

pub const DEFAULT_HOVER_DELAY_MS: u32 = 300;
pub const MAX_HOVER_DELAY_MS: u32 = 2000;
pub const DEFAULT_THEME: &str = "caballero";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Es,
}

fn default_hover_delay() -> u32 {
    DEFAULT_HOVER_DELAY_MS
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentsConfig {
    pub enabled: bool,
    pub open_code: bool,
    pub claude_code: bool,
    pub codex: bool,
}

impl Default for AgentsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            open_code: false,
            claude_code: false,
            codex: false,
        }
    }
}

impl AgentsConfig {
    pub fn is_enabled(&self, agent: &str) -> bool {
        if !self.enabled {
            return false;
        }
        match agent {
            "opencode" => self.open_code,
            "claude-code" => self.claude_code,
            "codex" => self.codex,
            _ => false,
        }
    }

    pub fn set(&mut self, agent: &str, enabled: bool) {
        match agent {
            "opencode" => self.open_code = enabled,
            "claude-code" => self.claude_code = enabled,
            "codex" => self.codex = enabled,
            _ => {}
        }
    }
}

fn default_theme() -> String {
    DEFAULT_THEME.to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub language: Language,
    #[serde(default = "default_hover_delay")]
    pub hover_delay_ms: u32,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub agents: AgentsConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            language: Language::En,
            hover_delay_ms: DEFAULT_HOVER_DELAY_MS,
            theme: default_theme(),
            agents: AgentsConfig::default(),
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

    fn replace(&self, config: Config) {
        *self.lock() = config;
    }

    pub fn hover_delay_ms(&self) -> u32 {
        self.lock().hover_delay_ms.min(MAX_HOVER_DELAY_MS)
    }

    pub fn replace_theme(&self, theme: String) {
        self.lock().theme = theme;
    }
}

pub fn app_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(not(target_os = "windows"))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")));
    base.map(|dir| dir.join("Yelmo"))
}

fn config_path() -> Option<PathBuf> {
    app_dir().map(|dir| dir.join("config.json"))
}

pub fn load() -> Config {
    let Some(path) = config_path() else {
        return Config::default();
    };
    let mut config: Config = fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    config.hover_delay_ms = config.hover_delay_ms.min(MAX_HOVER_DELAY_MS);
    config
}

fn save(config: &Config) -> Result<(), String> {
    let path = config_path().ok_or_else(|| "no hay carpeta de configuración".to_string())?;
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
    save(&next)?;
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
    save(&next)?;
    state.replace(next.clone());
    emit_changed(&app, &next);
    Ok(next)
}

#[tauri::command]
pub fn set_theme(
    app: AppHandle,
    state: State<ConfigState>,
    themes: State<crate::theme::ThemeRegistry>,
    theme: String,
) -> Result<Config, String> {
    if !themes.contains(&theme) {
        return Err(format!("tema desconocido: {theme}"));
    }
    let mut next = state.get();
    next.theme = theme;
    save(&next)?;
    state.replace(next.clone());
    emit_changed(&app, &next);
    Ok(next)
}

#[tauri::command]
pub fn set_agents_enabled(
    app: AppHandle,
    state: State<ConfigState>,
    enabled: bool,
) -> Result<Config, String> {
    let mut next = state.get();
    next.agents.enabled = enabled;
    save(&next)?;
    state.replace(next.clone());
    crate::agents::sync(&app, &next.agents);
    emit_changed(&app, &next);
    Ok(next)
}

#[tauri::command]
pub fn set_agent_enabled(
    app: AppHandle,
    state: State<ConfigState>,
    agent: String,
    enabled: bool,
) -> Result<Config, String> {
    let mut next = state.get();
    if !crate::agents::is_known_agent(&agent) {
        return Err(format!("agente desconocido: {agent}"));
    }
    next.agents.set(&agent, enabled);
    save(&next)?;
    state.replace(next.clone());
    crate::agents::sync(&app, &next.agents);
    emit_changed(&app, &next);
    Ok(next)
}
