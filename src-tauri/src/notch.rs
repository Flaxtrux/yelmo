use crate::config::ConfigState;
use serde::Serialize;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewWindow};

const CLOSED_ART: (u32, u32) = (40, 40);
const OPEN_ART: (u32, u32) = (200, 122);
const MIN_ART: u32 = 40;
const MAX_ART: u32 = 400;
const CLOSE_ANIMATION_MS: u64 = 120;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Closed,
    Open,
    Closing,
}

#[derive(Clone, Serialize)]
struct PhaseEvent {
    phase: Phase,
}

#[derive(Clone, Serialize)]
struct KnightEvent {
    state: &'static str,
}

pub struct NotchState {
    phase: Mutex<Phase>,
    closed_art: Mutex<(u32, u32)>,
    open_art: Mutex<(u32, u32)>,
    paused: AtomicBool,
    generation: AtomicU64,
}

impl Default for NotchState {
    fn default() -> Self {
        Self {
            phase: Mutex::new(Phase::Closed),
            closed_art: Mutex::new(CLOSED_ART),
            open_art: Mutex::new(OPEN_ART),
            paused: AtomicBool::new(false),
            generation: AtomicU64::new(0),
        }
    }
}

impl NotchState {
    fn lock_phase(&self) -> std::sync::MutexGuard<'_, Phase> {
        self.phase.lock().unwrap_or_else(|error| error.into_inner())
    }

    fn closed_art(&self) -> (u32, u32) {
        *self
            .closed_art
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }

    fn open_art(&self) -> (u32, u32) {
        *self.open_art.lock().unwrap_or_else(|error| error.into_inner())
    }

    fn set_art(&self, width: u32, height: u32, open: bool) {
        let width = width.clamp(MIN_ART, MAX_ART);
        let height = height.clamp(MIN_ART, MAX_ART);
        if open {
            *self.open_art.lock().unwrap_or_else(|error| error.into_inner()) = (width, height);
        } else {
            *self
                .closed_art
                .lock()
                .unwrap_or_else(|error| error.into_inner()) = (width, height);
        }
    }

    fn next_generation(&self) -> u64 {
        self.generation.fetch_add(1, Ordering::SeqCst) + 1
    }
}

#[tauri::command]
pub fn notch_hover(hovered: bool, app: AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if hovered {
            hover_enter(&handle);
        } else {
            hover_leave(&handle);
        }
    });
}

fn pixel_scale(scale_factor: f64) -> u32 {
    (scale_factor * 2.0).round().max(1.0) as u32
}

fn monitor_at_cursor(window: &WebviewWindow) -> Option<Monitor> {
    let cursor = window.cursor_position().ok()?;
    window.monitor_from_point(cursor.x, cursor.y).ok().flatten()
}

fn place(window: &WebviewWindow, monitor: &Monitor, art: (u32, u32)) -> tauri::Result<()> {
    let scale = pixel_scale(monitor.scale_factor());
    let width = art.0 * scale;
    let height = art.1 * scale;
    let x = monitor.position().x + (monitor.size().width as i32 - width as i32) / 2;
    let y = monitor.position().y;
    let position = PhysicalPosition::new(x, y);
    window.set_position(position)?;
    window.set_size(PhysicalSize::new(width, height))?;
    window.set_position(position)?;
    Ok(())
}

fn fallback_monitor(window: &WebviewWindow) -> Option<Monitor> {
    window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten())
}

pub fn place_initial(window: &WebviewWindow) -> Result<(), String> {
    let monitor = monitor_at_cursor(window)
        .or_else(|| fallback_monitor(window))
        .ok_or_else(|| "no hay ningún monitor disponible".to_string())?;
    place(window, &monitor, CLOSED_ART).map_err(|error| error.to_string())
}

fn emit_phase(app: &AppHandle, phase: Phase) {
    let _ = app.emit("notch-phase", PhaseEvent { phase });
}

fn hover_enter(app: &AppHandle) {
    let state = app.state::<NotchState>();
    if state.paused.load(Ordering::SeqCst) {
        return;
    }
    let phase = *state.lock_phase();
    match phase {
        Phase::Open => {}
        Phase::Closing => {
            state.next_generation();
            *state.lock_phase() = Phase::Open;
            emit_phase(app, Phase::Open);
        }
        Phase::Closed => {
            let generation = state.next_generation();
            let delay = app.state::<ConfigState>().hover_delay_ms();
            let handle = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(delay as u64));
                let main_handle = handle.clone();
                let _ = handle.run_on_main_thread(move || {
                    let state = main_handle.state::<NotchState>();
                    if state.generation.load(Ordering::SeqCst) != generation {
                        return;
                    }
                    if state.paused.load(Ordering::SeqCst) {
                        return;
                    }
                    let phase = *state.lock_phase();
                    if phase != Phase::Closed {
                        return;
                    }
                    open_now(&main_handle);
                });
            });
        }
    }
}

fn open_now(app: &AppHandle) {
    let state = app.state::<NotchState>();
    *state.lock_phase() = Phase::Open;
    let art = state.open_art();
    if let Some(window) = app.get_webview_window("main") {
        let monitor = monitor_at_cursor(&window).or_else(|| fallback_monitor(&window));
        if let Some(monitor) = monitor {
            let _ = place(&window, &monitor, art);
        }
    }
    emit_phase(app, Phase::Open);
}

fn hover_leave(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if let (Ok(cursor), Ok(position), Ok(size)) = (
            window.cursor_position(),
            window.outer_position(),
            window.outer_size(),
        ) {
            let inside_x = cursor.x >= position.x as f64
                && cursor.x < position.x as f64 + size.width as f64;
            let inside_y = cursor.y >= position.y as f64
                && cursor.y < position.y as f64 + size.height as f64;
            if inside_x && inside_y {
                return;
            }
        }
    }
    let state = app.state::<NotchState>();
    let phase = *state.lock_phase();
    match phase {
        Phase::Closed => {
            state.next_generation();
        }
        Phase::Open => start_closing(app, &state),
        Phase::Closing => {}
    }
}

fn start_closing(app: &AppHandle, state: &NotchState) {
    let generation = state.next_generation();
    *state.lock_phase() = Phase::Closing;
    emit_phase(app, Phase::Closing);
    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(CLOSE_ANIMATION_MS));
        let main_handle = handle.clone();
        let _ = handle.run_on_main_thread(move || {
            let state = main_handle.state::<NotchState>();
            if state.generation.load(Ordering::SeqCst) != generation {
                return;
            }
            let phase = *state.lock_phase();
            if phase != Phase::Closing {
                return;
            }
            close_now(&main_handle);
        });
    });
}

fn close_now(app: &AppHandle) {
    let state = app.state::<NotchState>();
    let art = state.closed_art();
    if let Some(window) = app.get_webview_window("main") {
        let monitor = fallback_monitor(&window).or_else(|| monitor_at_cursor(&window));
        if let Some(monitor) = monitor {
            let _ = place(&window, &monitor, art);
        }
    }
    *state.lock_phase() = Phase::Closed;
    emit_phase(app, Phase::Closed);
}

#[tauri::command]
pub fn notch_resize(app: AppHandle, width: u32, height: u32, open: bool) {
    let state = app.state::<NotchState>();
    state.set_art(width, height, open);
    let schedule = {
        let phase = *state.lock_phase();
        match (open, phase) {
            (true, Phase::Open | Phase::Closing) => true,
            (false, Phase::Closed) => true,
            _ => false,
        }
    };
    if !schedule {
        return;
    }
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let state = handle.state::<NotchState>();
        let phase = *state.lock_phase();
        let art = match phase {
            Phase::Closed => state.closed_art(),
            Phase::Open | Phase::Closing => state.open_art(),
        };
        if let Some(window) = handle.get_webview_window("main") {
            let monitor = fallback_monitor(&window).or_else(|| monitor_at_cursor(&window));
            if let Some(monitor) = monitor {
                let _ = place(&window, &monitor, art);
            }
        }
    });
}

pub fn is_paused(app: &AppHandle) -> bool {
    app.state::<NotchState>().paused.load(Ordering::SeqCst)
}

pub fn toggle_pause(app: &AppHandle) {
    let state = app.state::<NotchState>();
    let paused = !state.paused.load(Ordering::SeqCst);
    state.paused.store(paused, Ordering::SeqCst);
    if paused {
        let phase = *state.lock_phase();
        match phase {
            Phase::Closed => {
                state.next_generation();
            }
            Phase::Open => start_closing(app, &state),
            Phase::Closing => {}
        }
    }
    let mood = if paused { "dormido" } else { "reposo" };
    let _ = app.emit("knight-state", KnightEvent { state: mood });
    crate::tray::refresh(app);
}
