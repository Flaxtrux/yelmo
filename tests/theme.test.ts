import { describe, expect, it } from 'vitest';
import { animationKey, cssVarName, themeDisplayName, type ThemeAnimation } from '../src/lib/theme';

describe('temas', () => {
  it('elige el nombre en el idioma pedido con alternativas', () => {
    const name = { en: 'Knight', es: 'Caballero' };
    expect(themeDisplayName({ id: 'caballero', name }, 'es')).toBe('Caballero');
    expect(themeDisplayName({ id: 'caballero', name }, 'fr')).toBe('Knight');
    expect(themeDisplayName({ id: 'caballero', name: { es: 'Caballero' } }, 'en')).toBe('Caballero');
    expect(themeDisplayName({ id: 'caballero', name: {} }, 'en')).toBe('caballero');
  });

  it('usa la animación pedida o cae a reposo', () => {
    const animations: Record<string, ThemeAnimation> = {
      reposo: { file: 'reposo.png', frames: 4, fps: 6 },
      musica: { file: 'musica.png', frames: 4, fps: 8 },
    };
    expect(animationKey(animations, 'musica')).toBe('musica');
    expect(animationKey(animations, 'error')).toBe('reposo');
    expect(animationKey({ otra: { file: 'otra.png', frames: 1, fps: 6 } }, 'reposo')).toBe('otra');
  });

  it('convierte claves de paleta a variables CSS', () => {
    expect(cssVarName('ink')).toBe('--color-ink');
    expect(cssVarName('redDark')).toBe('--color-red-dark');
  });
});
