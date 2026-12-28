export const MODULE_IDS = ['music', 'quick-controls', 'mixer'] as const;

export type ModuleId = (typeof MODULE_IDS)[number];

export const MODULE_LABEL_KEYS: Record<ModuleId, string> = {
  music: 'modules.music',
  'quick-controls': 'modules.quickControls',
  mixer: 'modules.mixer',
};

export function isModuleId(value: string): value is ModuleId {
  return (MODULE_IDS as readonly string[]).includes(value);
}

export function moveModule(
  order: readonly ModuleId[],
  id: ModuleId,
  delta: -1 | 1,
): ModuleId[] {
  const index = order.indexOf(id);
  if (index < 0) {
    return [...order];
  }
  const target = index + delta;
  if (target < 0 || target >= order.length) {
    return [...order];
  }
  const next = [...order];
  [next[index], next[target]] = [next[target], next[index]];
  return next;
}
