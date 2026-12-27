import { invoke } from '@tauri-apps/api/core';

export type Language = 'en' | 'es';

export interface Config {
  language: Language;
  hoverDelayMs: number;
}

export function getConfig(): Promise<Config> {
  return invoke<Config>('get_config');
}

export function setLanguage(language: Language): Promise<Config> {
  return invoke<Config>('set_language', { language });
}

export function setHoverDelay(delayMs: number): Promise<Config> {
  return invoke<Config>('set_hover_delay', { delayMs });
}
