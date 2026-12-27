export const FRAME_SIZE: [number, number] = [32, 32];

export const PALETTE_FALLBACK: Record<string, string> = {
  ink: '#1d1b29',
  surface: '#2b2e47',
  panel: '#3a3e5b',
  muted: '#646c82',
  steel: '#9aa3b5',
  light: '#dfe4ee',
  accent: '#e3b04b',
  red: '#c63d4f',
  redDark: '#8a2a40',
  boot: '#4a3530',
  blade: '#eef3fa',
  skin: '#e8b48c',
  hair: '#6b4632',
  stone: '#6d6866',
  glow: '#ffd86b',
};

export interface ThemeAnimation {
  file: string;
  frames: number;
  fps: number;
}

export interface ThemeFont {
  regular?: string | null;
  bold?: string | null;
}

export interface ThemeInterface {
  notch: string;
  panel: string;
  button: string;
  buttonPressed: string;
}

export interface Theme {
  id: string;
  name: Record<string, string>;
  author?: string;
  license?: string;
  frame: [number, number];
  palette: Record<string, string>;
  interface: ThemeInterface;
  font?: ThemeFont | null;
  animations: Record<string, ThemeAnimation>;
  wallpaper?: Record<string, string>;
}

export interface LoadedAnimation {
  image: HTMLImageElement;
  frames: number;
  fps: number;
}

export interface LoadedTheme {
  id: string;
  frame: [number, number];
  palette: Record<string, string>;
  interfaceUrls: ThemeInterface;
  animations: Record<string, LoadedAnimation>;
  urls: string[];
  faces: FontFace[];
}

export type Mood =
  | 'reposo'
  | 'trabajando'
  | 'permiso'
  | 'terminado'
  | 'error'
  | 'dormido'
  | 'musica';

export function themeDisplayName(theme: Pick<Theme, 'id' | 'name'>, language: string): string {
  return (
    theme.name[language] ||
    theme.name.en ||
    Object.values(theme.name).find((name) => name.trim() !== '') ||
    theme.id
  );
}

export function animationKey(
  animations: Record<string, unknown>,
  state: string,
): string {
  if (state in animations) {
    return state;
  }
  if ('reposo' in animations) {
    return 'reposo';
  }
  return Object.keys(animations)[0] ?? 'reposo';
}

export function cssVarName(key: string): string {
  return `--color-${key.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`)}`;
}
