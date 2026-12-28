use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

pub const AGENT_IDS: [&str; 3] = ["opencode", "claude-code", "codex"];

pub fn is_known_agent(id: &str) -> bool {
    AGENT_IDS.contains(&id)
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|error| error.into_inner())
}

// ---------- eventos crudos (los escribe el gancho) ----------

#[derive(Debug, Clone, Deserialize)]
#[allow(dead_code)]
pub struct RawEvent {
    pub agent: String,
    pub event: String,
    #[serde(default)]
    pub session_id: String,
    #[serde(default)]
    pub cwd: String,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct AgentSession {
    pub agent: String,
    pub session_id: String,
    pub cwd: String,
    pub state: String,
}

pub fn state_from_event(event: &str) -> &'static str {
    match event {
        "SessionStart" | "session.created" | "session.start" => "active",
        "UserPromptSubmit" | "session.status" | "PreToolUse" | "PostToolUse"
        | "UserPromptExpansion" | "session.next.prompted" => "working",
        "PermissionRequest" | "permission.asked" | "permission.updated" => "waiting_permission",
        "Stop" | "session.idle" | "session.end" | "SessionEnd" => "finished",
        "session.error" | "error" => "error",
        _ => "active",
    }
}

// ---------- centro de sesiones ----------

pub struct AgentCenter {
    sessions: Mutex<BTreeMap<String, AgentSession>>,
}

impl AgentCenter {
    pub fn new() -> Self {
        Self {
            sessions: Mutex::new(BTreeMap::new()),
        }
    }

    pub fn refresh(&self, dir: &Path) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() || path.extension().map_or(true, |ext| ext != "json") {
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let Ok(event) = serde_json::from_str::<RawEvent>(&text) else {
                continue;
            };
            if !is_known_agent(&event.agent) {
                continue;
            }
            let key = format!("{}::{}", event.agent, event.session_id);
            let session = AgentSession {
                agent: event.agent.clone(),
                session_id: event.session_id.clone(),
                cwd: event.cwd.clone(),
                state: state_from_event(&event.event).to_string(),
            };
            lock(&self.sessions).insert(key, session);
        }
    }

    pub fn remove_agent(&self, agent: &str) {
        let prefix = format!("{agent}::");
        let keys: Vec<String> = lock(&self.sessions)
            .keys()
            .filter(|key| key.starts_with(&prefix))
            .cloned()
            .collect();
        for key in keys {
            lock(&self.sessions).remove(&key);
        }
    }

    pub fn snapshot(&self) -> Vec<AgentSession> {
        lock(&self.sessions).values().cloned().collect()
    }
}

fn app_dir() -> Option<PathBuf> {
    crate::config::app_dir()
}


fn debug_log(message: &str) {
    use std::io::Write;
    if let Some(dir) = app_dir() {
        let _ = fs::create_dir_all(&dir);
        if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(dir.join("debug-yelmo.log")) {
            let _ = writeln!(file, "{message}");
        }
    }
}

fn user_home() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("USERPROFILE").map(PathBuf::from)
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var_os("HOME").map(PathBuf::from)
    }
}

fn opencode_config_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        if let Some(dir) = std::env::var_os("APPDATA") {
            return Some(PathBuf::from(dir).join("opencode"));
        }
    }
    if let Ok(dir) = std::env::var("XDG_CONFIG_HOME") {
        if !dir.is_empty() {
            return Some(PathBuf::from(dir).join("opencode"));
        }
    }
    user_home().map(|home| home.join(".config").join("opencode"))
}

fn events_dir() -> Option<PathBuf> {
    app_dir().map(|dir| dir.join("agent-events"))
}

// ---------- archivos gestionados por agente ----------

fn claude_settings_path() -> Option<PathBuf> {
    user_home().map(|home| home.join(".claude").join("settings.json"))
}

fn codex_hooks_path() -> Option<PathBuf> {
    user_home().map(|home| home.join(".codex").join("hooks.json"))
}

fn hook_script_path() -> Option<PathBuf> {
    app_dir().map(|dir| {
        dir.join("hooks").join(if cfg!(windows) {
            "normalize.ps1"
        } else {
            "normalize.sh"
        })
    })
}

fn opencode_plugin_path() -> Option<PathBuf> {
    opencode_config_dir().map(|dir| dir.join("plugins").join("yelmo-agents.js"))
}

fn managed_files(agent: &str) -> Vec<PathBuf> {
    match agent {
        "claude-code" => {
            let mut files = Vec::new();
            if let Some(path) = claude_settings_path() {
                files.push(path);
            }
            if let Some(path) = hook_script_path() {
                files.push(path);
            }
            files
        }
        "codex" => {
            let mut files = Vec::new();
            if let Some(path) = codex_hooks_path() {
                files.push(path);
            }
            if let Some(path) = hook_script_path() {
                files.push(path);
            }
            files
        }
        "opencode" => opencode_plugin_path().into_iter().collect(),
        _ => Vec::new(),
    }
}

fn backup_path(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    name.push_str(".yelmo-backup");
    path.with_file_name(name)
}

fn restore_file(path: &Path) {
    if path.exists() {
        let backup = backup_path(path);
        if backup.exists() {
            if fs::copy(&backup, path).is_err() {
                let _ = fs::remove_file(path);
            }
        } else {
            let _ = fs::remove_file(path);
        }
    }
}

// ---------- script de gancho ----------

fn powershell_script() -> String {
    r#"param([string]$Agent)
$raw = [Console]::In.ReadToEnd()
if (-not $raw) { exit 0 }
$json = $raw | ConvertFrom-Json
$event = ""
if ($json.hook_event_name) { $event = $json.hook_event_name }
elseif ($json.event) { $event = $json.event }
elseif ($json.type) { $event = $json.type }
$sessionId = "unknown"
if ($json.session_id) { $sessionId = $json.session_id }
elseif ($json.sessionID) { $sessionId = $json.sessionID }
$cwd = ""
if ($json.cwd) { $cwd = $json.cwd }
if (-not $cwd) { $cwd = (Get-Location).Path }
$ts = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds()
$dir = Join-Path $env:APPDATA "Yelmo\agent-events"
New-Item -ItemType Directory -Force -Path $dir | Out-Null
$safe = ($sessionId -replace '[^A-Za-z0-9_.-]', '_')
$out = Join-Path $dir ("{0}-{1}.json" -f $Agent, $safe)
$obj = [ordered]@{ agent = $Agent; event = $event; sessionId = $sessionId; cwd = $cwd; message = $null; timestamp = $ts }
($obj | ConvertTo-Json -Compress) | Set-Content -Path $out
"#.to_string()
}

fn bash_script() -> String {
    r#"#!/usr/bin/env bash
raw="$(cat)"
if [ -z "$raw" ]; then exit 0; fi
event="$(printf '%s' "$raw" | python3 -c 'import json,sys; d=json.load(sys.stdin); print(d.get("hook_event_name") or d.get("event") or d.get("type") or "")')"
session_id="$(printf '%s' "$raw" | python3 -c 'import json,sys; d=json.load(sys.stdin); print(d.get("session_id") or d.get("sessionID") or "unknown")')"
cwd="$(printf '%s' "$raw" | python3 -c 'import json,sys; d=json.load(sys.stdin); print(d.get("cwd") or "")')"
if [ -z "$cwd" ]; then cwd="$(pwd)"; fi
ts="$(date +%s)"
agent="$1"
dir="$HOME/.config/Yelmo/agent-events"
mkdir -p "$dir"
safe="$(printf '%s' "$session_id" | tr -c 'A-Za-z0-9_.-' '_')"
out="$dir/${agent}-${safe}.json"
printf '{"agent":"%s","event":"%s","sessionId":"%s","cwd":"%s","message":null,"timestamp":%s}\n' "$agent" "$event" "$session_id" "$cwd" "$ts" > "$out"
"#.to_string()
}

fn hook_script_command(agent: &str) -> String {
    let script = hook_script_path()
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_default();
    if cfg!(windows) {
        format!("powershell -NoProfile -ExecutionPolicy Bypass -File \"{script}\" -agent {agent}")
    } else {
        format!("bash \"{script}\" -agent {agent}")
    }
}

// ---------- generación de configuración por agente ----------

const CLAUDE_EVENTS: [&str; 6] =
    ["SessionStart", "UserPromptSubmit", "PermissionRequest", "Notification", "Stop", "SessionEnd"];
const CODEX_EVENTS: [&str; 5] = ["SessionStart", "UserPromptSubmit", "PermissionRequest", "Stop", "SessionEnd"];

fn write_json_file(path: &Path, value: &serde_json::Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let text = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    fs::write(path, format!("{text}\n")).map_err(|error| error.to_string())
}

fn set_hook_entries(value: &mut serde_json::Value, events: &[&str], command: &str) {
    if !value.is_object() {
        *value = serde_json::json!({});
    }
    let hooks = value
        .as_object_mut()
        .unwrap()
        .entry("hooks".to_string())
        .or_insert(serde_json::Value::Object(serde_json::Map::new()));
    if !hooks.is_object() {
        *hooks = serde_json::json!({});
    }
    let map = hooks.as_object_mut().unwrap();
    for event in events {
        let entry = serde_json::json!([
            { "matcher": "", "hooks": [{ "type": "command", "command": command }] }
        ]);
        map.insert(event.to_string(), entry);
    }
}

fn setup_claude_code() -> Result<(), String> {
    let path = claude_settings_path().ok_or_else(|| "no hay carpeta de usuario".to_string())?;
    let mut value = match fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text).unwrap_or(serde_json::json!({})),
        Err(_) => serde_json::json!({}),
    };
    let command = hook_script_command("claude-code");
    set_hook_entries(&mut value, &CLAUDE_EVENTS, &command);
    write_json_file(&path, &value)
}

fn setup_codex() -> Result<(), String> {
    let path = codex_hooks_path().ok_or_else(|| "no hay carpeta de usuario".to_string())?;
    let mut value = match fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text).unwrap_or(serde_json::json!({})),
        Err(_) => serde_json::json!({}),
    };
    let command = hook_script_command("codex");
    set_hook_entries(&mut value, &CODEX_EVENTS, &command);
    write_json_file(&path, &value)
}

fn opencode_plugin_source() -> String {
    r#"import fs from "node:fs";
import path from "node:path";
const base = process.env.APPDATA
  ? path.join(process.env.APPDATA, "Yelmo", "agent-events")
  : path.join(process.env.HOME || process.cwd(), ".config", "Yelmo", "agent-events");
const agent = "opencode";
function write(event, sessionId, cwd) {
  fs.mkdirSync(base, { recursive: true });
  const safe = String(sessionId).replace(/[^A-Za-z0-9_.-]/g, "_");
  const file = path.join(base, agent + "-" + safe + ".json");
  fs.writeFileSync(file, JSON.stringify({ agent, event, sessionId, cwd, message: null, timestamp: Date.now() / 1000 | 0 }));
}
export const YelmoAgents = async (ctx) => ({
  event: async ({ event }) => {
    const e = event && (event.type ? event : event.event);
    if (!e) return;
    const type = e.type || e.event;
    const props = e.properties || {};
    const sessionId = props.sessionID || props.session_id || "unknown";
    const cwd = props.cwd || process.cwd();
    write(type, sessionId, cwd);
  },
});
"#.to_string()
}

fn write_hook_script() -> Result<(), String> {
    let path = hook_script_path().ok_or_else(|| "no hay carpeta de configuración".to_string())?;
    debug_log(&format!("write_hook_script start path={}", path.display()));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("no se pudo crear el directorio de gancho: {error}"))?;
    }
    let source = if cfg!(windows) {
        powershell_script()
    } else {
        bash_script()
    };
    let result = fs::write(&path, source);
    debug_log(&format!("write_hook_script result={:?} exists={}", result.as_ref().map(|_| ()).map_err(|e| e.to_string()), path.exists()));
    if let Ok(entries) = fs::read_dir(path.parent().unwrap()) {
        let names: Vec<String> = entries.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        debug_log(&format!("hooks dir listing={:?}", names));
    }
    if path.exists() {
        if let Some(dir) = app_dir() {
            let _ = fs::copy(&path, dir.join("debug-hook-copy.ps1"));
        }
    }
    result.map_err(|error| format!("no se pudo escribir el script de gancho: {error}"))
}

// ---------- setup / teardown ----------

fn setup_agent(_app: &AppHandle, agent: &str) -> Result<(), String> {
    debug_log(&format!("setup_agent start {agent}"));
    for path in managed_files(agent) {
        if path.exists() {
            let _ = fs::copy(&path, backup_path(&path));
        }
    }
    match agent {
        "claude-code" => setup_claude_code()?,
        "codex" => setup_codex()?,
        "opencode" => {
            let path = opencode_plugin_path()
                .ok_or_else(|| "no hay carpeta de OpenCode".to_string())?;
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            }
            fs::write(&path, opencode_plugin_source())
                .map_err(|error| format!("no se pudo escribir el plugin de OpenCode: {error}"))?;
        }
        _ => {}
    }
    if matches!(agent, "claude-code" | "codex") {
        write_hook_script()?;
    }
    debug_log(&format!("setup_agent done {agent}"));
    Ok(())
}

fn teardown_agent(agent: &str) {
    debug_log(&format!("teardown_agent {agent}"));
    for path in managed_files(agent) {
        restore_file(&path);
    }
    let others = active_agents();
    if matches!(agent, "claude-code" | "codex")
        && !others
            .iter()
            .any(|id| id == "claude-code" || id == "codex")
    {
        if let Some(path) = hook_script_path() {
            let _ = fs::remove_file(&path);
        }
    }
}

fn active_agents() -> HashSet<String> {
    static ACTIVE: std::sync::LazyLock<Mutex<HashSet<String>>> =
        std::sync::LazyLock::new(|| Mutex::new(HashSet::new()));
    lock(&ACTIVE).clone()
}

fn set_active(agent: &str, active: bool) {
    static ACTIVE: std::sync::LazyLock<Mutex<HashSet<String>>> =
        std::sync::LazyLock::new(|| Mutex::new(HashSet::new()));
    let mut set = lock(&ACTIVE);
    if active {
        set.insert(agent.to_string());
    } else {
        set.remove(agent);
    }
}

pub fn sync(app: &AppHandle, agents: &crate::config::AgentsConfig) {
    debug_log(&format!("sync enabled={} opencode={} claude={} codex={}", agents.enabled, agents.open_code, agents.claude_code, agents.codex));
    for id in AGENT_IDS {
        if agents.is_enabled(id) {
            if !active_agents().contains(id) {
                if let Err(error) = setup_agent(app, id) {
                    eprintln!("No se pudo activar el agente {id}: {error}");
                } else {
                    set_active(id, true);
                }
            }
        } else if active_agents().contains(id) || managed_files(id).iter().any(|path| path.exists()) {
            teardown_agent(id);
            set_active(id, false);
        }
    }
    let center = app.state::<AgentCenter>().inner();
    let mut enabled = HashSet::new();
    for id in AGENT_IDS {
        if !agents.is_enabled(id) {
            center.remove_agent(&id);
        } else {
            enabled.insert(id.to_string());
        }
    }
    prune_event_files(&enabled);
}

fn prune_event_files(allowed: &HashSet<String>) {
    if let Some(dir) = events_dir() {
        let Ok(entries) = fs::read_dir(&dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() || path.extension().map_or(true, |ext| ext != "json") {
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let Ok(event) = serde_json::from_str::<RawEvent>(&text) else {
                continue;
            };
            if !allowed.contains(&event.agent) {
                let _ = fs::remove_file(&path);
            }
        }
    }
}

// ---------- monitor ----------

pub fn start_monitor(app: &AppHandle) {
    let center = Arc::new(AgentCenter::new());
    let handle = app.app_handle().clone();
    let dir = events_dir();
    let center_clone = Arc::clone(&center);
    thread::spawn(move || {
        let mut last: Option<Vec<AgentSession>> = None;
        loop {
            thread::sleep(Duration::from_millis(500));
            if let Some(dir) = &dir {
                center_clone.refresh(dir);
            }
            let snapshot = center_clone.snapshot();
            if last.as_deref() != Some(&snapshot) {
                let payload = serde_json::json!({ "sessions": snapshot });
                let _ = handle.emit("agents-updated", payload);
                last = Some(snapshot);
            }
        }
    });
    app.manage(center);
}

// ---------- comandos IPC ----------

#[derive(Debug, Clone, Serialize)]
pub struct AgentInfo {
    pub id: String,
    pub enabled: bool,
}

#[tauri::command]
pub fn list_agents(state: State<crate::config::ConfigState>) -> Vec<AgentInfo> {
    let config = state.get();
    AGENT_IDS.iter()
        .map(|id| AgentInfo {
            id: id.to_string(),
            enabled: config.agents.is_enabled(id),
        })
        .collect()
}

#[tauri::command]
pub fn agent_states(state: State<AgentCenter>) -> Vec<AgentSession> {
    state.inner().snapshot()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapea_eventos() {
        assert_eq!(state_from_event("SessionStart"), "active");
        assert_eq!(state_from_event("UserPromptSubmit"), "working");
        assert_eq!(state_from_event("PreToolUse"), "working");
        assert_eq!(state_from_event("PermissionRequest"), "waiting_permission");
        assert_eq!(state_from_event("Stop"), "finished");
        assert_eq!(state_from_event("session.idle"), "finished");
        assert_eq!(state_from_event("session.error"), "error");
    }

    #[test]
    fn parsea_evento_crudo() {
        let event: RawEvent = serde_json::from_str(
            r#"{"agent":"codex","event":"Stop","session_id":"s1","cwd":"/tmp"}"#,
        )
        .unwrap();
        assert_eq!(event.agent, "codex");
        assert_eq!(event.session_id, "s1");
        assert_eq!(event.event, "Stop");
    }

    #[test]
    fn solo_agentes_conocidos() {
        assert!(is_known_agent("opencode"));
        assert!(is_known_agent("claude-code"));
        assert!(is_known_agent("codex"));
        assert!(!is_known_agent("desconocido"));
    }
}
