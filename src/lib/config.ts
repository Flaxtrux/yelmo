import { invoke } from '@tauri-apps/api/core';

export type Language = 'en' | 'es';

export interface Config {
  language: Language;
  hoverDelayMs: number;
  theme: string;
  agents: AgentsConfig;
}

export interface AgentsConfig {
  enabled: boolean;
  openCode: boolean;
  claudeCode: boolean;
  codex: boolean;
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

export function setTheme(theme: string): Promise<Config> {
  return invoke<Config>('set_theme', { theme });
}
