use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct QuickControls {
    pub volume: Option<u8>,
    pub muted: bool,
    pub brightness: Option<u8>,
    pub focus_supported: bool,
    pub focus_active: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MixerApp {
    pub pid: u32,
    pub name: String,
    pub volume: u8,
    pub muted: bool,
}

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub use windows::*;

#[cfg(not(target_os = "windows"))]
mod linux;
#[cfg(not(target_os = "windows"))]
pub use linux::*;
