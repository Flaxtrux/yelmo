<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { listen, type UnlistenFn } from '@tauri-apps/api/event';
  import { getConfig, type Config, type Language } from './lib/config';
  import { translate } from './lib/i18n';
  import Knight from './lib/Knight.svelte';
  import AgentIcon from './lib/AgentIcon.svelte';
  import type { Mood } from './lib/theme';
  import { applyTheme, themeState } from './lib/theme.svelte';
  import { loadAgents, subscribeAgents } from './lib/agents.svelte';

  type Phase = 'closed' | 'open' | 'closing';

  let phase = $state<Phase>('closed');
  let language = $state<Language>('en');
  let mood = $state<Mood>('reposo');
  const theme = $derived(themeState.current);

  const t = (key: string) => translate(language, key);

  function useTheme(id: string) {
    void applyTheme(id).catch((error) => console.error('No se pudo cargar el tema', error));
  }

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
      const offAgents = await subscribeAgents();
      if (disposed) {
        offAgents();
        return;
      }
      unlisteners.push(offAgents);
      const config = await getConfig();
      if (disposed) return;
      language = config.language;
      useTheme(config.theme);
      await loadAgents().catch((error) => {
        console.error('No se pudieron cargar los agentes', error);
      });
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
    <main class="notch closed" style="--notch: url('{theme.interfaceUrls.notch}')">
      <Knight state={mood} />
    </main>
  {:else}
    <main
      class={phase === 'closing' ? 'notch open closing' : 'notch open'}
      style="--notch: url('{theme.interfaceUrls.notch}')"
    >
      <Knight state={mood} />
      <div class="copy">
        <p class="title">{t('notch.ready')}</p>
        <p class="hint">{t('notch.hint')}</p>
      </div>
      <div class="agent">
        <AgentIcon />
      </div>
    </main>
  {/if}
{/if}

<style>
  .notch {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    height: calc(40 * var(--u));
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
  }

  .open {
    gap: calc(8 * var(--u));
    width: calc(160 * var(--u));
    padding: 0 calc(4 * var(--u));
    animation: slide-in 160ms steps(4, end) both;
  }

  .open.closing {
    animation: slide-out 120ms steps(3, end) both;
  }

  .copy {
    display: flex;
    flex-direction: column;
    gap: calc(2 * var(--u));
    min-width: 0;
  }

  .agent {
    flex: none;
    width: calc(16 * var(--u));
    height: calc(16 * var(--u));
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
