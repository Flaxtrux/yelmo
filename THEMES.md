# Themes

A theme is a folder with a `theme.json` file and PNG assets. Yelmo reads it at runtime, so adding a theme does not require recompiling the app.

## Where themes live

- Built-in themes are bundled in `themes/<folder>/` inside the app; the first one lives in `tema-caballero/` in this repository.
- Your own themes go in `%APPDATA%\Yelmo\themes\<folder>\` on Windows, or `$XDG_CONFIG_HOME/Yelmo/themes/<folder>/` (default `~/.config/Yelmo/themes/<folder>/`) on Linux.
- If two themes share the same `id`, the one in your themes folder replaces the bundled one.

Settings lists every valid theme and switches between them without restarting. Invalid folders are ignored.

## `theme.json`

```json
{
  "id": "caballero",
  "name": { "en": "Knight", "es": "Caballero" },
  "author": "Yelmo",
  "license": "CC-BY-SA-4.0",
  "frame": [32, 32],
  "palette": {
    "ink": "#1d1b29",
    "light": "#dfe4ee",
    "accent": "#e3b04b"
  },
  "interface": {
    "notch": "interfaz/notch.png",
    "panel": "interfaz/panel.png",
    "button": "interfaz/boton.png",
    "buttonPressed": "interfaz/boton-pulsado.png"
  },
  "font": {
    "regular": "fuente/pixelify-sans-latin-400-normal.woff2",
    "bold": "fuente/pixelify-sans-latin-700-normal.woff2"
  },
  "animations": {
    "reposo": { "file": "sprites/reposo.png", "frames": 4, "fps": 6 }
  },
  "wallpaper": {
    "manana": "fondo/manana-1920x1080.png",
    "tarde": "fondo/tarde-1920x1080.png",
    "noche": "fondo/noche-1920x1080.png"
  }
}
```

- `id`: lowercase letters, digits and `-`; used in `config.json`.
- `name`: names by language. `en` and `es` are used by the app; other languages fall back to `en` and then `id`.
- `author`, `license`: optional credits.
- `frame`: sprite frame size. Must be `[32, 32]`.
- `palette`: up to 16 `#rrggbb` colours. `ink` (window background), `light` (text) and `accent` (highlight) are required. Every colour is available to the interface as `--color-<name>` (camelCase keys become kebab-case, e.g. `redDark` → `--color-red-dark`).
- `interface`: four 24×24 PNGs used as 9-slice borders. The notch uses a 4 px slice; panel and buttons use an 8 px slice. Defaults to the paths shown above if omitted.
- `font`: optional regular and bold WOFF2 files, loaded at runtime. Paths are optional individually.
- `animations`: at least `reposo`. Each entry is a horizontal strip of `frames` frames of `frame` size, at 6 to 12 fps. Expected keys:
  - `reposo`: idle
  - `trabajando`: working (sharpening the sword in the knight theme)
  - `permiso`: waiting for permission (holding a banner)
  - `terminado`: finished (celebrating)
  - `error`: error (helmet falling off)
  - `dormido`: paused / sleeping
  - `musica`: playing music
  Missing keys fall back to `reposo`.
- `wallpaper`: optional paths by time of day (`manana`, `tarde`, `noche`).

All paths are relative to the theme folder. Files outside the folder are rejected. Scaling is always by integer pixel multiples without smoothing.
