import { invoke } from '@tauri-apps/api/core';
import { MODULE_IDS, type ModuleId } from './modules';

export type Language = 'en' | 'es';

export interface Config {
  language: Language;
  hoverDelayMs: number;
  theme: string;
  agents: AgentsConfig;
  modules: ModulesConfig;
}

export interface AgentsConfig {
  enabled: boolean;
  openCode: boolean;
  claudeCode: boolean;
  codex: boolean;
}

export interface ModulesConfig {
  enabled: Record<ModuleId, boolean>;
  order: ModuleId[];
}

export function defaultModules(): ModulesConfig {
  return {
    enabled: { music: true, 'quick-controls': true, mixer: true },
    order: [...MODULE_IDS],
  };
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

export function setModuleEnabled(module: ModuleId, enabled: boolean): Promise<Config> {
  return invoke<Config>('set_module_enabled', { module, enabled });
}

export function setModuleOrder(order: ModuleId[]): Promise<Config> {
  return invoke<Config>('set_module_order', { order });
}
