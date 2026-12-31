<script lang="ts">
  import { ArrowUpRight, CircleUser, Code, Database, Download, HardDriveDownload, Info, Scale, ShieldCheck, SlidersHorizontal } from '@lucide/svelte';
  import icon from '../../Support/AppIcon.png';
  import { actions, app, PANES, t, type Pane } from '../lib/app.svelte';
  import { nextTab } from '../lib/logic';
  import type { Language, State, Theme } from '../lib/types';
  import Segments from './Segments.svelte';
  import Switch from './Switch.svelte';
  import Updates from './Updates.svelte';

  const { state: shared }: { state: State } = $props();
  const settings = $derived(shared.settings);
  const TABS = {
    general: { text: 'general', icon: SlidersHorizontal },
    security: { text: 'security', icon: ShieldCheck },
    data: { text: 'data', icon: Database },
    about: { text: 'aboutTab', icon: Info },
  } as const;
  const LINKS = [
    { link: 'profile', text: 'developerGitHub', icon: CircleUser },
    { link: 'project', text: 'projectGitHub', icon: Code },
    { link: 'sourceforge', text: 'projectSourceForge', icon: Download },
    { link: 'releases', text: 'releases', icon: HardDriveDownload },
    { link: 'license', text: 'license', icon: Scale },
  ] as const;
  const languages: { value: Language; text: string }[] = [
    { value: 'english', text: '🇺🇸 English' },
    { value: 'spanish', text: '🇲🇽 Español' },
  ];
  const themes: { value: Theme; text: string }[] = $derived([
    { value: 'dark', text: t('themeDark') },
    { value: 'light', text: t('themeLight') },
    { value: 'system', text: t('themeSystem') },
  ]);
  /** The offered values, plus the stored one if it is another. */
  const choices = (offered: number[], current: number) => [...new Set([...offered, current])].sort((a, b) => a - b);
  const minutes = (n: number) => (n === 0 ? t('never') : n === 1 ? t('minute') : t('minutes', { n }));

  let tabs = $state<HTMLElement>()!;
  function onkeydown(event: KeyboardEvent) {
    const next = nextTab<Pane>(PANES, app.pane, event.key);
    if (!next) return;
    event.preventDefault();
    app.pane = next;
    tabs.querySelectorAll('button')[PANES.indexOf(next)].focus();
  }
</script>

<div class="window">
  <aside data-tauri-drag-region>
    <div class="tabs" role="tablist" aria-orientation="vertical" aria-label={t('settings')} tabindex="-1" bind:this={tabs} {onkeydown}>
      {#each PANES as pane (pane)}
        {const Icon = TABS[pane].icon}
        <button id="tab-{pane}" role="tab" aria-selected={app.pane === pane} aria-controls="pane" tabindex={app.pane === pane ? 0 : -1} onclick={() => (app.pane = pane)}>
          <Icon size={16} />{t(TABS[pane].text)}
        </button>
      {/each}
    </div>
  </aside>
  <main>
    <header data-tauri-drag-region><h1 data-tauri-drag-region>{t(TABS[app.pane].text)}</h1></header>
    <div id="pane" class="pane" role="tabpanel" aria-labelledby="tab-{app.pane}">
      {#if app.pane === 'general'}
        <section class="group">
          <h2>{t('appearanceSection')}</h2>
          <div class="card">
            <div class="line">{t('language')}<Segments name="language" label={t('language')} value={settings.language} options={languages} onselect={(language) => void actions.set('language', language)} /></div>
            <div class="line">{t('theme')}<Segments name="theme" label={t('theme')} value={settings.theme} options={themes} onselect={(theme) => void actions.set('theme', theme)} /></div>
            <Switch label={t('hideCodes')} hint={t('hideCodesHelp')} on={settings.hideCodes} onchange={(on) => actions.set('hideCodes', on)} />
          </div>
        </section>
        <section class="group">
          <h2>{t('systemSection')}</h2>
          <div class="card">
            <Switch label={t('showMenuBarIcon')} on={settings.showMenuBarIcon} onchange={(on) => actions.set('showMenuBarIcon', on)} />
            <Switch label={t('globalHotKey')} keys="⌃⌥⌘2" error={shared.hotKeyTaken ? t('hotKeyTaken') : undefined} on={settings.globalHotKey} onchange={(on) => actions.set('globalHotKey', on)} />
            <Switch label={t('launchAtLogin')} hint={shared.loginItem === 'approval' ? t('loginApproval') : undefined} on={shared.loginItem !== 'off'} onchange={actions.setLoginItem} />
          </div>
        </section>
      {:else if app.pane === 'security'}
        <section class="group">
          <h2>{t('secretsSection')}</h2>
          <div class="card">
            <Switch label={t('useKeychain')} hint={t('useKeychainHelp')} error={shared.problem === 'keptInFile' ? t('keptInFile') : undefined} on={settings.useKeychain} onchange={(on) => actions.set('useKeychain', on)} />
          </div>
        </section>
        <section class="group">
          <h2>{t('lockSection')}</h2>
          <div class="card">
            <Switch label={t('requireAuth')} on={settings.lockEnabled} onchange={(on) => actions.set('lockEnabled', on)} />
            <label class="line">{t('autoLock')}
              <select class="field" disabled={!settings.lockEnabled} value={settings.autoLockMinutes} onchange={(event) => void actions.set('autoLockMinutes', Number(event.currentTarget.value))}>
                {#each choices([0, 1, 2, 5, 10, 15, 30], settings.autoLockMinutes) as n (n)}<option value={n}>{minutes(n)}</option>{/each}
              </select>
            </label>
          </div>
        </section>
        <section class="group">
          <h2>{t('clipboardSection')}</h2>
          <div class="card">
            <Switch label={t('clearClipboard')} on={settings.clearClipboard} onchange={(on) => actions.set('clearClipboard', on)} />
            <label class="line">{t('clearAfter')}
              <select class="field" disabled={!settings.clearClipboard} value={settings.clearClipboardSeconds} onchange={(event) => void actions.set('clearClipboardSeconds', Number(event.currentTarget.value))}>
                {#each choices([10, 20, 30, 60], settings.clearClipboardSeconds) as n (n)}<option value={n}>{t('seconds', { n })}</option>{/each}
              </select>
            </label>
          </div>
        </section>
      {:else if app.pane === 'data'}
        <section class="group">
          <h2>{t('importSection')}</h2>
          <div class="card block">
            <p class="muted">{t('importHelp')}</p>
            <button class="button" onclick={actions.importBackup}>{t('importLastPass')}</button>
          </div>
        </section>
        <section class="group">
          <h2>{t('vaultSection')}</h2>
          <div class="card block">
            <p class="path mono muted selectable">{shared.vaultPath}</p>
            <button class="button" onclick={actions.revealVault}>{t('revealVault')}</button>
          </div>
        </section>
      {:else}
        <div class="intro">
          <img src={icon} alt="" width="92" height="92" draggable="false" />
          <h2>2FA-vlv</h2>
          <p class="muted">{t('tagline')}</p>
          <p class="muted">{t('createdBy')}</p>
        </div>
        <Updates state={shared} />
        <div class="card links">
          {#each LINKS as { link, text, icon: Icon } (link)}
            <button class="line" onclick={() => void actions.open(link)}><Icon size={16} /><span>{t(text)}</span><ArrowUpRight size={15} /></button>
          {/each}
        </div>
        <p class="legal muted">{t('copyright')}</p>
      {/if}
    </div>
  </main>
</div>

<style>
  .window { display: grid; grid-template-columns: 176px minmax(0, 1fr); height: 100%; }
  /* The window buttons of macOS sit on the top of the sidebar. */
  aside { background: var(--panel); border-right: 1px solid var(--line); padding: 52px 10px 14px; }
  .tabs { display: grid; gap: 2px; }
  .tabs button { display: flex; align-items: center; gap: 10px; height: 34px; padding: 0 10px; border-radius: 8px; color: var(--muted); text-align: left; }
  .tabs button:hover { color: var(--ink); }
  .tabs [aria-selected='true'] { background: var(--raised); color: var(--ink); font-weight: 600; }
  .tabs [aria-selected='true'] :global(svg) { color: var(--accent-ink); }
  main { display: flex; flex-direction: column; min-height: 0; }
  header { padding: 20px 24px 0; }
  h1 { font-size: 20px; font-weight: 650; letter-spacing: -0.01em; }
  .pane { flex: 1; overflow-y: auto; padding: 0 24px 24px; }
  select { width: auto; flex: none; }
  .block { display: grid; justify-items: start; gap: 12px; padding: 14px; }
  .path { font-size: 12px; overflow-wrap: anywhere; }
  .intro { text-align: center; padding: 6px 0 18px; }
  .intro h2 { font-size: 21px; font-weight: 650; letter-spacing: -0.01em; margin: 4px 0 2px; }
  .links .line { width: 100%; min-height: 40px; justify-content: flex-start; gap: 12px; text-align: left; }
  .links .line:first-child { border-radius: 11px 11px 0 0; }
  .links .line:last-child { border-radius: 0 0 11px 11px; }
  .links .line:hover { background: var(--raised); }
  .links span { flex: 1; }
  .links :global(svg) { color: var(--muted); }
  .legal { margin-top: 14px; font-size: 12px; text-align: center; }
</style>
