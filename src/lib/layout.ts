import type { ModuleId } from './modules';

export const CLOSED_WIDTH = 40;
export const CLOSED_TRACK_WIDTH = 116;
export const CLOSED_HEIGHT = 40;

export const OPEN_WIDTH = 200;
export const OPEN_BORDER = 8;
export const HEADER_HEIGHT = 32;
export const SECTION_GAP = 4;

export const MUSIC_IDLE_HEIGHT = 14;
export const MUSIC_PLAYING_HEIGHT = 34;
export const QUICK_HEIGHT = 46;

export const MIXER_IDLE_HEIGHT = 14;
export const MIXER_ROW_HEIGHT = 14;
export const MIXER_ROW_GAP = 2;
export const MIXER_MAX_ROWS = 3;
export const MIXER_MAX_HEIGHT =
  MIXER_MAX_ROWS * MIXER_ROW_HEIGHT + (MIXER_MAX_ROWS - 1) * MIXER_ROW_GAP;

export interface LayoutContext {
  hasTrack: boolean;
  mixerCount: number;
}

export function mixerHeight(count: number): number {
  const rows = Math.min(Math.max(count, 0), MIXER_MAX_ROWS);
  if (rows === 0) {
    return MIXER_IDLE_HEIGHT;
  }
  return rows * MIXER_ROW_HEIGHT + (rows - 1) * MIXER_ROW_GAP;
}

export function moduleHeight(id: ModuleId, context: LayoutContext): number {
  if (id === 'music') {
    return context.hasTrack ? MUSIC_PLAYING_HEIGHT : MUSIC_IDLE_HEIGHT;
  }
  if (id === 'quick-controls') {
    return QUICK_HEIGHT;
  }
  return mixerHeight(context.mixerCount);
}

export function openHeight(
  order: readonly ModuleId[],
  enabled: Record<string, boolean>,
  context: LayoutContext,
): number {
  let height = OPEN_BORDER + HEADER_HEIGHT;
  for (const id of order) {
    if (!enabled[id]) {
      continue;
    }
    height += SECTION_GAP + moduleHeight(id, context);
  }
  return height;
}
