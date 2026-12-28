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

  const patterns: Record<string, Array<[number, number]>> = {
    active: Array.from({ length: 256 }, (_, index) => [
      Math.floor(index / 16),
      index % 16,
    ]),
    working: Array.from({ length: 16 }, (_, index) => [index, index]),
    waiting_permission: Array.from({ length: 16 }, (_, index) => index).flatMap(
      (i): Array<[number, number]> => {
        const cells: Array<[number, number]> = [];
        if (i >= 2 && i <= 13) {
          cells.push([7, i], [8, i], [i, 7], [i, 8]);
        }
        return cells;
      },
    ),
    finished: [
      [0, 0],
      [1, 1],
      [2, 2],
      [2, 3],
      [3, 3],
    ],
    error: [
      [0, 0],
      [0, 15],
      [15, 0],
      [15, 15],
      [7, 8],
      [8, 7],
    ],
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
