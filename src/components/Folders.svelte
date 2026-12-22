<script lang="ts">
  import { ChevronDown, ChevronUp, Folder, Trash2 } from '@lucide/svelte';
  import { actions, app, t } from '../lib/app.svelte';
  import type { Folder as Item } from '../lib/types';
  import Modal from './Modal.svelte';

  let folders = $state<Item[]>([]);
  let name = $state('');
  const load = async () => (folders = await actions.folders());
  void load();

  const after = (change: Promise<unknown>) => void change.then(load);
  const close = () => (app.sheet = null);

  async function add() {
    if (name.trim() && (await actions.addFolder(name))) name = '';
    await load();
  }
</script>

<Modal title={t('foldersTitle')} onclose={close} onsubmit={() => (name.trim() ? void add() : close())}>
  {#if folders.length}
    <ul class="card">
      {#each folders as folder, index (folder.id)}
        <li>
          <Folder size={15} />
          <input class="name" aria-label={t('newFolderPlaceholder')} value={folder.name}
            onkeydown={(event) => { if (event.key === 'Enter') { event.preventDefault(); event.currentTarget.blur(); } }}
            onchange={(event) => after(actions.renameFolder(folder.id, event.currentTarget.value))} />
          <button type="button" class="icon-button" aria-label="↑ {folder.name}" disabled={index === 0} onclick={() => after(actions.moveFolder(folder.id, index - 1))}><ChevronUp size={15} /></button>
          <button type="button" class="icon-button" aria-label="↓ {folder.name}" disabled={index === folders.length - 1} onclick={() => after(actions.moveFolder(folder.id, index + 1))}><ChevronDown size={15} /></button>
          <button type="button" class="icon-button" title={t('delete')} aria-label="{t('delete')}: {folder.name}" onclick={() => after(actions.deleteFolder(folder.id))}><Trash2 size={15} /></button>
        </li>
      {/each}
    </ul>
  {:else}
    <p class="none muted">{t('noFolders')}</p>
  {/if}
  <div class="new">
    <!-- svelte-ignore a11y_autofocus -->
    <input class="field" autofocus placeholder={t('newFolderPlaceholder')} aria-label={t('newFolder')} bind:value={name} />
    <button class="button" disabled={!name.trim()}>{t('add')}</button>
  </div>
  {#snippet footer()}
    <button type="button" class="button primary" onclick={close}>{t('done')}</button>
  {/snippet}
</Modal>

<style>
  ul { list-style: none; background: var(--bg); }
  li { display: flex; align-items: center; gap: 4px; min-height: 40px; padding: 0 6px 0 12px; }
  li + li { border-top: 1px solid var(--line); }
  li > :global(svg:first-child) { color: var(--accent-ink); }
  .name { flex: 1; height: 28px; margin-left: 4px; padding: 0 6px; border: 0; border-radius: 6px; background: none; -webkit-user-select: text; user-select: text; }
  .none { padding: 26px 0; text-align: center; }
  .new { display: flex; gap: 8px; margin-top: 12px; padding-bottom: 2px; }
</style>
