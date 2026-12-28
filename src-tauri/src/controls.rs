use crate::platform::{self, Apartment, MixerApp, QuickControls};

async fn blocking<T: Send + 'static>(
    action: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _apartment = Apartment::new();
        action()
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn get_quick_controls() -> Result<QuickControls, String> {
    blocking(|| Ok(platform::quick_controls())).await
}

#[tauri::command]
pub async fn set_master_volume(volume: u8) -> Result<QuickControls, String> {
    blocking(move || platform::set_master_volume(volume)).await
}

#[tauri::command]
pub async fn set_master_muted(muted: bool) -> Result<QuickControls, String> {
    blocking(move || platform::set_master_muted(muted)).await
}

#[tauri::command]
pub async fn set_monitor_brightness(brightness: u8) -> Result<QuickControls, String> {
    blocking(move || platform::set_monitor_brightness(brightness)).await
}

#[tauri::command]
pub async fn toggle_focus_session() -> Result<QuickControls, String> {
    blocking(platform::toggle_focus_session).await
}

#[tauri::command]
pub async fn mixer_sessions() -> Result<Vec<MixerApp>, String> {
    blocking(platform::mixer_sessions).await
}

#[tauri::command]
pub async fn set_app_volume(pid: u32, volume: u8) -> Result<Vec<MixerApp>, String> {
    blocking(move || platform::set_app_volume(pid, volume)).await
}

#[tauri::command]
pub async fn set_app_muted(pid: u32, muted: bool) -> Result<Vec<MixerApp>, String> {
    blocking(move || platform::set_app_muted(pid, muted)).await
}
