import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

export interface MusicState {
  title: string;
  artist: string;
  album: string;
  playing: boolean;
  canPlay: boolean;
  canPause: boolean;
  canNext: boolean;
  canPrevious: boolean;
  cover: string | null;
}

export function emptyMusic(): MusicState {
  return {
    title: '',
    artist: '',
    album: '',
    playing: false,
    canPlay: false,
    canPause: false,
    canNext: false,
    canPrevious: false,
    cover: null,
  };
}

export interface QuickControls {
  volume: number | null;
  muted: boolean;
  brightness: number | null;
  focusSupported: boolean;
  focusActive: boolean;
}

export interface MixerApp {
  pid: number;
  name: string;
  volume: number;
  muted: boolean;
}

export const moduleState = $state<{
  music: MusicState;
  quick: QuickControls | null;
  mixer: MixerApp[];
}>({
  music: emptyMusic(),
  quick: null,
  mixer: [],
});

export type MusicAction = 'play' | 'pause' | 'toggle' | 'next' | 'previous';

export async function loadMusic(): Promise<MusicState> {
  moduleState.music = await invoke<MusicState>('music_state');
  return moduleState.music;
}

export async function controlMusic(action: MusicAction): Promise<void> {
  await invoke('music_control', { action });
}

export async function loadQuickControls(): Promise<QuickControls> {
  moduleState.quick = await invoke<QuickControls>('get_quick_controls');
  return moduleState.quick;
}

export async function setMasterVolume(volume: number): Promise<void> {
  moduleState.quick = await invoke<QuickControls>('set_master_volume', { volume });
}

export async function setMasterMuted(muted: boolean): Promise<void> {
  moduleState.quick = await invoke<QuickControls>('set_master_muted', { muted });
}

export async function setMonitorBrightness(brightness: number): Promise<void> {
  moduleState.quick = await invoke<QuickControls>('set_monitor_brightness', { brightness });
}

export async function toggleFocusSession(): Promise<void> {
  moduleState.quick = await invoke<QuickControls>('toggle_focus_session');
}

export async function loadMixer(): Promise<MixerApp[]> {
  moduleState.mixer = await invoke<MixerApp[]>('mixer_sessions');
  return moduleState.mixer;
}

export async function setAppVolume(pid: number, volume: number): Promise<void> {
  moduleState.mixer = await invoke<MixerApp[]>('set_app_volume', { pid, volume });
}

export async function setAppMuted(pid: number, muted: boolean): Promise<void> {
  moduleState.mixer = await invoke<MixerApp[]>('set_app_muted', { pid, muted });
}

export async function subscribeMusic(): Promise<UnlistenFn> {
  return listen<MusicState>('music-changed', (event) => {
    moduleState.music = event.payload;
  });
}
