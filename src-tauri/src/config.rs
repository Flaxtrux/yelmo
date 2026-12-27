use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::Manager;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Es,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub language: Language,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            language: Language::En,
        }
    }
}

fn config_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .config_dir()
        .map_err(|error| error.to_string())?
        .join("Yelmo");
    Ok(dir.join("config.json"))
}

fn load(app: &tauri::AppHandle) -> Config {
    let Ok(path) = config_path(app) else {
        return Config::default();
    };
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save(app: &tauri::AppHandle, config: &Config) -> Result<(), String> {
    let path = config_path(app)?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    }
    let text = serde_json::to_string_pretty(config).map_err(|error| error.to_string())?;
    fs::write(path, format!("{text}\n")).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_config(app: tauri::AppHandle) -> Config {
    load(&app)
}

#[tauri::command]
pub fn set_language(app: tauri::AppHandle, language: Language) -> Result<Config, String> {
    let config = Config { language };
    save(&app, &config)?;
    Ok(config)
}
