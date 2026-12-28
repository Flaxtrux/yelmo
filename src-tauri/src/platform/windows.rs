mod apartment;
pub use apartment::Apartment;

use crate::music::MusicState;
use crate::platform::{MixerApp, QuickControls};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use std::collections::BTreeMap;
use tauri::WebviewWindow;
use windows::core::{Interface, PWSTR};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession,
    GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as PlaybackStatus,
};
use windows::Storage::Streams::{DataReader, IRandomAccessStreamReference, InputStreamOptions};
use windows::UI::Shell::FocusSessionManager;
use windows::Win32::Devices::Display::{
    DestroyPhysicalMonitors, GetMonitorBrightness, GetNumberOfPhysicalMonitorsFromHMONITOR,
    GetPhysicalMonitorsFromHMONITOR, PHYSICAL_MONITOR, SetMonitorBrightness,
};
use windows::Win32::Foundation::{CloseHandle, HANDLE, POINT};
use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTOPRIMARY, MonitorFromPoint};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    AudioSessionStateExpired, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator,
    ISimpleAudioVolume, MMDeviceEnumerator, eConsole, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetWindowLongPtrW, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SW_SHOWNOACTIVATE, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};

const MAX_COVER_BYTES: usize = 2 * 1024 * 1024;

pub fn show_notch(window: &WebviewWindow) -> Result<(), String> {
    let hwnd = window.hwnd().map_err(|error| error.to_string())?;
    unsafe {
        let current = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        let wanted = (current | WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0) & !WS_EX_APPWINDOW.0;
        if wanted != current {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, wanted as isize);
            SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_FRAMECHANGED | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
            )
            .map_err(|error| error.to_string())?;
        }
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    Ok(())
}

// ---------- música ----------

pub struct MusicMonitor {
    manager: Option<GlobalSystemMediaTransportControlsSessionManager>,
    cover_key: Option<(String, String, String)>,
    cover: Option<String>,
}

struct SessionFragment {
    title: String,
    artist: String,
    album: String,
    playing: bool,
    can_play: bool,
    can_pause: bool,
    can_next: bool,
    can_previous: bool,
    thumbnail: Option<IRandomAccessStreamReference>,
}

impl MusicMonitor {
    pub fn new() -> Self {
        Self {
            manager: None,
            cover_key: None,
            cover: None,
        }
    }

    fn manager(&mut self) -> Option<GlobalSystemMediaTransportControlsSessionManager> {
        if self.manager.is_none() {
            self.manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
                .and_then(|operation| operation.join())
                .ok();
        }
        self.manager.clone()
    }

    pub fn poll(&mut self) -> MusicState {
        let Some(manager) = self.manager() else {
            return MusicState::default();
        };
        for session in ordered_sessions(&manager) {
            let Some(fragment) = read_session(&session) else {
                continue;
            };
            let key = (
                fragment.title.clone(),
                fragment.artist.clone(),
                fragment.album.clone(),
            );
            if self.cover_key.as_ref() != Some(&key) {
                self.cover_key = Some(key);
                self.cover = None;
            }
            if self.cover.is_none() {
                if let Some(thumbnail) = fragment.thumbnail {
                    self.cover = fetch_cover(&thumbnail);
                }
            }
            return MusicState {
                title: fragment.title,
                artist: fragment.artist,
                album: fragment.album,
                playing: fragment.playing,
                can_play: fragment.can_play,
                can_pause: fragment.can_pause,
                can_next: fragment.can_next,
                can_previous: fragment.can_previous,
                cover: self.cover.clone(),
            };
        }
        MusicState::default()
    }
}

fn session_rank(session: &GlobalSystemMediaTransportControlsSession) -> u8 {
    let status = session
        .GetPlaybackInfo()
        .ok()
        .and_then(|info| info.PlaybackStatus().ok());
    match status {
        Some(PlaybackStatus::Playing) => 3,
        Some(PlaybackStatus::Paused) => 2,
        Some(PlaybackStatus::Opened) => 1,
        _ => 0,
    }
}

fn ordered_sessions(
    manager: &GlobalSystemMediaTransportControlsSessionManager,
) -> Vec<GlobalSystemMediaTransportControlsSession> {
    let mut sessions = Vec::new();
    if let Ok(current) = manager.GetCurrentSession() {
        sessions.push((session_rank(&current), current));
    }
    if let Ok(list) = manager.GetSessions() {
        let count = list.Size().unwrap_or(0);
        for index in 0..count {
            if let Ok(session) = list.GetAt(index) {
                sessions.push((session_rank(&session), session));
            }
        }
    }
    sessions.sort_by(|a, b| b.0.cmp(&a.0));
    sessions.into_iter().map(|(_, session)| session).collect()
}

fn read_session(session: &GlobalSystemMediaTransportControlsSession) -> Option<SessionFragment> {
    let properties = session
        .TryGetMediaPropertiesAsync()
        .ok()?
        .join()
        .ok()?;
    let title = properties
        .Title()
        .map(|value| value.to_string_lossy())
        .unwrap_or_default();
    let artist = properties
        .Artist()
        .map(|value| value.to_string_lossy())
        .unwrap_or_default();
    let album = properties
        .AlbumTitle()
        .map(|value| value.to_string_lossy())
        .unwrap_or_default();
    if title.trim().is_empty() && artist.trim().is_empty() {
        return None;
    }
    let info = session.GetPlaybackInfo().ok();
    let playing = info
        .as_ref()
        .and_then(|info| info.PlaybackStatus().ok())
        == Some(PlaybackStatus::Playing);
    let controls = info.as_ref().and_then(|info| info.Controls().ok());
    let can_play = controls
        .as_ref()
        .and_then(|controls| controls.IsPlayEnabled().ok())
        .unwrap_or(false);
    let can_pause = controls
        .as_ref()
        .and_then(|controls| controls.IsPauseEnabled().ok())
        .unwrap_or(false);
    let can_next = controls
        .as_ref()
        .and_then(|controls| controls.IsNextEnabled().ok())
        .unwrap_or(false);
    let can_previous = controls
        .as_ref()
        .and_then(|controls| controls.IsPreviousEnabled().ok())
        .unwrap_or(false);
    Some(SessionFragment {
        title,
        artist,
        album,
        playing,
        can_play,
        can_pause,
        can_next,
        can_previous,
        thumbnail: properties.Thumbnail().ok(),
    })
}

fn fetch_cover(thumbnail: &IRandomAccessStreamReference) -> Option<String> {
    let stream = thumbnail.OpenReadAsync().ok()?.join().ok()?;
    let content_type = stream
        .ContentType()
        .map(|value| value.to_string_lossy())
        .unwrap_or_default();
    let size = stream.Size().ok()? as usize;
    let limit = size.min(MAX_COVER_BYTES);
    if limit == 0 {
        return None;
    }
    let reader = DataReader::CreateDataReader(&stream).ok()?;
    reader
        .SetInputStreamOptions(InputStreamOptions::Partial)
        .ok()?;
    let mut bytes = Vec::with_capacity(limit.min(256 * 1024));
    while bytes.len() < limit {
        let chunk_size = (limit - bytes.len()).min(64 * 1024) as u32;
        let loaded = reader.LoadAsync(chunk_size).ok()?.join().ok()? as usize;
        if loaded == 0 {
            break;
        }
        let mut chunk = vec![0u8; loaded];
        reader.ReadBytes(&mut chunk).ok()?;
        bytes.extend_from_slice(&chunk);
    }
    if bytes.is_empty() {
        return None;
    }
    let mime = if content_type.starts_with("image/") {
        content_type
    } else {
        "image/jpeg".to_string()
    };
    Some(format!("data:{mime};base64,{}", STANDARD.encode(bytes)))
}

pub fn control_music(action: &str) -> Result<(), String> {
    let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
        .and_then(|operation| operation.join())
        .map_err(|error| error.to_string())?;
    let session = ordered_sessions(&manager)
        .into_iter()
        .find(|session| read_session(session).is_some())
        .ok_or_else(|| "no hay ningún reproductor activo".to_string())?;
    let operation = match action {
        "play" => session.TryPlayAsync(),
        "pause" => session.TryPauseAsync(),
        "toggle" => session.TryTogglePlayPauseAsync(),
        "next" => session.TrySkipNextAsync(),
        "previous" => session.TrySkipPreviousAsync(),
        _ => return Err(format!("acción desconocida: {action}")),
    }
    .map_err(|error| error.to_string())?;
    let accepted = operation.join().map_err(|error| error.to_string())?;
    if accepted {
        Ok(())
    } else {
        Err("el reproductor no aceptó la orden".to_string())
    }
}

// ---------- controles rápidos ----------

fn percent_from_scalar(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 100.0).round() as u8
}

fn endpoint_volume() -> Result<IAudioEndpointVolume, String> {
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|error| error.to_string())?;
        let device = enumerator
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .map_err(|error| error.to_string())?;
        device
            .Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)
            .map_err(|error| error.to_string())
    }
}

fn with_primary_monitor<T>(action: impl FnOnce(HANDLE) -> Option<T>) -> Option<T> {
    unsafe {
        let monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut count = 0u32;
        GetNumberOfPhysicalMonitorsFromHMONITOR(monitor, &mut count).ok()?;
        if count == 0 {
            return None;
        }
        let mut monitors = vec![PHYSICAL_MONITOR::default(); count as usize];
        GetPhysicalMonitorsFromHMONITOR(monitor, &mut monitors).ok()?;
        let result = action(monitors[0].hPhysicalMonitor);
        let _ = DestroyPhysicalMonitors(&monitors);
        result
    }
}

fn current_brightness() -> Option<u8> {
    with_primary_monitor(|handle| unsafe {
        let mut minimum = 0u32;
        let mut current = 0u32;
        let mut maximum = 0u32;
        if GetMonitorBrightness(handle, &mut minimum, &mut current, &mut maximum) == 0 {
            return None;
        }
        if maximum <= minimum {
            return None;
        }
        Some(
            ((current.saturating_sub(minimum)) as f32 / (maximum - minimum) as f32 * 100.0).round()
                as u8,
        )
    })
}

fn focus_state() -> (bool, bool) {
    if !FocusSessionManager::IsSupported().unwrap_or(false) {
        return (false, false);
    }
    let manager = match FocusSessionManager::GetDefault() {
        Ok(manager) => manager,
        Err(_) => return (false, false),
    };
    let active = match manager.IsFocusActive() {
        Ok(value) => value,
        Err(_) => return (false, false),
    };
    if active {
        return (false, true);
    }
    let controllable = manager
        .DeactivateFocus()
        .map(|_| ())
        .is_ok();
    (controllable, active)
}

pub fn quick_controls() -> QuickControls {
    let (volume, muted) = match endpoint_volume() {
        Ok(endpoint) => {
            let volume = unsafe { endpoint.GetMasterVolumeLevelScalar() }
                .ok()
                .map(percent_from_scalar);
            let muted = unsafe { endpoint.GetMute() }
                .map(|value| value.as_bool())
                .unwrap_or(false);
            (volume, muted)
        }
        Err(_) => (None, false),
    };
    let (focus_supported, focus_active) = focus_state();
    QuickControls {
        volume,
        muted,
        brightness: current_brightness(),
        focus_supported,
        focus_active,
    }
}

pub fn set_master_volume(volume: u8) -> Result<QuickControls, String> {
    let endpoint = endpoint_volume()?;
    let level = f32::from(volume.min(100)) / 100.0;
    unsafe { endpoint.SetMasterVolumeLevelScalar(level, std::ptr::null()) }
        .map_err(|error| error.to_string())?;
    Ok(quick_controls())
}

pub fn set_master_muted(muted: bool) -> Result<QuickControls, String> {
    let endpoint = endpoint_volume()?;
    unsafe { endpoint.SetMute(muted, std::ptr::null()) }.map_err(|error| error.to_string())?;
    Ok(quick_controls())
}

pub fn set_monitor_brightness(brightness: u8) -> Result<QuickControls, String> {
    let target = brightness.min(100);
    let applied = with_primary_monitor(|handle| unsafe {
        let mut minimum = 0u32;
        let mut current = 0u32;
        let mut maximum = 0u32;
        if GetMonitorBrightness(handle, &mut minimum, &mut current, &mut maximum) == 0 {
            return None;
        }
        if maximum <= minimum {
            return None;
        }
        let value =
            minimum + ((maximum - minimum) as f32 * f32::from(target) / 100.0).round() as u32;
        if SetMonitorBrightness(handle, value) == 0 {
            return None;
        }
        Some(())
    });
    if applied.is_none() {
        return Err("brillo no disponible".to_string());
    }
    Ok(quick_controls())
}

pub fn toggle_focus_session() -> Result<QuickControls, String> {
    if !FocusSessionManager::IsSupported().unwrap_or(false) {
        return Err("concentración no disponible".to_string());
    }
    let manager = FocusSessionManager::GetDefault().map_err(|error| error.to_string())?;
    if manager.IsFocusActive().unwrap_or(false) {
        manager
            .DeactivateFocus()
            .map_err(|error| error.to_string())?;
    } else {
        let _session = manager
            .TryStartFocusSession()
            .map_err(|error| error.to_string())?;
    }
    Ok(quick_controls())
}

// ---------- mezclador ----------

struct SessionEntry {
    pid: u32,
    name: String,
    volume: ISimpleAudioVolume,
}

fn render_session_manager() -> Result<IAudioSessionManager2, String> {
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|error| error.to_string())?;
        let device = enumerator
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .map_err(|error| error.to_string())?;
        device
            .Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)
            .map_err(|error| error.to_string())
    }
}

fn process_name(pid: u32) -> Option<String> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buffer = vec![0u16; 1024];
        let mut length = buffer.len() as u32;
        let result = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        );
        let _ = CloseHandle(handle);
        result.ok()?;
        let full = String::from_utf16_lossy(&buffer[..length as usize]);
        let file = full
            .rsplit(|character| character == '\\' || character == '/')
            .next()
            .unwrap_or(&full);
        let trimmed = if file.to_ascii_lowercase().ends_with(".exe") {
            &file[..file.len() - 4]
        } else {
            file
        };
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    }
}

fn session_entries() -> Result<Vec<SessionEntry>, String> {
    let manager = render_session_manager()?;
    let enumerator = unsafe { manager.GetSessionEnumerator() }.map_err(|error| error.to_string())?;
    let count = unsafe { enumerator.GetCount() }.map_err(|error| error.to_string())?;
    let mut names = BTreeMap::<u32, String>::new();
    let mut entries = Vec::new();
    for index in 0..count {
        let Ok(control) = (unsafe { enumerator.GetSession(index) }) else {
            continue;
        };
        let Ok(control2) = control.cast::<IAudioSessionControl2>() else {
            continue;
        };
        if unsafe { control2.IsSystemSoundsSession() }.0 == 0 {
            continue;
        }
        let Ok(state) = (unsafe { control2.GetState() }) else {
            continue;
        };
        if state == AudioSessionStateExpired {
            continue;
        }
        let Ok(pid) = (unsafe { control2.GetProcessId() }) else {
            continue;
        };
        if pid == 0 {
            continue;
        }
        let Ok(volume) = control.cast::<ISimpleAudioVolume>() else {
            continue;
        };
        if unsafe { volume.GetMasterVolume() }.is_err() {
            continue;
        }
        let name = names
            .entry(pid)
            .or_insert_with(|| process_name(pid).unwrap_or_else(|| format!("PID {pid}")))
            .clone();
        entries.push(SessionEntry { pid, name, volume });
    }
    Ok(entries)
}

fn mixer_list(entries: &[SessionEntry]) -> Vec<MixerApp> {
    let mut apps = BTreeMap::<u32, MixerApp>::new();
    for entry in entries {
        if apps.contains_key(&entry.pid) {
            continue;
        }
        let volume = unsafe { entry.volume.GetMasterVolume() }
            .map(percent_from_scalar)
            .unwrap_or(0);
        let muted = unsafe { entry.volume.GetMute() }
            .map(|value| value.as_bool())
            .unwrap_or(false);
        apps.insert(
            entry.pid,
            MixerApp {
                pid: entry.pid,
                name: entry.name.clone(),
                volume,
                muted,
            },
        );
    }
    let mut list: Vec<MixerApp> = apps.into_values().collect();
    list.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then(a.pid.cmp(&b.pid))
    });
    list
}

pub fn mixer_sessions() -> Result<Vec<MixerApp>, String> {
    let entries = session_entries()?;
    Ok(mixer_list(&entries))
}

pub fn set_app_volume(pid: u32, volume: u8) -> Result<Vec<MixerApp>, String> {
    let entries = session_entries()?;
    let level = f32::from(volume.min(100)) / 100.0;
    let mut found = false;
    for entry in entries.iter().filter(|entry| entry.pid == pid) {
        unsafe { entry.volume.SetMasterVolume(level, std::ptr::null()) }
            .map_err(|error| error.to_string())?;
        found = true;
    }
    if !found {
        return Err(format!("aplicación no encontrada: {pid}"));
    }
    Ok(mixer_list(&entries))
}

pub fn set_app_muted(pid: u32, muted: bool) -> Result<Vec<MixerApp>, String> {
    let entries = session_entries()?;
    let mut found = false;
    for entry in entries.iter().filter(|entry| entry.pid == pid) {
        unsafe { entry.volume.SetMute(muted, std::ptr::null()) }
            .map_err(|error| error.to_string())?;
        found = true;
    }
    if !found {
        return Err(format!("aplicación no encontrada: {pid}"));
    }
    Ok(mixer_list(&entries))
}
