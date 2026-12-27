<script lang="ts">
  import { onMount } from 'svelte';
  import { getConfig, setLanguage, type Language } from './lib/config';
  import { translate } from './lib/i18n';
  import notchUrl from '../tema-caballero/interfaz/notch.png';
  import buttonUrl from '../tema-caballero/interfaz/boton.png';
  import buttonPressedUrl from '../tema-caballero/interfaz/boton-pulsado.png';

  const languages: Language[] = ['en', 'es'];

  let language = $state<Language>('en');

  const t = (key: string) => translate(language, key);

  async function choose(next: Language) {
    const config = await setLanguage(next);
    language = config.language;
  }

  onMount(async () => {
    try {
      const config = await getConfig();
      language = config.language;
    } catch (error) {
      console.error(error);
    }
  });

  $effect(() => {
    document.documentElement.lang = language;
  });
</script>

<main
  class="notch"
  style="--notch: url({notchUrl}); --button: url({buttonUrl}); --button-pressed: url({buttonPressedUrl})"
>
  <p class="test">{t('notch.test')}</p>
  <nav aria-label={t('notch.language')}>
    {#each languages as code}
      <button type="button" aria-pressed={language === code} onclick={() => choose(code)}>
        {t(`language.${code}`)}
      </button>
    {/each}
  </nav>
</main>

<style>
  .notch {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    width: 100%;
    height: 100%;
    padding: 0 16px;
    border: 16px solid transparent;
    border-image: var(--notch) 8 fill / 16px stretch;
    image-rendering: pixelated;
    font-size: 24px;
  }

  .test {
    margin: 0;
    font-weight: 700;
    line-height: 1;
    white-space: nowrap;
  }

  nav {
    display: flex;
    gap: 8px;
  }

  button {
    box-sizing: border-box;
    height: 56px;
    padding: 0 8px;
    border: 16px solid transparent;
    border-image: var(--button) 8 fill / 16px stretch;
    image-rendering: pixelated;
    background: transparent;
    color: inherit;
    font: inherit;
    line-height: 1;
    cursor: pointer;
  }

  button[aria-pressed='true'] {
    border-image-source: var(--button-pressed);
  }

  button:focus-visible {
    outline: 2px solid #e3b04b;
    outline-offset: 2px;
  }
</style>
