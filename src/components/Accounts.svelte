<script lang="ts">
  import { AppWindow, Folder, Inbox, KeyRound, Lock, Plus, Search, Settings, Star, TriangleAlert, X } from '@lucide/svelte';
  import { tick } from 'svelte';
  import { actions, app, refreshList, role, t } from '../lib/app.svelte';
  import { dropIndex } from '../lib/logic';
  import type { Section, State } from '../lib/types';
  import AccountRow from './AccountRow.svelte';
  import AddMenu from './AddMenu.svelte';
  import DeleteAccount from './DeleteAccount.svelte';
  import Editor from './Editor.svelte';
  import Folders from './Folders.svelte';

  const { state: shared }: { state: State } = $props();
  const compact = role === 'popover';

  /** The row in the hand of the user: how far it went and where it would land. */
  let drag = $state<{ id: string; section: string; from: number; to: number; offset: number; height: number } | null>(null);

  const title = (section: Section) =>
    section.id === 'favorites' ? t('favorites') : section.id === 'unfiled' ? t('otherAccounts') : (section.name ?? '');

  function onpointerdown(event: PointerEvent, section: Section, from: number) {
    if (event.button !== 0 || app.query.trim() || section.accounts.length < 2) return;
    const row = event.currentTarget as HTMLElement;
    const rows = [...row.parentElement!.querySelectorAll<HTMLElement>('.row')].map((item) => item.getBoundingClientRect());
    const start = event.clientY;
    const own = rows[from];
    const middles = rows.filter((_, index) => index !== from).map((rect) => rect.top + rect.height / 2);

    const move = (now: PointerEvent) => {
      const offset = now.clientY - start;
      if (!drag && Math.abs(offset) < 5) return;
      const to = dropIndex(own.top + own.height / 2 + offset, middles);
      drag = { id: section.accounts[from].id, section: section.id, from, to, offset, height: own.height };
    };
    const end = (now: PointerEvent) => {
      controller.abort();
      if (!drag) return;
      const { id, to } = drag;
      // The click that ends a drag must not copy the code under the pointer.
      const swallow = (click: Event) => click.stopPropagation();
      addEventListener('click', swallow, { capture: true, once: true });
      setTimeout(() => removeEventListener('click', swallow, { capture: true }));
      if (now.type === 'pointerup' && to !== from) void actions.move(id, to).finally(() => (drag = null));
      else drag = null;
    };
    const controller = new AbortController();
    const { signal } = controller;
    addEventListener('pointermove', move, { signal });
    addEventListener('pointerup', end, { signal });
    addEventListener('pointercancel', end, { signal });
  }

  function shift(section: Section, index: number): string | undefined {
    if (!drag || drag.section !== section.id) return;
    if (index === drag.from) return `translateY(${drag.offset}px)`;
    if (index > drag.from && index <= drag.to) return `translateY(${-drag.height}px)`;
    if (index < drag.from && index >= drag.to) return `translateY(${drag.height}px)`;
  }

  /** ⌥↑ and ⌥↓ do the same as dragging. */
  async function onkeydown(event: KeyboardEvent, section: Section, index: number) {
    const to = index + ({ ArrowUp: -1, ArrowDown: 1 }[event.key] ?? 0);
    if (!event.altKey || to === index || to < 0 || to >= section.accounts.length || app.query.trim()) return;
    event.preventDefault();
    const id = section.accounts[index].id;
    await actions.move(id, to);
    await refreshList();
    await tick();
    document.querySelector<HTMLElement>(`[data-id="${id}"] button`)?.focus();
  }

  function onescape(event: KeyboardEvent) {
    if (event.key !== 'Escape' || app.sheet || app.notice) return;
    if (app.query) {
      app.query = '';
      void refreshList();
    } else if (compact) void actions.closePopover();
  }
</script>

<svelte:window onkeydown={onescape} />

<div class={['screen', { compact }]}>
  <header data-tauri-drag-region>
    <label class="search">
      <Search size={14} />
      <!-- svelte-ignore a11y_autofocus -->
      <input autofocus placeholder={t('searchPlaceholder')} aria-label={t('searchPlaceholder')} spellcheck="false" autocomplete="off" bind:value={app.query} oninput={refreshList} />
      {#if app.query}
        <button class="clear" title={t('clearSearch')} aria-label={t('clearSearch')} onclick={() => { app.query = ''; void refreshList(); }}><X size={13} /></button>
      {/if}
    </label>
    {#if compact}
      <button class="icon-button" title={t('showApp')} aria-label={t('showApp')} onclick={() => actions.show('main')}><AppWindow size={16} /></button>
    {/if}
    {#if shared.settings.lockEnabled}
      <button class="icon-button" title={t('lockNow')} aria-label={t('lockNow')} onclick={actions.lock}><Lock size={16} /></button>
    {/if}
    {#if !compact}
      <button class="icon-button" title={t('settings')} aria-label={t('settings')} onclick={() => actions.show('settings')}><Settings size={16} /></button>
      <AddMenu><Plus size={17} /></AddMenu>
    {/if}
  </header>

  {#if shared.problem === 'keptInFile'}
    <p class="warning" role="status"><TriangleAlert size={14} />{t('keptInFile')}</p>
  {/if}

  {#if !app.list.total}
    <div class="empty">
      <div class="art"><KeyRound size={34} /></div>
      <h1>{t('emptyTitle')}</h1>
      <p class="muted">{t('emptyMessage')}</p>
      {#if !compact}
        <button class="button primary" onclick={() => actions.edit()}>{t('addAccountMenu')}</button>
        <button class="button" onclick={actions.importBackup}>{t('importLastPass')}</button>
      {/if}
    </div>
  {:else if !app.list.sections.length}
    <div class="empty" role="status"><Search size={26} /><p class="muted">{t('noResults')}</p></div>
  {:else}
    <div class="list">
      {#each app.list.sections as section (section.id)}
        <section aria-labelledby="s-{section.id}">
          <h2 id="s-{section.id}">
            {#if section.id === 'favorites'}<Star size={12} />{:else if section.id === 'unfiled'}<Inbox size={12} />{:else}<Folder size={12} />{/if}
            <span class="cut">{title(section)}</span><span class="count">{section.accounts.length}</span>
          </h2>
          {#if section.accounts.length}
            <ul class={['card', { dragging: drag?.section === section.id }]}>
              {#each section.accounts as account, index (account.id)}
                <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
                <li
                  class={['row', { held: drag?.id === account.id }]}
                  data-id={account.id}
                  style:transform={shift(section, index)}
                  oncontextmenu={(event) => { event.preventDefault(); void actions.menu(account.id); }}
                  onpointerdown={(event) => onpointerdown(event, section, index)}
                  onkeydown={(event) => onkeydown(event, section, index)}
                >
                  <AccountRow {account} />
                </li>
              {/each}
            </ul>
          {:else}
            <p class="nothing muted">{t('emptyFolder')}</p>
          {/if}
        </section>
      {/each}
    </div>
  {/if}

  <div class={['toast', { visible: app.toast }]} role="status">{app.toast}</div>
</div>

{#if app.sheet?.kind === 'editor'}
  <Editor draft={app.sheet.draft} folders={app.sheet.folders} />
{:else if app.sheet?.kind === 'folders'}
  <Folders />
{:else if app.sheet?.kind === 'delete'}
  <DeleteAccount id={app.sheet.id} />
{/if}

<style>
  .screen { position: relative; display: flex; flex-direction: column; height: 100%; }
  .compact { border: 1px solid var(--line); border-radius: 14px; }
  /* The window buttons of macOS sit on the left of the header. */
  header { display: flex; align-items: center; gap: 4px; padding: 10px 12px 10px 82px; border-bottom: 1px solid var(--line); background: var(--panel); }
  .compact header { padding-left: 12px; }
  .search { flex: 1; display: flex; align-items: center; gap: 7px; height: 30px; margin-right: 4px; padding: 0 9px; border: 1px solid var(--line); border-radius: 9px; background: var(--bg); color: var(--muted); }
  .search:focus-within { border-color: var(--accent); }
  .search input { flex: 1; border: 0; outline: 0; background: none; color: var(--ink); -webkit-user-select: text; user-select: text; }
  .search input::placeholder { color: var(--muted); opacity: 1; }
  .clear { display: grid; place-items: center; width: 18px; height: 18px; border-radius: 50%; background: var(--raised); }
  .warning { display: flex; align-items: center; gap: 8px; padding: 8px 14px; border-bottom: 1px solid var(--line); color: var(--accent-ink); font-size: 12px; }
  .list { flex: 1; overflow-y: auto; padding: 4px 12px 16px; }
  section { margin-top: 12px; }
  h2 { display: flex; align-items: center; gap: 6px; margin: 0 4px 7px; color: var(--muted); font-size: 11.5px; font-weight: 600; }
  .count { font-weight: 500; opacity: 0.75; font-variant-numeric: tabular-nums; }
  ul { list-style: none; }
  .row { position: relative; display: flex; align-items: center; gap: 10px; min-height: 54px; padding: 9px 12px 9px 10px; background: var(--panel); }
  .row:first-child { border-radius: 11px 11px 0 0; }
  .row:last-child { border-radius: 0 0 11px 11px; }
  .row:only-child { border-radius: 11px; }
  .row + .row { box-shadow: 0 -1px var(--line); }
  .row:hover { background: var(--raised); }
  .held { z-index: 1; border-radius: 11px !important; background: var(--raised); box-shadow: var(--shadow) !important; }
  .nothing { padding: 10px 14px; border: 1px dashed var(--line); border-radius: 12px; font-size: 12px; }
  .empty { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 9px; padding: 28px; text-align: center; color: var(--muted); }
  .empty h1 { color: var(--ink); font-size: 16px; font-weight: 650; }
  .empty p { max-width: 260px; margin-bottom: 6px; }
  .art { display: grid; place-items: center; width: 74px; height: 74px; margin-bottom: 4px; border-radius: 22px; background: var(--panel); border: 1px solid var(--line); color: var(--accent-ink); }
  .toast { position: absolute; left: 50%; bottom: 16px; padding: 7px 14px; border: 1px solid var(--line); border-radius: 99px; background: var(--raised); box-shadow: var(--shadow); font-size: 12px; font-weight: 600; white-space: nowrap; opacity: 0; transform: translate(-50%, 8px); pointer-events: none; }
  .toast.visible { opacity: 1; transform: translate(-50%, 0); }
  @media (prefers-reduced-motion: no-preference) {
    .toast { transition: opacity 0.16s, transform 0.16s; }
    .dragging .row:not(.held) { transition: transform 0.14s ease-out; }
  }
</style>
