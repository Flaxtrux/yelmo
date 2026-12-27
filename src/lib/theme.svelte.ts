import { invoke } from '@tauri-apps/api/core';
import { tick } from 'svelte';
import {
  PALETTE_FALLBACK,
  animationKey,
  cssVarName,
  type LoadedAnimation,
  type LoadedTheme,
  type Mood,
  type Theme,
} from './theme';

export const themeState = $state<{
  available: Theme[];
  current: LoadedTheme | null;
}>({ available: [], current: null });

let activeRequest = 0;
let pendingId: string | null = null;
let pending: Promise<void> | null = null;
let appliedPaletteKeys = new Set<string>();

function mimeFor(path: string): string {
  if (path.endsWith('.png')) return 'image/png';
  if (path.endsWith('.woff2')) return 'font/woff2';
  if (path.endsWith('.woff')) return 'font/woff';
  if (path.endsWith('.ttf')) return 'font/ttf';
  return 'application/octet-stream';
}

async function fetchBytes(themeId: string, path: string): Promise<ArrayBuffer> {
  const raw = await invoke<ArrayBuffer | Uint8Array | number[]>('theme_asset', {
    themeId,
    path,
  });
  if (raw instanceof ArrayBuffer) {
    return raw;
  }
  if (raw instanceof Uint8Array) {
    return raw.buffer.slice(raw.byteOffset, raw.byteOffset + raw.byteLength) as ArrayBuffer;
  }
  return new Uint8Array(raw).buffer;
}

async function assetUrl(themeId: string, path: string, urls: string[]): Promise<string> {
  const bytes = await fetchBytes(themeId, path);
  const url = URL.createObjectURL(new Blob([bytes], { type: mimeFor(path) }));
  urls.push(url);
  return url;
}

async function loadFonts(
  theme: Theme,
  faces: FontFace[],
): Promise<string> {
  if (!theme.font || (!theme.font.regular && !theme.font.bold)) {
    return "'Pixelify Sans', sans-serif";
  }
  const family = `YelmoTheme-${theme.id}`;
  const entries: Array<[string, string | null | undefined]> = [
    ['400', theme.font.regular],
    ['700', theme.font.bold],
  ];
  for (const [weight, path] of entries) {
    if (!path) continue;
    try {
      const bytes = await fetchBytes(theme.id, path);
      const face = new FontFace(family, bytes, { weight });
      await face.load();
      document.fonts.add(face);
      faces.push(face);
    } catch (error) {
      console.error('No se pudo cargar la fuente del tema', error);
    }
  }
  if (faces.length === 0) {
    return "'Pixelify Sans', sans-serif";
  }
  return `'${family}', 'Pixelify Sans', sans-serif`;
}

function applyPalette(palette: Record<string, string>): void {
  const root = document.documentElement;
  const keys = new Set(Object.keys(palette));
  for (const key of appliedPaletteKeys) {
    if (!keys.has(key)) {
      root.style.removeProperty(cssVarName(key));
    }
  }
  for (const [key, value] of Object.entries(palette)) {
    root.style.setProperty(cssVarName(key), value);
  }
  appliedPaletteKeys = keys;
}

function cleanup(urls: string[], faces: FontFace[]): void {
  for (const face of faces) {
    document.fonts.delete(face);
  }
  for (const url of urls) {
    URL.revokeObjectURL(url);
  }
}

export async function loadThemes(): Promise<Theme[]> {
  const themes = await invoke<Theme[]>('list_themes');
  themeState.available = themes;
  return themes;
}

export function applyTheme(themeId: string): Promise<void> {
  if (themeState.current?.id === themeId) {
    return Promise.resolve();
  }
  if (pendingId === themeId && pending) {
    return pending;
  }
  const request = ++activeRequest;
  pendingId = themeId;
  const current = loadTheme(themeId, request).finally(() => {
    if (request === activeRequest) {
      pending = null;
      pendingId = null;
    }
  });
  pending = current;
  return current;
}

async function loadTheme(themeId: string, request: number): Promise<void> {
  let themes = themeState.available;
  if (!themes.some((theme) => theme.id === themeId)) {
    themes = await loadThemes();
  }
  if (request !== activeRequest) {
    return;
  }
  const manifest =
    themes.find((theme) => theme.id === themeId) ??
    themes.find((theme) => theme.id === 'caballero') ??
    themes[0];
  if (!manifest) {
    throw new Error('No hay temas disponibles');
  }

  const urls: string[] = [];
  const faces: FontFace[] = [];
  try {
    const [notch, panel, button, buttonPressed] = await Promise.all([
      assetUrl(manifest.id, manifest.interface.notch, urls),
      assetUrl(manifest.id, manifest.interface.panel, urls),
      assetUrl(manifest.id, manifest.interface.button, urls),
      assetUrl(manifest.id, manifest.interface.buttonPressed, urls),
    ]);

    const animationEntries = await Promise.all(
      Object.entries(manifest.animations).map(async ([name, animation]) => {
        const url = await assetUrl(manifest.id, animation.file, urls);
        const image = new Image();
        image.src = url;
        await image.decode();
        return [
          name,
          { image, frames: animation.frames, fps: animation.fps } as LoadedAnimation,
        ] as const;
      }),
    );

    const fontStack = await loadFonts(manifest, faces);
    if (request !== activeRequest) {
      cleanup(urls, faces);
      return;
    }

    const palette = { ...PALETTE_FALLBACK, ...manifest.palette };
    const loaded: LoadedTheme = {
      id: manifest.id,
      frame: manifest.frame,
      palette,
      interfaceUrls: { notch, panel, button, buttonPressed },
      animations: Object.fromEntries(animationEntries),
      urls,
      faces,
    };

    const previous = themeState.current;
    applyPalette(palette);
    document.documentElement.style.setProperty('--font-family', fontStack);
    document.documentElement.dataset.theme = manifest.id;
    themeState.current = loaded;
    if (previous) {
      void tick().then(() => cleanup(previous.urls, previous.faces));
    }
  } catch (error) {
    cleanup(urls, faces);
    throw error;
  }
}

export function resolveAnimation(
  theme: LoadedTheme,
  state: Mood | string,
): LoadedAnimation | undefined {
  return theme.animations[animationKey(theme.animations, state)];
}
