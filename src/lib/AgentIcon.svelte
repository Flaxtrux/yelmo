<script lang="ts">
  import { agentState } from './agents.svelte';

  let canvas: HTMLCanvasElement;

  const priority: Record<string, number> = {
    waiting_permission: 4,
    error: 3,
    working: 2,
    active: 1,
    finished: 0,
  };

  const allCells = Array.from(
    { length: 256 },
    (_, index): [number, number] => [Math.floor(index / 16), index % 16],
  );

  function symmetricCells(predicate: (dx: number, dy: number) => boolean): Array<[number, number]> {
    return allCells.filter(([x, y]) => predicate(2 * x - 15, 2 * y - 15));
  }

  const patterns: Record<string, Array<[number, number]>> = {
    active: allCells,
    working: symmetricCells((dx, dy) => Math.abs(dx) + Math.abs(dy) === 14),
    waiting_permission: symmetricCells(
      (dx, dy) =>
        (Math.abs(dx) === 1 && Math.abs(dy) <= 11) ||
        (Math.abs(dy) === 1 && Math.abs(dx) <= 11),
    ),
    finished: symmetricCells((dx, dy) => {
      const radius = dx * dx + dy * dy;
      return radius >= 65 && radius <= 169;
    }),
    error: symmetricCells((dx, dy) => Math.abs(dx) === Math.abs(dy)),
  };

  $effect(() => {
    const sessions = agentState.sessions;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    let worst: string | null = null;
    for (const session of sessions) {
      const score = priority[session.state] ?? 0;
      if (!worst || score > (priority[worst] ?? 0)) {
        worst = session.state;
      }
    }
    ctx.clearRect(0, 0, 16, 16);
    if (!worst) return;
    ctx.fillStyle =
      getComputedStyle(document.documentElement).getPropertyValue('--color-light').trim() ||
      '#dfe4ee';
    const cells = patterns[worst] ?? patterns.active;
    for (const [x, y] of cells) {
      ctx.fillRect(x, y, 1, 1);
    }
  });
</script>

<canvas bind:this={canvas} width="16" height="16" style="width: calc(16 * var(--u)); height: calc(16 * var(--u));"></canvas>

<style>
  canvas {
    image-rendering: pixelated;
  }
</style>
