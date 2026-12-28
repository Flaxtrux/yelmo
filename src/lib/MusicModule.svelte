<script lang="ts">
  import type { Language } from './config';
  import { translate } from './i18n';
  import { controlMusic, moduleState, type MusicAction } from './modules.svelte';
  import Icon from './Icon.svelte';

  let { language }: { language: Language } = $props();

  const t = (key: string) => translate(language, key);
  const music = $derived(moduleState.music);
  const hasTrack = $derived(music.title.trim() !== '' || music.artist.trim() !== '');
  const playAction = $derived<MusicAction>(music.playing ? 'pause' : 'play');
  const canToggle = $derived(music.playing ? music.canPause : music.canPlay);

  function send(action: MusicAction) {
    void controlMusic(action).catch((error) =>
      console.error('No se pudo controlar la música', error),
    );
  }
</script>

{#if !hasTrack}
  <div class="idle">
    <Icon name="music" size={12} />
    <span>{t('notch.musicNone')}</span>
  </div>
{:else}
  <div class="player">
    <div class="cover">
      {#if music.cover}
        <img src={music.cover} alt="" />
      {:else}
        <span class="cover-fallback"><Icon name="music" size={12} /></span>
      {/if}
    </div>
    <div class="details">
      <div class="meta">
        <p class="track" title={music.title}>{music.title || music.artist}</p>
        {#if music.artist || music.album}
          <p class="artist" title={music.artist || music.album}>{music.artist || music.album}</p>
        {/if}
      </div>
      <div class="controls">
        <button
          type="button"
          class="icon-button"
          disabled={!music.canPrevious}
          onclick={() => send('previous')}
          aria-label={t('notch.previous')}
          title={t('notch.previous')}
        >
          <span class="mirror"><Icon name="forward" size={12} /></span>
        </button>
        <button
          type="button"
          class="icon-button play"
          disabled={!canToggle}
          onclick={() => send(playAction)}
          aria-label={t(music.playing ? 'notch.pause' : 'notch.play')}
          title={t(music.playing ? 'notch.pause' : 'notch.play')}
        >
          <Icon name={music.playing ? 'pause' : 'play'} size={12} />
        </button>
        <button
          type="button"
          class="icon-button"
          disabled={!music.canNext}
          onclick={() => send('next')}
          aria-label={t('notch.next')}
          title={t('notch.next')}
        >
          <Icon name="forward" size={12} />
        </button>
      </div>
    </div>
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

  .player {
    display: flex;
    align-items: center;
    gap: calc(6 * var(--u));
    height: 100%;
  }

  .cover {
    box-sizing: border-box;
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    width: calc(32 * var(--u));
    height: calc(32 * var(--u));
    border: calc(1 * var(--u)) solid var(--color-ink, #1d1b29);
    background: var(--color-surface, #2b2e47);
    overflow: hidden;
  }

  .cover img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .cover-fallback {
    color: var(--color-muted, #646c82);
  }

  .details {
    display: flex;
    flex: 1;
    flex-direction: column;
    justify-content: center;
    gap: calc(2 * var(--u));
    min-width: 0;
  }

  .meta {
    display: flex;
    flex-direction: column;
    gap: calc(1 * var(--u));
    min-width: 0;
  }

  .track {
    margin: 0;
    overflow: hidden;
    color: var(--color-light, #dfe4ee);
    font-size: calc(8 * var(--u));
    font-weight: 700;
    line-height: 1;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .artist {
    margin: 0;
    overflow: hidden;
    color: var(--color-muted, #646c82);
    font-size: calc(7 * var(--u));
    line-height: 1;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .controls {
    display: flex;
    align-items: center;
    gap: calc(3 * var(--u));
    height: calc(14 * var(--u));
  }

  .icon-button {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    justify-content: center;
    width: calc(14 * var(--u));
    height: calc(14 * var(--u));
    padding: 0;
    border: calc(1 * var(--u)) solid transparent;
    background: transparent;
    color: var(--color-light, #dfe4ee);
    cursor: pointer;
  }

  .icon-button:hover:not(:disabled) {
    border-color: var(--color-muted, #646c82);
    background: var(--color-surface, #2b2e47);
  }

  .icon-button:focus-visible {
    outline: calc(1 * var(--u)) solid var(--color-light, #dfe4ee);
    outline-offset: 0;
  }

  .icon-button:disabled {
    opacity: 0.35;
    cursor: default;
  }

  .icon-button.play {
    color: var(--color-accent, #e3b04b);
  }

  .mirror {
    display: inline-flex;
    transform: scaleX(-1);
  }
</style>
