<script lang="ts">
  import type { Language } from './config';
  import { translate } from './i18n';
  import {
    moduleState,
    setMasterMuted,
    setMasterVolume,
    setMonitorBrightness,
    toggleFocusSession,
  } from './modules.svelte';
  import Icon from './Icon.svelte';

  let { language }: { language: Language } = $props();

  const t = (key: string) => translate(language, key);
  const quick = $derived(moduleState.quick);

  let volumeDragging = false;
  let brightnessDragging = false;
  let volume = $state(50);
  let brightness = $state(50);

  $effect(() => {
    const current = moduleState.quick;
    if (!current) {
      return;
    }
    if (!volumeDragging && current.volume !== null) {
      volume = current.volume;
    }
    if (!brightnessDragging && current.brightness !== null) {
      brightness = current.brightness;
    }
  });

  function previewVolume(event: Event) {
    volumeDragging = true;
    volume = Number((event.currentTarget as HTMLInputElement).value);
  }

  function commitVolume(event: Event) {
    volumeDragging = false;
    const value = Number((event.currentTarget as HTMLInputElement).value);
    volume = value;
    void setMasterVolume(value).catch((error) =>
      console.error('No se pudo cambiar el volumen', error),
    );
  }

  function previewBrightness(event: Event) {
    brightnessDragging = true;
    brightness = Number((event.currentTarget as HTMLInputElement).value);
  }

  function commitBrightness(event: Event) {
    brightnessDragging = false;
    const value = Number((event.currentTarget as HTMLInputElement).value);
    brightness = value;
    void setMonitorBrightness(value).catch((error) =>
      console.error('No se pudo cambiar el brillo', error),
    );
  }

  function toggleMute() {
    if (!quick || quick.volume === null) {
      return;
    }
    void setMasterMuted(!quick.muted).catch((error) =>
      console.error('No se pudo silenciar', error),
    );
  }

  function toggleFocus() {
    void toggleFocusSession().catch((error) =>
      console.error('No se pudo cambiar la concentración', error),
    );
  }
</script>

{#if quick}
  <div class="quick">
    {#if quick.volume !== null}
      <div class="row">
        <button
          type="button"
          class="mute"
          aria-pressed={quick.muted}
          aria-label={t(quick.muted ? 'notch.unmute' : 'notch.mute')}
          title={t(quick.muted ? 'notch.unmute' : 'notch.mute')}
          onclick={toggleMute}
        >
          <Icon name={quick.muted ? 'mute' : 'volume'} size={12} />
        </button>
        <input
          class="pixel-range"
          type="range"
          min="0"
          max="100"
          step="1"
          value={volume}
          aria-label={t('notch.volume')}
          oninput={previewVolume}
          onchange={commitVolume}
        />
        <span class="value">{volume}</span>
      </div>
    {:else}
      <div class="row">
        <span class="row-icon"><Icon name="mute" size={12} /></span>
        <span class="unavailable">{t('notch.noOutput')}</span>
      </div>
    {/if}

    {#if quick.brightness !== null}
      <div class="row">
        <span class="row-icon"><Icon name="sun" size={12} /></span>
        <input
          class="pixel-range"
          type="range"
          min="0"
          max="100"
          step="1"
          value={brightness}
          aria-label={t('notch.brightness')}
          oninput={previewBrightness}
          onchange={commitBrightness}
        />
        <span class="value">{brightness}</span>
      </div>
    {:else}
      <div class="row">
        <span class="row-icon"><Icon name="sun" size={12} /></span>
        <span class="unavailable">{t('notch.brightnessNone')}</span>
      </div>
    {/if}

    <div class="row">
      <span class="row-icon"><Icon name="moon" size={12} /></span>
      <span class="focus-label">{t('notch.focus')}</span>
      {#if quick.focusSupported}
        <button
          type="button"
          class="switch"
          aria-pressed={quick.focusActive}
          aria-label={t('notch.focus')}
          onclick={toggleFocus}
        >
          <span class="knob"></span>
        </button>
      {:else}
        <span class="unavailable right">{t('notch.focusNone')}</span>
      {/if}
    </div>
  </div>
{:else}
  <div class="pending"></div>
{/if}

<style>
  .quick {
    display: flex;
    flex-direction: column;
    gap: calc(2 * var(--u));
    height: 100%;
  }

  .row {
    display: flex;
    flex: none;
    align-items: center;
    gap: calc(4 * var(--u));
    height: calc(14 * var(--u));
  }

  .row-icon,
  .mute {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    width: calc(14 * var(--u));
    height: calc(14 * var(--u));
    color: var(--color-light, #dfe4ee);
  }

  .mute {
    box-sizing: border-box;
    padding: 0;
    border: calc(1 * var(--u)) solid transparent;
    background: transparent;
    cursor: pointer;
  }

  .mute:hover {
    border-color: var(--color-muted, #646c82);
    background: var(--color-surface, #2b2e47);
  }

  .mute[aria-pressed='true'] {
    color: var(--color-accent, #e3b04b);
  }

  .mute:focus-visible,
  .switch:focus-visible {
    outline: calc(1 * var(--u)) solid var(--color-light, #dfe4ee);
    outline-offset: 0;
  }

  .value {
    flex: none;
    width: calc(22 * var(--u));
    color: var(--color-light, #dfe4ee);
    font-size: calc(7 * var(--u));
    line-height: 1;
    text-align: right;
  }

  .focus-label {
    color: var(--color-light, #dfe4ee);
    font-size: calc(8 * var(--u));
    line-height: 1;
    white-space: nowrap;
  }

  .unavailable {
    overflow: hidden;
    color: var(--color-muted, #646c82);
    font-size: calc(7 * var(--u));
    line-height: 1;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .unavailable.right {
    margin-left: auto;
  }

  .switch {
    box-sizing: border-box;
    display: flex;
    flex: none;
    align-items: center;
    width: calc(22 * var(--u));
    height: calc(10 * var(--u));
    margin-left: auto;
    padding: calc(1 * var(--u));
    border: calc(1 * var(--u)) solid var(--color-muted, #646c82);
    background: var(--color-ink, #1d1b29);
    cursor: pointer;
  }

  .switch[aria-pressed='true'] {
    border-color: var(--color-accent, #e3b04b);
  }

  .knob {
    display: block;
    width: calc(8 * var(--u));
    height: calc(8 * var(--u));
    background: var(--color-muted, #646c82);
  }

  .switch[aria-pressed='true'] .knob {
    background: var(--color-accent, #e3b04b);
    transform: translateX(calc(12 * var(--u)));
  }

  .pending {
    height: 100%;
  }
</style>
