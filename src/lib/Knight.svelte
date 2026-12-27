<script lang="ts">
  import { FRAME_SIZE, type Mood } from './theme';
  import { resolveAnimation, themeState } from './theme.svelte';

  let { state = 'reposo' }: { state?: Mood } = $props();
  let canvas: HTMLCanvasElement;
  const frame = $derived(themeState.current?.frame ?? FRAME_SIZE);

  $effect(() => {
    const theme = themeState.current;
    if (!theme || !canvas) return;
    const animation = resolveAnimation(theme, state);
    if (!animation) return;

    const width = theme.frame[0];
    const height = theme.frame[1];
    canvas.width = width;
    canvas.height = height;
    const context = canvas.getContext('2d');
    if (!context) return;
    context.imageSmoothingEnabled = false;

    let index = 0;
    let timer: number | undefined;
    let stopped = false;
    const draw = () => {
      context.clearRect(0, 0, width, height);
      context.drawImage(animation.image, index * width, 0, width, height, 0, 0, width, height);
    };
    draw();

    if (animation.frames > 1) {
      const delay = 1000 / animation.fps;
      const tick = () => {
        if (stopped) return;
        index = (index + 1) % animation.frames;
        draw();
        timer = window.setTimeout(tick, delay);
      };
      timer = window.setTimeout(tick, delay);
    }

    return () => {
      stopped = true;
      if (timer !== undefined) window.clearTimeout(timer);
    };
  });
</script>

<canvas
  bind:this={canvas}
  style="width: calc({frame[0]} * var(--u)); height: calc({frame[1]} * var(--u))"
  aria-hidden="true"
></canvas>

<style>
  canvas {
    display: block;
    flex: none;
    image-rendering: pixelated;
  }
</style>
