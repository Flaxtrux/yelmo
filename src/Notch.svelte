<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { listen, type UnlistenFn } from '@tauri-apps/api/event';
  import { defaultModules, getConfig, type Config, type Language, type ModulesConfig } from './lib/config';
  import {
    CLOSED_HEIGHT,
    CLOSED_TRACK_WIDTH,
    CLOSED_WIDTH,
    OPEN_WIDTH,
    moduleHeight,
    openHeight,
  } from './lib/layout';
  import { translate } from './lib/i18n';
  import Knight from './lib/Knight.svelte';
  import AgentIcon from './lib/AgentIcon.svelte';
  import MusicModule from './lib/MusicModule.svelte';
  import QuickControls from './lib/QuickControls.svelte';
  import MixerModule from './lib/MixerModule.svelte';
  import type { Mood } from './lib/theme';
  import { applyTheme, themeState } from './lib/theme.svelte';
  import { loadAgents, subscribeAgents } from './lib/agents.svelte';
  import {
    loadMixer,
    loadMusic,
    loadQuickControls,
    moduleState,
    subscribeMusic,
  } from './lib/modules.svelte';

  type Phase = 'closed' | 'open' | 'closing';

  let phase = $state<Phase>('closed');
  let language = $state<Language>('en');
  let mood = $state<Mood>('reposo');
  let modules = $state<ModulesConfig>(defaultModules());
  const theme = $derived(themeState.current);
  const music = $derived(moduleState.music);
  const hasTrack = $derived(music.title.trim() !== '' || music.artist.trim() !== '');
  const musicEnabled = $derived(modules.enabled.music === true);
  const showTrack = $derived(musicEnabled && hasTrack);
  const context = $derived({
    hasTrack,
    mixerCount: moduleState.mixer.length,
  });
  const height = $derived(openHeight(modules.order, modules.enabled, context));
  const enabledOrder = $derived(modules.order.filter((id) => modules.enabled[id]));
  const closedWidth = $derived(showTrack ? CLOSED_TRACK_WIDTH : CLOSED_WIDTH);
  const knightMood = $derived<Mood>(
    mood === 'dormido' ? 'dormido' : musicEnabled && music.playing ? 'musica' : mood,
  );

  const t = (key: string) => translate(language, key);

  function useTheme(id: string) {
    void applyTheme(id).catch((error) => console.error('No se pudo cargar el tema', error));
  }

  let lastSize = '';
  $effect(() => {
    const open = phase !== 'closed';
    const width = open ? OPEN_WIDTH : closedWidth;
    const targetHeight = open ? height : CLOSED_HEIGHT;
    const key = `${open}:${width}x${targetHeight}`;
    if (key === lastSize) {
      return;
    }
    lastSize = key;
    void invoke('notch_resize', { width, height: targetHeight, open }).catch((error) =>
      console.error('No se pudo ajustar el notch', error),
    );
  });

  $effect(() => {
    if (phase !== 'open') {
      return;
    }
    if (modules.enabled['quick-controls']) {
      void loadQuickControls().catch((error) =>
        console.error('No se pudieron leer los controles', error),
      );
    }
    if (modules.enabled.mixer) {
      void loadMixer().catch((error) =>
        console.error('No se pudo leer el mezclador', error),
      );
      const timer = window.setInterval(() => {
        void loadMixer().catch(() => {});
      }, 3000);
      return () => window.clearInterval(timer);
    }
  });

  onMount(() => {
    const unlisteners: UnlistenFn[] = [];
    let disposed = false;

    async function subscribe() {
      const offs = await Promise.all([
        listen<{ phase: Phase }>('notch-phase', (event) => {
          phase = event.payload.phase;
        }),
        listen<Config>('config-changed', (event) => {
          language = event.payload.language;
          modules = event.payload.modules;
          useTheme(event.payload.theme);
        }),
        listen<{ state: Mood }>('knight-state', (event) => {
          mood = event.payload.state;
        }),
      ]);
      if (disposed) {
        offs.forEach((off) => off());
        return;
      }
      unlisteners.push(...offs);
      const offMusic = await subscribeMusic();
      if (disposed) {
        offMusic();
        return;
      }
      unlisteners.push(offMusic);
      const offAgents = await subscribeAgents();
      if (disposed) {
        offAgents();
        return;
      }
      unlisteners.push(offAgents);
      const config = await getConfig();
      if (disposed) return;
      language = config.language;
      modules = config.modules;
      useTheme(config.theme);
      await Promise.all([
        loadMusic().catch((error) => console.error('No se pudo leer la música', error)),
        loadAgents().catch((error) => console.error('No se pudieron cargar los agentes', error)),
      ]);
    }

    void subscribe();

    const enter = () => void invoke('notch_hover', { hovered: true });
    const leave = () => void invoke('notch_hover', { hovered: false });
    document.documentElement.addEventListener('pointerenter', enter);
    document.documentElement.addEventListener('pointerleave', leave);

    return () => {
      disposed = true;
      document.documentElement.removeEventListener('pointerenter', enter);
      document.documentElement.removeEventListener('pointerleave', leave);
      unlisteners.forEach((off) => off());
    };
  });
</script>

{#if theme}
  {#if phase === 'closed'}
    <main
      class={showTrack ? 'notch closed track' : 'notch closed'}
      style="--notch: url('{theme.interfaceUrls.notch}')"
    >
      <Knight state={knightMood} />
      {#if showTrack}
        <div class="track-info">
          <p class="track-title" title={music.title}>{music.title || music.artist}</p>
          {#if music.artist || music.album}
            <p class="track-artist" title={music.artist || music.album}>
              {music.artist || music.album}
            </p>
          {/if}
        </div>
      {/if}
    </main>
  {:else}
    <main
      class={phase === 'closing' ? 'notch open closing' : 'notch open'}
      style="--notch: url('{theme.interfaceUrls.notch}'); --open-height: {height}"
    >
      <header class="head">
        <Knight state={knightMood} />
        <div class="copy">
          <p class="title">{t('notch.ready')}</p>
          <p class="hint">{t('notch.hint')}</p>
        </div>
        <div class="agent">
          <AgentIcon />
        </div>
      </header>
      {#each enabledOrder as id (id)}
        <section class="module" style="height: calc({moduleHeight(id, context)} * var(--u))">
          {#if id === 'music'}
            <MusicModule {language} />
          {:else if id === 'quick-controls'}
            <QuickControls {language} />
          {:else if id === 'mixer'}
            <MixerModule {language} />
          {/if}
        </section>
      {/each}
    </main>
  {/if}
{/if}

<style>
  .notch {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    margin: 0;
    border-style: solid;
    border-color: transparent;
    border-width: calc(4 * var(--u));
    border-image-source: var(--notch);
    border-image-slice: 4 fill;
    border-image-width: calc(4 * var(--u));
    border-image-repeat: stretch;
    image-rendering: pixelated;
    background: transparent;
  }

  .closed {
    justify-content: center;
    width: calc(40 * var(--u));
    height: calc(40 * var(--u));
  }

  .closed.track {
    justify-content: flex-start;
    gap: calc(4 * var(--u));
    width: calc(116 * var(--u));
    padding: 0 calc(4 * var(--u));
  }

  .track-info {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: calc(2 * var(--u));
    min-width: 0;
  }

  .track-title {
    margin: 0;
    overflow: hidden;
    color: var(--color-light, #dfe4ee);
    font-size: calc(8 * var(--u));
    font-weight: 700;
    line-height: 1;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .track-artist {
    margin: 0;
    overflow: hidden;
    color: var(--color-muted, #646c82);
    font-size: calc(7 * var(--u));
    line-height: 1;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .open {
    flex-direction: column;
    align-items: stretch;
    width: calc(200 * var(--u));
    height: calc(var(--open-height) * var(--u));
    padding: 0 calc(4 * var(--u));
    animation: slide-in 160ms steps(4, end) both;
  }

  .open.closing {
    animation: slide-out 120ms steps(3, end) both;
  }

  .head {
    display: flex;
    flex: none;
    align-items: center;
    gap: calc(8 * var(--u));
    height: calc(32 * var(--u));
  }

  .copy {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: calc(2 * var(--u));
    min-width: 0;
  }

  .agent {
    flex: none;
    width: calc(16 * var(--u));
    height: calc(16 * var(--u));
  }

  .module {
    flex: none;
    min-height: 0;
    margin-top: calc(4 * var(--u));
  }

  .title {
    margin: 0;
    font-size: calc(12 * var(--u));
    font-weight: 700;
    line-height: 1;
    white-space: nowrap;
    color: var(--color-light, #dfe4ee);
  }

  .hint {
    margin: 0;
    font-size: calc(8 * var(--u));
    line-height: 1;
    white-space: nowrap;
    color: var(--color-accent, #e3b04b);
  }

  @keyframes slide-in {
    from {
      transform: translateY(-100%);
    }
    to {
      transform: translateY(0);
    }
  }

  @keyframes slide-out {
    from {
      transform: translateY(0);
    }
    to {
      transform: translateY(-100%);
    }
  }
</style>
