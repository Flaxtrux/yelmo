use crate::platform::{self, Apartment, MusicMonitor};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

const POLL_INTERVAL: Duration = Duration::from_millis(700);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MusicState {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub playing: bool,
    pub can_play: bool,
    pub can_pause: bool,
    pub can_next: bool,
    pub can_previous: bool,
    pub cover: Option<String>,
}

struct Inner {
    enabled: bool,
    started: bool,
    state: MusicState,
}

pub struct MusicService {
    inner: Mutex<Inner>,
    wake: Condvar,
}

impl MusicService {
    fn new(enabled: bool) -> Self {
        Self {
            inner: Mutex::new(Inner {
                enabled,
                started: false,
                state: MusicState::default(),
            }),
            wake: Condvar::new(),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }

    fn snapshot(&self) -> MusicState {
        let inner = self.lock();
        if inner.enabled {
            inner.state.clone()
        } else {
            MusicState::default()
        }
    }
}

pub fn start(app: &AppHandle, enabled: bool) {
    let service = Arc::new(MusicService::new(enabled));
    app.manage(Arc::clone(&service));
    if enabled {
        ensure_worker(app, &service);
    }
}

fn ensure_worker(app: &AppHandle, service: &Arc<MusicService>) {
    {
        let mut inner = service.lock();
        if inner.started || !inner.enabled {
            return;
        }
        inner.started = true;
    }
    let handle = app.clone();
    let worker = Arc::clone(service);
    thread::spawn(move || run_worker(handle, worker));
}

fn run_worker(app: AppHandle, service: Arc<MusicService>) {
    let _apartment = Apartment::new();
    let mut monitor = MusicMonitor::new();
    loop {
        {
            let mut inner = service.lock();
            while !inner.enabled {
                inner = service.wake.wait(inner).unwrap_or_else(|error| error.into_inner());
            }
        }
        loop {
            let next = monitor.poll();
            let changed = {
                let mut inner = service.lock();
                if !inner.enabled {
                    break;
                }
                if inner.state != next {
                    inner.state = next.clone();
                    true
                } else {
                    false
                }
            };
            if changed {
                let _ = app.emit("music-changed", &next);
            }
            let inner = service.lock();
            if !inner.enabled {
                break;
            }
            let (inner, _) = service
                .wake
                .wait_timeout(inner, POLL_INTERVAL)
                .unwrap_or_else(|error| error.into_inner());
            if !inner.enabled {
                break;
            }
        }
    }
}

pub fn sync(app: &AppHandle, enabled: bool) {
    let Some(service) = app.try_state::<Arc<MusicService>>() else {
        return;
    };
    let service = Arc::clone(service.inner());
    let cleared = {
        let mut inner = service.lock();
        if inner.enabled == enabled {
            false
        } else {
            inner.enabled = enabled;
            if enabled {
                false
            } else if inner.state != MusicState::default() {
                inner.state = MusicState::default();
                true
            } else {
                false
            }
        }
    };
    if enabled {
        ensure_worker(app, &service);
    } else if cleared {
        let _ = app.emit("music-changed", MusicState::default());
    }
    service.wake.notify_all();
}

#[tauri::command]
pub fn music_state(service: State<Arc<MusicService>>) -> MusicState {
    service.snapshot()
}

#[tauri::command]
pub async fn music_control(app: AppHandle, action: String) -> Result<(), String> {
    if !matches!(
        action.as_str(),
        "play" | "pause" | "toggle" | "next" | "previous"
    ) {
        return Err(format!("acción desconocida: {action}"));
    }
    let command = action.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _apartment = Apartment::new();
        platform::control_music(&command)
    })
    .await
    .map_err(|error| error.to_string())??;
    if let Some(service) = app.try_state::<Arc<MusicService>>() {
        service.wake.notify_all();
    }
    Ok(())
}
