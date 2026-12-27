import en from '../../locales/en.json';
import es from '../../locales/es.json';
import type { Language } from './config';

const messages: Record<Language, unknown> = { en, es };

export function translate(language: Language, key: string): string {
  let value: unknown = messages[language];
  for (const part of key.split('.')) {
    if (typeof value !== 'object' || value === null || !(part in value)) {
      throw new Error(`Falta la clave ${language}.${key}`);
    }
    value = (value as Record<string, unknown>)[part];
  }
  if (typeof value !== 'string') {
    throw new Error(`La clave ${language}.${key} no es texto`);
  }
  return value;
}
