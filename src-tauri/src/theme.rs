use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use tauri::{AppHandle, Manager, State};

const FRAME: [u32; 2] = [32, 32];
const ICON_SIZE: (u32, u32) = (24, 24);
const MAX_PALETTE: usize = 16;
const MIN_FPS: u32 = 6;
const MAX_FPS: u32 = 12;
const REQUIRED_PALETTE: [&str; 3] = ["ink", "light", "accent"];

fn default_notch() -> String {
    "interfaz/notch.png".to_string()
}

fn default_panel() -> String {
    "interfaz/panel.png".to_string()
}

fn default_button() -> String {
    "interfaz/boton.png".to_string()
}

fn default_button_pressed() -> String {
    "interfaz/boton-pulsado.png".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Interface {
    #[serde(default = "default_notch")]
    pub notch: String,
    #[serde(default = "default_panel")]
    pub panel: String,
    #[serde(default = "default_button")]
    pub button: String,
    #[serde(default = "default_button_pressed")]
    pub button_pressed: String,
}

impl Default for Interface {
    fn default() -> Self {
        Self {
            notch: default_notch(),
            panel: default_panel(),
            button: default_button(),
            button_pressed: default_button_pressed(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FontFiles {
    #[serde(default)]
    pub regular: Option<String>,
    #[serde(default)]
    pub bold: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Animation {
    pub file: String,
    pub frames: u32,
    pub fps: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Theme {
    pub id: String,
    pub name: BTreeMap<String, String>,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub license: String,
    pub frame: [u32; 2],
    pub palette: BTreeMap<String, String>,
    #[serde(default)]
    pub interface: Interface,
    #[serde(default)]
    pub font: Option<FontFiles>,
    pub animations: BTreeMap<String, Animation>,
    #[serde(default)]
    pub wallpaper: BTreeMap<String, String>,
}

struct DiscoveredTheme {
    manifest: Theme,
    dir: PathBuf,
}

pub struct ThemeRegistry {
    themes: Vec<DiscoveredTheme>,
}

impl ThemeRegistry {
    pub fn discover(app: &AppHandle) -> Self {
        let mut roots = Vec::new();
        if let Ok(resources) = app.path().resource_dir() {
            roots.push(resources.join("themes"));
        }
        if let Some(dir) = crate::config::app_dir() {
            roots.push(dir.join("themes"));
        }

        let mut found: BTreeMap<String, DiscoveredTheme> = BTreeMap::new();
        for root in roots {
            let Ok(entries) = fs::read_dir(&root) else {
                continue;
            };
            let mut dirs: Vec<PathBuf> = entries
                .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                .filter(|path| path.is_dir())
                .collect();
            dirs.sort();
            for dir in dirs {
                match load_theme(&dir) {
                    Ok(manifest) => {
                        found.insert(
                            manifest.id.clone(),
                            DiscoveredTheme {
                                manifest,
                                dir,
                            },
                        );
                    }
                    Err(error) => {
                        eprintln!("Tema ignorado en {}: {error}", dir.display());
                    }
                }
            }
        }

        Self {
            themes: found.into_values().collect(),
        }
    }

    pub fn contains(&self, id: &str) -> bool {
        self.themes.iter().any(|theme| theme.manifest.id == id)
    }

    pub fn fallback_id(&self) -> Option<&str> {
        if self.contains(crate::config::DEFAULT_THEME) {
            Some(crate::config::DEFAULT_THEME)
        } else {
            self.themes
                .first()
                .map(|theme| theme.manifest.id.as_str())
        }
    }

    pub fn manifests(&self) -> Vec<Theme> {
        self.themes
            .iter()
            .map(|theme| theme.manifest.clone())
            .collect()
    }

    fn get(&self, id: &str) -> Option<&DiscoveredTheme> {
        self.themes.iter().find(|theme| theme.manifest.id == id)
    }
}

fn load_theme(dir: &Path) -> Result<Theme, String> {
    let text = fs::read_to_string(dir.join("theme.json"))
        .map_err(|error| format!("no se pudo leer theme.json: {error}"))?;
    let theme: Theme =
        serde_json::from_str(&text).map_err(|error| format!("theme.json no válido: {error}"))?;
    validate_theme(&theme, dir)?;
    Ok(theme)
}

fn validate_theme(theme: &Theme, dir: &Path) -> Result<(), String> {
    if !valid_id(&theme.id) {
        return Err("id no válido".to_string());
    }
    if theme.name.is_empty() || theme.name.values().any(|name| name.trim().is_empty()) {
        return Err("name vacío".to_string());
    }
    if theme.frame != FRAME {
        return Err("frame debe ser [32, 32]".to_string());
    }
    if theme.palette.len() > MAX_PALETTE {
        return Err("la paleta supera los 16 colores".to_string());
    }
    for key in REQUIRED_PALETTE {
        if !theme.palette.contains_key(key) {
            return Err(format!("falta el color {key} en la paleta"));
        }
    }
    for (key, value) in &theme.palette {
        if !valid_palette_key(key) {
            return Err(format!("nombre de color no válido: {key}"));
        }
        if !valid_hex(value) {
            return Err(format!("color no válido para {key}: {value}"));
        }
    }

    if !theme.animations.contains_key("reposo") {
        return Err("falta la animación reposo".to_string());
    }
    for (name, animation) in &theme.animations {
        if name.trim().is_empty() {
            return Err("animación sin nombre".to_string());
        }
        if animation.frames == 0 {
            return Err(format!("{name} no tiene fotogramas"));
        }
        if !(MIN_FPS..=MAX_FPS).contains(&animation.fps) {
            return Err(format!("{name} debe ir entre {MIN_FPS} y {MAX_FPS} fps"));
        }
        let path = resolve_file(dir, &animation.file)?;
        let (width, height) = png_size(&path)?;
        let expected_width = animation
            .frames
            .checked_mul(theme.frame[0])
            .ok_or_else(|| format!("{name} tiene demasiados fotogramas"))?;
        if width != expected_width || height != theme.frame[1] {
            return Err(format!(
                "{name} mide {width}×{height}, se esperaba {expected_width}×{}",
                theme.frame[1]
            ));
        }
    }

    for (label, path) in [
        ("notch", &theme.interface.notch),
        ("panel", &theme.interface.panel),
        ("button", &theme.interface.button),
        ("buttonPressed", &theme.interface.button_pressed),
    ] {
        let file = resolve_file(dir, path)?;
        if png_size(&file)? != ICON_SIZE {
            return Err(format!("{label} debe medir 24×24"));
        }
    }

    if let Some(font) = &theme.font {
        if font.regular.is_none() && font.bold.is_none() {
            return Err("font no indica ningún archivo".to_string());
        }
        for path in [font.regular.as_deref(), font.bold.as_deref()]
            .into_iter()
            .flatten()
        {
            resolve_file(dir, path)?;
        }
    }

    for (slot, path) in &theme.wallpaper {
        if slot.trim().is_empty() {
            return Err("fondo sin nombre".to_string());
        }
        resolve_file(dir, path)?;
    }

    Ok(())
}

fn valid_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    !bytes.is_empty()
        && bytes[0].is_ascii_alphanumeric()
        && bytes[bytes.len() - 1].is_ascii_alphanumeric()
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-')
}

fn valid_palette_key(key: &str) -> bool {
    let mut chars = key.chars();
    matches!(chars.next(), Some(first) if first.is_ascii_alphabetic())
        && chars.all(|ch| ch.is_ascii_alphanumeric())
}

fn valid_hex(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(u8::is_ascii_hexdigit)
}

fn safe_relative(relative: &str) -> Result<PathBuf, String> {
    if relative.is_empty() {
        return Err("ruta vacía".to_string());
    }
    let path = Path::new(relative);
    if path.is_absolute() {
        return Err(format!("ruta absoluta no permitida: {relative}"));
    }
    let mut clean = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => clean.push(part),
            _ => return Err(format!("ruta no permitida: {relative}")),
        }
    }
    if clean.as_os_str().is_empty() {
        return Err(format!("ruta no permitida: {relative}"));
    }
    Ok(clean)
}

fn resolve_file(dir: &Path, relative: &str) -> Result<PathBuf, String> {
    let root = dir
        .canonicalize()
        .map_err(|error| format!("carpeta de tema no válida: {error}"))?;
    let file = root.join(safe_relative(relative)?);
    let canonical = file
        .canonicalize()
        .map_err(|error| format!("no se encontró {relative}: {error}"))?;
    if !canonical.starts_with(&root) || !canonical.is_file() {
        return Err(format!("archivo fuera del tema: {relative}"));
    }
    Ok(canonical)
}

fn png_size(path: &Path) -> Result<(u32, u32), String> {
    let data = fs::read(path).map_err(|error| error.to_string())?;
    if data.len() < 24 || &data[..8] != b"\x89PNG\r\n\x1a\n" || &data[12..16] != b"IHDR" {
        return Err(format!("{} no es un PNG válido", path.display()));
    }
    let width = u32::from_be_bytes([data[16], data[17], data[18], data[19]]);
    let height = u32::from_be_bytes([data[20], data[21], data[22], data[23]]);
    Ok((width, height))
}

#[tauri::command]
pub fn list_themes(themes: State<ThemeRegistry>) -> Vec<Theme> {
    themes.manifests()
}

#[tauri::command]
pub fn theme_asset(
    themes: State<ThemeRegistry>,
    theme_id: String,
    path: String,
) -> Result<tauri::ipc::Response, String> {
    let theme = themes
        .get(&theme_id)
        .ok_or_else(|| format!("tema desconocido: {theme_id}"))?;
    let file = resolve_file(&theme.dir, &path)?;
    let bytes = fs::read(file).map_err(|error| error.to_string())?;
    Ok(tauri::ipc::Response::new(bytes))
}
