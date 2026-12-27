import { describe, expect, it } from 'vitest';
import en from '../locales/en.json';
import es from '../locales/es.json';

function leafKeys(value: unknown, prefix = ''): string[] {
  if (typeof value !== 'object' || value === null) {
    return [prefix];
  }
  return Object.entries(value).flatMap(([key, nested]) =>
    leafKeys(nested, prefix ? `${prefix}.${key}` : key),
  );
}

function emptyLeaves(value: unknown): string[] {
  if (typeof value === 'string') {
    return value.trim() === '' ? [''] : [];
  }
  if (typeof value !== 'object' || value === null) {
    return [''];
  }
  return Object.values(value).flatMap((nested) => emptyLeaves(nested));
}

describe('locales', () => {
  it('tiene las mismas claves en inglés y en español', () => {
    expect(leafKeys(es).sort()).toEqual(leafKeys(en).sort());
  });

  it('no tiene textos vacíos', () => {
    expect(emptyLeaves(en)).toEqual([]);
    expect(emptyLeaves(es)).toEqual([]);
  });
});
