<script lang="ts">
  import { FolderCog, Import, KeyRound } from '@lucide/svelte';
  import type { Snippet } from 'svelte';
  import { actions, app, t } from '../lib/app.svelte';

  const { children }: { children: Snippet } = $props();
  let menu = $state<HTMLElement>()!;

  const ITEMS = [
    { text: 'addAccountMenu', keys: '⌘N', icon: KeyRound, run: () => void actions.edit() },
    { text: 'importLastPass', keys: '⌘I', icon: Import, run: () => void actions.importBackup() },
    { text: 'manageFolders', keys: '', icon: FolderCog, run: () => (app.sheet = { kind: 'folders' }) },
  ] as const;

  function onkeydown(event: KeyboardEvent) {
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const items = [...menu.querySelectorAll('button')];
    const index = items.indexOf(document.activeElement as HTMLButtonElement);
    items[(index + step + items.length) % items.length].focus();
  }
</script>

<button class="icon-button" title={t('add')} aria-label={t('add')} popovertarget="add-menu" aria-haspopup="menu">{@render children()}</button>
<div id="add-menu" popover role="menu" tabindex="-1" bind:this={menu} {onkeydown} ontoggle={(event) => event.newState === 'open' && menu.querySelector('button')?.focus()}>
  {#each ITEMS as { text, keys, icon: Icon, run } (text)}
    <button role="menuitem" onclick={() => { menu.hidePopover(); run(); }}><Icon size={15} /><span>{t(text)}</span><kbd>{keys}</kbd></button>
  {/each}
</div>

<style>
  div { position: fixed; inset: 46px 12px auto auto; margin: 0; padding: 5px; border: 1px solid var(--line); border-radius: 12px; background: var(--raised); color: var(--ink); box-shadow: var(--shadow); }
  div button { display: flex; align-items: center; gap: 9px; width: 100%; height: 32px; padding: 0 10px; border-radius: 8px; text-align: left; white-space: nowrap; }
  div button:hover, div button:focus-visible { background: var(--accent); color: var(--on-accent); outline: 0; }
  span { flex: 1; }
  kbd { margin-left: 18px; font: inherit; font-size: 12px; opacity: 0.6; }
</style>
