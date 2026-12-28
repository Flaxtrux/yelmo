use crate::music::MusicState;
use super::{MixerApp, QuickControls};
use tauri::WebviewWindow;

pub struct Apartment;

impl Apartment {
    pub fn new() -> Self {
        Self
    }
}

pub fn show_notch(window: &WebviewWindow) -> Result<(), String> {
    window.show().map_err(|error| error.to_string())
}

pub struct MusicMonitor;

impl MusicMonitor {
    pub fn new() -> Self {
        Self
    }

    pub fn poll(&mut self) -> MusicState {
        MusicState::default()
    }
}

pub fn control_music(_action: &str) -> Result<(), String> {
    Err("música no disponible en Linux".to_string())
}

pub fn quick_controls() -> QuickControls {
    QuickControls::default()
}

pub fn set_master_volume(_volume: u8) -> Result<QuickControls, String> {
    Err("volumen no disponible en Linux".to_string())
}

pub fn set_master_muted(_muted: bool) -> Result<QuickControls, String> {
    Err("volumen no disponible en Linux".to_string())
}

pub fn set_monitor_brightness(_brightness: u8) -> Result<QuickControls, String> {
    Err("brillo no disponible en Linux".to_string())
}

pub fn toggle_focus_session() -> Result<QuickControls, String> {
    Err("concentración no disponible en Linux".to_string())
}

pub fn mixer_sessions() -> Result<Vec<MixerApp>, String> {
    Ok(Vec::new())
}

pub fn set_app_volume(_pid: u32, _volume: u8) -> Result<Vec<MixerApp>, String> {
    Err("mezclador no disponible en Linux".to_string())
}

pub fn set_app_muted(_pid: u32, _muted: bool) -> Result<Vec<MixerApp>, String> {
    Err("mezclador no disponible en Linux".to_string())
}
