<script lang="ts">
  import type { Language } from './config';
  import { translate } from './i18n';
  import { moduleState, setAppMuted, setAppVolume, type MixerApp } from './modules.svelte';
  import Icon from './Icon.svelte';

  let { language }: { language: Language } = $props();

  const t = (key: string) => translate(language, key);
  const apps = $derived(moduleState.mixer);
  let drafts = $state<Record<number, number>>({});

  function valueFor(app: MixerApp): number {
    return drafts[app.pid] ?? app.volume;
  }

  function previewVolume(pid: number, event: Event) {
    const value = Number((event.currentTarget as HTMLInputElement).value);
    drafts = { ...drafts, [pid]: value };
  }

  function commitVolume(pid: number, event: Event) {
    const value = Number((event.currentTarget as HTMLInputElement).value);
    drafts = { ...drafts, [pid]: value };
    void setAppVolume(pid, value)
      .then(() => {
        if (drafts[pid] === value) {
          const next = { ...drafts };
          delete next[pid];
          drafts = next;
        }
      })
      .catch((error) => console.error('No se pudo cambiar el volumen de la app', error));
  }

  function toggleMute(app: MixerApp) {
    void setAppMuted(app.pid, !app.muted).catch((error) =>
      console.error('No se pudo silenciar la app', error),
    );
  }
</script>

{#if apps.length === 0}
  <div class="idle">
    <Icon name="sliders" size={12} />
    <span>{t('notch.mixerNone')}</span>
  </div>
{:else}
  <div class="list">
    {#each apps as app (app.pid)}
      <div class="row">
        <span class="app-name" title={app.name}>{app.name}</span>
        <button
          type="button"
          class="mute"
          aria-pressed={app.muted}
          aria-label={`${t(app.muted ? 'notch.unmute' : 'notch.mute')} ${app.name}`}
          title={t(app.muted ? 'notch.unmute' : 'notch.mute')}
          onclick={() => toggleMute(app)}
        >
          <Icon name={app.muted ? 'mute' : 'volume'} size={12} />
        </button>
        <input
          class="pixel-range"
          type="range"
          min="0"
          max="100"
          step="1"
          value={valueFor(app)}
          aria-label={`${t('notch.volume')} ${app.name}`}
          oninput={(event) => previewVolume(app.pid, event)}
          onchange={(event) => commitVolume(app.pid, event)}
        />
        <span class="value">{valueFor(app)}</span>
      </div>
    {/each}
  </div>
{/if}

<style>
  .idle {
    display: flex;
    align-items: center;
    gap: calc(4 * var(--u));
    height: 100%;
    color: var(--color-muted, #646c82);
    font-size: calc(8 * var(--u));
    line-height: 1;
  }

  .list {
    display: flex;
    flex-direction: column;
    gap: calc(2 * var(--u));
    height: 100%;
    overflow-y: auto;
    scrollbar-width: thin;
    scrollbar-color: var(--color-muted, #646c82) transparent;
  }

  .list::-webkit-scrollbar {
    width: calc(1 * var(--u));
  }

  .list::-webkit-scrollbar-thumb {
    background: var(--color-muted, #646c82);
  }

  .row {
    display: flex;
    flex: none;
    align-items: center;
    gap: calc(3 * var(--u));
    height: calc(14 * var(--u));
  }

  .app-name {
    flex: none;
    width: calc(64 * var(--u));
    overflow: hidden;
    color: var(--color-light, #dfe4ee);
    font-size: calc(7 * var(--u));
    line-height: 1;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .mute {
    box-sizing: border-box;
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    width: calc(12 * var(--u));
    height: calc(12 * var(--u));
    padding: 0;
    border: calc(1 * var(--u)) solid transparent;
    background: transparent;
    color: var(--color-light, #dfe4ee);
    cursor: pointer;
  }

  .mute:hover {
    border-color: var(--color-muted, #646c82);
    background: var(--color-surface, #2b2e47);
  }

  .mute[aria-pressed='true'] {
    color: var(--color-accent, #e3b04b);
  }

  .mute:focus-visible {
    outline: calc(1 * var(--u)) solid var(--color-light, #dfe4ee);
    outline-offset: 0;
  }

  .value {
    flex: none;
    width: calc(18 * var(--u));
    color: var(--color-light, #dfe4ee);
    font-size: calc(7 * var(--u));
    line-height: 1;
    text-align: right;
  }
</style>
