# Yelmo

A pixel-art notch for the desktop, with a knight that reacts to what happens on your PC. Windows 11 first; Linux later.

Yelmo is built with Tauri 2 (Rust backend and Svelte frontend) instead of Electron. The Windows installer is about 1.4 MB, there are no accounts or telemetry, and it makes no background connections.

## Installation

Download the installer from the latest GitHub Release and run it. The current build is unsigned, so Windows SmartScreen may show a warning.

## Status

Phase 2: hover-open notch with configurable delay, tray icon, settings window (language, theme, open delay), knight animations and a theme system that switches frames, palette, font and interface without restarting. Phase 3 core: AI agent integration is off by default; in Settings there is a general switch and one per agent (OpenCode, Claude Code, Codex CLI). Activating an agent adds its hook configuration (for example `%USERPROFILE%\.claude\settings.json` or `%USERPROFILE%\.codex\hooks.json`) and a hook script; events reach Yelmo through event files in `%APPDATA%\Yelmo\agent-events\`, and the notch shows a pixel icon with the worst agent state.

## Privacy

Yelmo has no accounts, no telemetry and makes no background network connections. Settings are stored in `%APPDATA%\Yelmo\config.json`.

## Themes

A theme is a folder of PNG files and a `theme.json` file. The first theme is the knight theme in `tema-caballero/`. See `THEMES.md` for the format and how to install your own themes.

## Credits and license

Third-party assets are listed in `CREDITS.md`.

Code is licensed under MIT. Artwork is licensed under CC BY-SA 4.0.
