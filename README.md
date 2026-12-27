# Yelmo

A pixel-art notch for the desktop, with a knight that reacts to what happens on your PC. Windows 11 first; Linux later.

Yelmo is built with Tauri 2 (Rust backend and Svelte frontend) instead of Electron. The Windows installer is about 1.4 MB, there are no accounts or telemetry, and it makes no background connections.

## Installation

Download the installer from the latest GitHub Release and run it. The current build is unsigned, so Windows SmartScreen may show a warning.

## Status

Phase 1: hover-open notch with configurable delay, tray icon (settings, pause, quit) and settings window for language and open delay. Themes and modules are built phase by phase.

## Privacy

Yelmo has no accounts, no telemetry and makes no background network connections. Settings are stored in `%APPDATA%\Yelmo\config.json`.

## Themes

A theme is a folder of PNG files and a `theme.json` file. The first theme is the knight theme included in the repository; its format is documented inside its folder.

## Credits and license

Third-party assets are listed in `CREDITS.md`.

Code is licensed under MIT. Artwork is licensed under CC BY-SA 4.0.
