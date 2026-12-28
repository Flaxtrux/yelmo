<script lang="ts">
  import play from '../../tema-caballero/iconos/play.svg?raw';
  import pause from '../../tema-caballero/iconos/pause.svg?raw';
  import forward from '../../tema-caballero/iconos/forward.svg?raw';
  import music from '../../tema-caballero/iconos/music.svg?raw';
  import volumeOn from '../../tema-caballero/iconos/volume-3.svg?raw';
  import volumeOff from '../../tema-caballero/iconos/volume-x.svg?raw';
  import sun from '../../tema-caballero/iconos/sun.svg?raw';
  import moon from '../../tema-caballero/iconos/moon.svg?raw';
  import sliders from '../../tema-caballero/iconos/sliders.svg?raw';

  type IconName =
    | 'play'
    | 'pause'
    | 'forward'
    | 'music'
    | 'volume'
    | 'mute'
    | 'sun'
    | 'moon'
    | 'sliders';

  const ICONS: Record<IconName, string> = {
    play,
    pause,
    forward,
    music,
    volume: volumeOn,
    mute: volumeOff,
    sun,
    moon,
    sliders,
  };

  let { name, size = 12 }: { name: IconName; size?: number } = $props();

  const markup = $derived(
    ICONS[name].replace('<svg', '<svg shape-rendering="crispEdges"'),
  );
</script>

<span
  class="icon"
  style="width: calc({size} * var(--u)); height: calc({size} * var(--u));"
  aria-hidden="true"
>{@html markup}</span>

<style>
  .icon {
    display: inline-flex;
    flex: none;
  }

  .icon :global(svg) {
    display: block;
    width: 100%;
    height: 100%;
  }
</style>
