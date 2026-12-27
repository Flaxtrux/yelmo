<script lang="ts">
  import { onMount } from 'svelte';
  import reposoUrl from '../../tema-caballero/sprites/reposo.png';

  let canvas: HTMLCanvasElement;

  onMount(async () => {
    const image = new Image();
    image.src = reposoUrl;
    await image.decode();
    const context = canvas.getContext('2d');
    if (!context) return;
    context.imageSmoothingEnabled = false;
    context.clearRect(0, 0, 32, 32);
    context.drawImage(image, 0, 0, 32, 32, 0, 0, 32, 32);
  });
</script>

<canvas bind:this={canvas} width="32" height="32" aria-hidden="true"></canvas>

<style>
  canvas {
    display: block;
    flex: none;
    width: calc(32 * var(--u));
    height: calc(32 * var(--u));
    image-rendering: pixelated;
  }
</style>
