<script lang="ts">
  import { onMount } from 'svelte';
  import { listen, type UnlistenFn } from '@tauri-apps/api/event';
  import {
    defaultModules,
    getConfig,
    setHoverDelay,
    setLanguage,
    setModuleEnabled,
    setModuleOrder,
    setTheme,
    type Config,
    type Language,
  } from './lib/config';
  import { MODULE_LABEL_KEYS, moveModule, type ModuleId } from './lib/modules';
  import { translate } from './lib/i18n';
  import { themeDisplayName, type Theme } from './lib/theme';
  import { applyTheme, loadThemes, themeState } from './lib/theme.svelte';
  import {
    agentState,
    agentLabel,
    loadAgents,
    setAgentEnabled,
    setAgentsEnabled,
    subscribeAgents,
  } from './lib/agents.svelte';
  import Icon from './lib/Icon.svelte';

  const languages: Language[] = ['en', 'es'];
  const MIN_DELAY = 0;
  const MAX_DELAY = 2000;
  const STEP = 50;

  let config = $state<Config>({
    language: 'en',
    hoverDelayMs: 300,
    theme: 'caballero',
    agents: { enabled: false, openCode: false, claudeCode: false, codex: false },
    modules: defaultModules(),
  });
  let delay = $state(300);
  const theme = $derived(themeState.current);
  const themeStyle = $derived(
    theme
      ? `--panel: url('${theme.interfaceUrls.panel}'); --button: url('${theme.interfaceUrls.button}'); --button-pressed: url('${theme.interfaceUrls.buttonPressed}')`
      : '',
  );

  const t = (key: string) => translate(config.language, key);

  function apply(next: Config) {
    config = next;
    delay = next.hoverDelayMs;
    void applyTheme(next.theme).catch((error) =>
      console.error('No se pudo cargar el tema', error),
    );
  }

  async function choose(next: Language) {
    config = await setLanguage(next);
  }

  async function chooseTheme(id: string) {
    apply(await setTheme(id));
  }

  async function chooseModuleEnabled(id: ModuleId, enabled: boolean) {
    apply(await setModuleEnabled(id, enabled));
  }

  async function reorder(id: ModuleId, delta: -1 | 1) {
    apply(await setModuleOrder(moveModule(config.modules.order, id, delta)));
  }

  async function chooseAgentsEnabled(enabled: boolean) {
    apply(await setAgentsEnabled(enabled));
    await loadAgents().catch((error) => console.error('No se pudieron cargar los agentes', error));
  }

  async function chooseAgent(id: string, enabled: boolean) {
    apply(await setAgentEnabled(id, enabled));
    await loadAgents().catch((error) => console.error('No se pudieron cargar los agentes', error));
  }

  function name(entry: Theme): string {
    return themeDisplayName(entry, config.language);
  }

  function previewDelay(event: Event) {
    delay = Number((event.currentTarget as HTMLInputElement).value);
  }

  async function commitDelay(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    config = await setHoverDelay(Number(input.value));
    delay = config.hoverDelayMs;
  }

  onMount(() => {
    const unlisteners: UnlistenFn[] = [];
    let disposed = false;

    async function subscribe() {
      const off = await listen<Config>('config-changed', (event) => {
        apply(event.payload);
      });
      if (disposed) {
        off();
        return;
      }
      unlisteners.push(off);
      const offAgents = await subscribeAgents();
      if (disposed) {
        offAgents();
        return;
      }
      unlisteners.push(offAgents);
      const [loaded] = await Promise.all([
        getConfig(),
        loadThemes().catch((error) => {
          console.error('No se pudieron cargar los temas', error);
          return [];
        }),
        loadAgents().catch((error) => {
          console.error('No se pudieron cargar los agentes', error);
        }),
      ]);
      if (!disposed) {
        apply(loaded);
      }
    }

    void subscribe();

    return () => {
      disposed = true;
      unlisteners.forEach((off) => off());
    };
  });
</script>

<main class="settings" style={themeStyle}>
  <section class="panel">
    <div class="scroll">
      <h1>{t('settings.title')}</h1>
      <div class="row">
        <span class="label" id="language-label">{t('settings.language')}</span>
        <div class="choices" role="group" aria-labelledby="language-label">
          {#each languages as code}
            <button
              type="button"
              aria-pressed={config.language === code}
              onclick={() => choose(code)}
            >
              {t(`language.${code}`)}
            </button>
          {/each}
        </div>
      </div>
      <div class="row">
        <span class="label" id="theme-label">{t('settings.theme')}</span>
        <div class="choices" role="group" aria-labelledby="theme-label">
          {#each themeState.available as entry (entry.id)}
            <button
              type="button"
              aria-pressed={config.theme === entry.id}
              onclick={() => chooseTheme(entry.id)}
            >
              {name(entry)}
            </button>
          {/each}
        </div>
      </div>
      <h2>{t('modules.title')}</h2>
      {#each config.modules.order as id, index (id)}
        <div class="row">
          <span class="label">{t(MODULE_LABEL_KEYS[id] ?? id)}</span>
          <div class="module-actions">
            <button
              type="button"
              class="arrow"
              disabled={index === 0}
              aria-label={t('modules.moveUp')}
              title={t('modules.moveUp')}
              onclick={() => reorder(id, -1)}
            >
              <span class="up"><Icon name="play" size={12} /></span>
            </button>
            <button
              type="button"
              class="arrow"
              disabled={index === config.modules.order.length - 1}
              aria-label={t('modules.moveDown')}
              title={t('modules.moveDown')}
              onclick={() => reorder(id, 1)}
            >
              <span class="down"><Icon name="play" size={12} /></span>
            </button>
            <button
              type="button"
              aria-pressed={config.modules.enabled[id]}
              onclick={() => chooseModuleEnabled(id, !config.modules.enabled[id])}
            >
              {t(config.modules.enabled[id] ? 'modules.enabled' : 'modules.disabled')}
            </button>
          </div>
        </div>
      {/each}
      <div class="row">
        <span class="label" id="agents-general-label">{t('agents.general')}</span>
        <div class="choices">
          <button
            type="button"
            aria-pressed={config.agents.enabled}
            onclick={() => chooseAgentsEnabled(!config.agents.enabled)}
          >
            {t(config.agents.enabled ? 'agents.enabled' : 'agents.disabled')}
          </button>
        </div>
      </div>
      {#each agentState.agents as entry (entry.id)}
        <div class="row">
          <span class="label">{agentLabel(entry.id, config.language)}</span>
          <div class="choices">
            <button
              type="button"
              aria-pressed={entry.enabled}
              onclick={() => chooseAgent(entry.id, !entry.enabled)}
            >
              {t(entry.enabled ? 'agents.enabled' : 'agents.disabled')}
            </button>
          </div>
        </div>
      {/each}
      <div class="row">
        <label class="label" for="hover-delay">{t('settings.hoverDelay')}</label>
        <div class="delay">
          <input
            id="hover-delay"
            type="range"
            min={MIN_DELAY}
            max={MAX_DELAY}
            step={STEP}
            value={delay}
            oninput={previewDelay}
            onchange={commitDelay}
          />
          <output for="hover-delay">
            {t('settings.milliseconds').replace('{value}', String(delay))}
          </output>
        </div>
      </div>
    </div>
  </section>
</main>

<style>
  .settings {
    box-sizing: border-box;
    width: 100%;
    height: 100%;
    padding: 16px;
    background: var(--color-ink, #1d1b29);
    color: var(--color-light, #dfe4ee);
  }

  .panel {
    box-sizing: border-box;
    width: 100%;
    height: 100%;
    padding: 16px 24px;
    border-style: solid;
    border-color: transparent;
    border-width: 16px;
    border-image-source: var(--panel, none);
    border-image-slice: 8 fill;
    border-image-width: 16px;
    border-image-repeat: stretch;
    image-rendering: pixelated;
  }

  .scroll {
    display: flex;
    flex-direction: column;
    gap: 16px;
    height: 100%;
    overflow-y: auto;
    padding-right: 8px;
    scrollbar-width: thin;
    scrollbar-color: var(--color-muted, #646c82) transparent;
  }

  .scroll::-webkit-scrollbar {
    width: 8px;
  }

  .scroll::-webkit-scrollbar-thumb {
    background: var(--color-muted, #646c82);
  }

  h1 {
    margin: 0;
    font-size: 24px;
    font-weight: 700;
    line-height: 1;
    color: var(--color-accent, #e3b04b);
  }

  h2 {
    margin: 0;
    font-size: 18px;
    font-weight: 700;
    line-height: 1;
    color: var(--color-muted, #646c82);
  }

  .row {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    min-height: 56px;
  }

  .label {
    font-size: 20px;
    line-height: 1;
    white-space: nowrap;
  }

  .choices,
  .module-actions {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
  }

  .choices {
    flex-wrap: wrap;
  }

  button {
    box-sizing: border-box;
    height: 56px;
    padding: 0 8px;
    border: 16px solid transparent;
    border-image-source: var(--button, none);
    border-image-slice: 8 fill;
    border-image-width: 16px;
    border-image-repeat: stretch;
    image-rendering: pixelated;
    background: transparent;
    color: inherit;
    font: inherit;
    font-size: 20px;
    line-height: 1;
    cursor: pointer;
  }

  button[aria-pressed='true'] {
    border-image-source: var(--button-pressed, var(--button, none));
  }

  button:focus-visible {
    outline: 2px solid var(--color-accent, #e3b04b);
    outline-offset: 2px;
  }

  button:disabled {
    opacity: 0.35;
    cursor: default;
  }

  .arrow {
    padding: 0;
  }

  .up,
  .down {
    display: inline-flex;
  }

  .up {
    transform: rotate(-90deg);
  }

  .down {
    transform: rotate(90deg);
  }

  .delay {
    display: flex;
    align-items: center;
    gap: 16px;
  }

  input[type='range'] {
    width: 128px;
    margin: 0;
    accent-color: var(--color-accent, #e3b04b);
    cursor: pointer;
  }

  output {
    min-width: 80px;
    font-size: 20px;
    line-height: 1;
    text-align: right;
    white-space: nowrap;
  }
</style>
