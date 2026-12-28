import { describe, expect, it } from 'vitest';
import { MODULE_IDS, isModuleId, moveModule, type ModuleId } from '../src/lib/modules';
import {
  CLOSED_HEIGHT,
  MIXER_MAX_HEIGHT,
  OPEN_BORDER,
  OPEN_WIDTH,
  mixerHeight,
  moduleHeight,
  openHeight,
} from '../src/lib/layout';

describe('módulos', () => {
  it('reconoce solo los módulos conocidos', () => {
    for (const id of MODULE_IDS) {
      expect(isModuleId(id)).toBe(true);
    }
    expect(isModuleId('otro')).toBe(false);
  });

  it('mueve un módulo arriba y abajo sin salirse', () => {
    const order: ModuleId[] = ['music', 'quick-controls', 'mixer'];
    expect(moveModule(order, 'mixer', -1)).toEqual(['music', 'mixer', 'quick-controls']);
    expect(moveModule(order, 'music', 1)).toEqual(['quick-controls', 'music', 'mixer']);
    expect(moveModule(order, 'music', -1)).toEqual(order);
    expect(moveModule(order, 'mixer', 1)).toEqual(order);
    expect(order).toEqual(['music', 'quick-controls', 'mixer']);
  });
});

describe('tamaño del notch', () => {
  it('calcula la altura del mezclador con tope de filas', () => {
    expect(mixerHeight(0)).toBe(14);
    expect(mixerHeight(1)).toBe(14);
    expect(mixerHeight(2)).toBe(30);
    expect(mixerHeight(3)).toBe(MIXER_MAX_HEIGHT);
    expect(mixerHeight(12)).toBe(MIXER_MAX_HEIGHT);
  });

  it('calcula la altura abierta según módulos activos', () => {
    const context = { hasTrack: true, mixerCount: 2 };
    const all = openHeight(MODULE_IDS, { music: true, 'quick-controls': true, mixer: true }, context);
    expect(all).toBe(
      OPEN_BORDER +
        32 +
        (4 + moduleHeight('music', context)) +
        (4 + moduleHeight('quick-controls', context)) +
        (4 + moduleHeight('mixer', context)),
    );
    const withoutMixer = openHeight(
      MODULE_IDS,
      { music: true, 'quick-controls': true, mixer: false },
      context,
    );
    expect(withoutMixer).toBeLessThan(all);
    expect(openHeight([], {}, context)).toBe(OPEN_BORDER + 32);
    expect(CLOSED_HEIGHT).toBe(40);
    expect(OPEN_WIDTH).toBe(200);
  });

  it('encoge la música cuando no hay canción', () => {
    expect(moduleHeight('music', { hasTrack: false, mixerCount: 0 })).toBe(14);
    expect(moduleHeight('music', { hasTrack: true, mixerCount: 0 })).toBe(34);
  });
});
