<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { listen, type UnlistenFn } from '@tauri-apps/api/event';
  import { getConfig, type Config, type Language } from './lib/config';
  import { translate } from './lib/i18n';
  import Knight from './lib/Knight.svelte';
  import notchUrl from '../tema-caballero/interfaz/notch.png';

  type Phase = 'closed' | 'open' | 'closing';

  let phase = $state<Phase>('closed');
  let language = $state<Language>('en');

  const t = (key: string) => translate(language, key);

  onMount(() => {
    const unlisteners: UnlistenFn[] = [];
    let disposed = false;

    async function subscribe() {
      const offPhase = await listen<{ phase: Phase }>('notch-phase', (event) => {
        phase = event.payload.phase;
      });
      const offConfig = await listen<Config>('config-changed', (event) => {
        language = event.payload.language;
      });
      if (disposed) {
        offPhase();
        offConfig();
        return;
      }
      unlisteners.push(offPhase, offConfig);
      language = (await getConfig()).language;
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

{#if phase === 'closed'}
  <main class="notch closed" style="--notch: url({notchUrl})">
    <Knight />
  </main>
{:else}
  <main
    class={phase === 'closing' ? 'notch open closing' : 'notch open'}
    style="--notch: url({notchUrl})"
  >
    <Knight />
    <div class="copy">
      <p class="title">{t('notch.ready')}</p>
      <p class="hint">{t('notch.hint')}</p>
    </div>
  </main>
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

  .title {
    margin: 0;
    font-size: calc(12 * var(--u));
    font-weight: 700;
    line-height: 1;
    white-space: nowrap;
    color: #dfe4ee;
  }

  .hint {
    margin: 0;
    font-size: calc(8 * var(--u));
    line-height: 1;
    white-space: nowrap;
    color: #e3b04b;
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
